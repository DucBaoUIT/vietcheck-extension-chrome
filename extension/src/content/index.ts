import { STORAGE_KEY, type CheckTextResponse, type SpellIssue, type VietCheckSettings } from '../shared/types';
import {
  extractText,
  getEditableRoot,
  isEditableElement,
  measureIssues,
  replaceIssueInElement,
  type TextNodeSegment,
} from './measure';
import { VietCheckOverlay } from './overlay';

const MOUNTED_SYMBOL = Symbol.for('vietcheck.content.mounted');

class VietCheckController {
  private overlay: VietCheckOverlay;
  private activeEl: HTMLElement | null = null;
  private currentIssues: SpellIssue[] = [];
  private currentSegments: TextNodeSegment[] = [];
  private sessionIgnored = new Set<string>();
  private debounceTimer: number | null = null;
  private rafId: number | null = null;
  private resizeObserver: ResizeObserver;
  private requestSeq = 0;

  constructor() {
    this.overlay = new VietCheckOverlay({
      onApplySuggestion: (issue, replacement) => this.handleApplySuggestion(issue, replacement),
      onIgnoreWord: (word) => this.handleIgnoreWord(word),
      onAddToDictionary: (word) => this.handleAddToDictionary(word),
    });

    this.resizeObserver = new ResizeObserver(() => {
      this.scheduleReposition();
    });

    this.bindEvents();
  }

  private resolveTarget(e: Event): Element | null {
    const path = typeof e.composedPath === 'function' ? e.composedPath() : [];
    const first = path.length > 0 ? path[0] : e.target;
    if (first instanceof Element) return first;
    if (first instanceof Node && first.parentElement) return first.parentElement;
    return null;
  }

  private bindEvents() {
    document.addEventListener(
      'focusin',
      (e) => {
        const target = this.resolveTarget(e);
        if (isEditableElement(target, this.overlay.host)) {
          this.attachTo(getEditableRoot(target));
        }
      },
      true
    );

    document.addEventListener(
      'input',
      (e) => {
        const target = this.resolveTarget(e) ?? document.activeElement;
        if (isEditableElement(target, this.overlay.host)) {
          const root = getEditableRoot(target);
          if (root !== this.activeEl) {
            this.attachTo(root);
          }
          this.overlay.hidePopover();
          this.scheduleCheck(200);
        }
      },
      true
    );

    document.addEventListener(
      'keyup',
      (e) => {
        const target = this.resolveTarget(e) ?? document.activeElement;
        if (isEditableElement(target, this.overlay.host)) {
          const root = getEditableRoot(target);
          if (root !== this.activeEl) {
            this.attachTo(root);
          }
          this.scheduleCheck(220);
        }
      },
      true
    );

    document.addEventListener(
      'scroll',
      () => {
        if (this.activeEl) {
          this.overlay.hidePopover();
          this.scheduleReposition();
        }
      },
      true
    );

    window.addEventListener('resize', () => {
      if (this.activeEl) {
        this.overlay.hidePopover();
        this.scheduleReposition();
      }
    });

    document.addEventListener(
      'mousedown',
      (e) => {
        if (this.overlay.isEventInside(e)) {
          return;
        }
        this.overlay.hidePopover();
        const target = this.resolveTarget(e);
        if (!isEditableElement(target, this.overlay.host)) {
          this.detach();
        }
      },
      true
    );

    // Attach immediately if an editable element is already focused when script loads
    if (isEditableElement(document.activeElement, this.overlay.host)) {
      this.attachTo(getEditableRoot(document.activeElement));
    }

    // Sync settings reactively via chrome.storage.onChanged (no tabs permission needed)
    chrome.storage.onChanged.addListener((changes, areaName) => {
      if (areaName !== 'sync' || !changes[STORAGE_KEY]) return;
      const next = changes[STORAGE_KEY].newValue as Partial<VietCheckSettings> | undefined;
      if (next && next.enabled === false) {
        this.currentIssues = [];
        this.overlay.clear();
      } else if (this.activeEl) {
        this.scheduleCheck(50);
      }
    });
  }

  private attachTo(el: HTMLElement) {
    if (this.activeEl === el) {
      this.scheduleCheck(120);
      return;
    }
    if (this.activeEl) {
      this.resizeObserver.unobserve(this.activeEl);
    }
    this.activeEl = el;
    this.resizeObserver.observe(el);
    this.scheduleCheck(120);
  }

  private detach() {
    if (this.activeEl) {
      this.resizeObserver.unobserve(this.activeEl);
      this.activeEl = null;
    }
    this.currentIssues = [];
    this.currentSegments = [];
    this.overlay.clear();
  }

  private scheduleCheck(delayMs: number) {
    if (this.debounceTimer !== null) {
      window.clearTimeout(this.debounceTimer);
    }
    this.debounceTimer = window.setTimeout(() => {
      this.debounceTimer = null;
      this.runCheck();
    }, delayMs);
  }

  private async runCheck() {
    const el = this.activeEl;
    if (!el || !el.isConnected) {
      this.detach();
      return;
    }

    const { text, segments } = extractText(el);
    this.currentSegments = segments;

    if (!text.trim()) {
      this.currentIssues = [];
      this.overlay.render(el, [], 0);
      return;
    }

    const seq = ++this.requestSeq;
    try {
      const res = (await chrome.runtime.sendMessage({
        type: 'CHECK_TEXT',
        text,
      })) as CheckTextResponse;

      if (seq !== this.requestSeq || el !== this.activeEl) return;

      if (!res?.ok || !res.enabled) {
        this.currentIssues = [];
        this.overlay.clear();
        return;
      }

      const filtered = res.issues.filter(
        (issue) => !this.sessionIgnored.has(issue.word.toLowerCase())
      );
      this.currentIssues = filtered;
      this.repositionNow();
    } catch {
      // Extension context may be invalidated after reload
    }
  }

  private scheduleReposition() {
    if (this.rafId !== null) return;
    this.rafId = window.requestAnimationFrame(() => {
      this.rafId = null;
      this.repositionNow();
    });
  }

  private repositionNow() {
    if (!this.activeEl || !this.activeEl.isConnected) {
      this.detach();
      return;
    }
    const { segments } = extractText(this.activeEl);
    this.currentSegments = segments;
    const rects = measureIssues(this.activeEl, this.currentIssues, this.currentSegments);
    this.overlay.render(this.activeEl, rects, this.currentIssues.length);
  }

  private handleApplySuggestion(issue: SpellIssue, replacement: string) {
    if (!this.activeEl) return;
    const { segments } = extractText(this.activeEl);
    this.currentSegments = segments;
    replaceIssueInElement(this.activeEl, issue, replacement, this.currentSegments);
    this.scheduleCheck(80);
  }

  private handleIgnoreWord(word: string) {
    this.sessionIgnored.add(word.toLowerCase());
    this.currentIssues = this.currentIssues.filter(
      (i) => i.word.toLowerCase() !== word.toLowerCase()
    );
    this.repositionNow();
  }

  private async handleAddToDictionary(word: string) {
    try {
      await chrome.runtime.sendMessage({ type: 'ADD_CUSTOM_WORD', word });
    } catch {
      // ignore
    }
    this.handleIgnoreWord(word);
  }
}

const win = window as unknown as Record<symbol, boolean>;
if (!win[MOUNTED_SYMBOL]) {
  win[MOUNTED_SYMBOL] = true;
  new VietCheckController();
}
