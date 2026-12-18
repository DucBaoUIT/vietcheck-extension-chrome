import type { IssueKind, SpellIssue } from '../shared/types';
import type { IssueRect } from './measure';

export interface OverlayCallbacks {
  onApplySuggestion: (issue: SpellIssue, replacement: string) => void;
  onIgnoreWord: (word: string) => void;
  onAddToDictionary: (word: string) => void;
}

const SHADOW_CSS = `
:host {
  all: initial;
  position: fixed;
  inset: 0;
  pointer-events: none;
  z-index: 2147483646;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
}

.vc-layer {
  position: fixed;
  inset: 0;
  pointer-events: none;
}

.vc-underline {
  position: fixed;
  pointer-events: auto;
  cursor: pointer;
  box-sizing: border-box;
  border-bottom: 2px solid #ef4444;
  background: rgba(239, 68, 68, 0.06);
  border-radius: 2px;
  transition: background 0.12s ease;
}

.vc-underline:hover {
  background: rgba(239, 68, 68, 0.16);
}

.vc-underline.vc-warn {
  border-bottom-color: #f59e0b;
  background: rgba(245, 158, 11, 0.07);
}

.vc-underline.vc-warn:hover {
  background: rgba(245, 158, 11, 0.18);
}

.vc-underline.vc-context {
  border-bottom-color: #2563eb;
  background: rgba(37, 99, 235, 0.07);
}

.vc-underline.vc-context:hover {
  background: rgba(37, 99, 235, 0.16);
}

.vc-badge {
  position: fixed;
  pointer-events: auto;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 24px;
  height: 24px;
  padding: 0 7px;
  border-radius: 999px;
  font-size: 11px;
  font-weight: 700;
  color: #ffffff;
  background: linear-gradient(135deg, #059669, #10b981);
  box-shadow: 0 2px 8px rgba(15, 23, 42, 0.22);
  user-select: none;
  transition: transform 0.15s ease, background 0.15s ease;
}

.vc-badge:hover {
  transform: scale(1.08);
}

.vc-badge.has-errors {
  background: linear-gradient(135deg, #dc2626, #ef4444);
}

.vc-popover {
  position: fixed;
  pointer-events: auto;
  width: 290px;
  background: #ffffff;
  color: #0f172a;
  border: 1px solid #e2e8f0;
  border-radius: 12px;
  box-shadow: 0 12px 32px rgba(15, 23, 42, 0.18), 0 2px 6px rgba(15, 23, 42, 0.08);
  padding: 12px;
  font-size: 13px;
  line-height: 1.4;
  z-index: 2147483647;
  animation: vcFadeIn 0.12s ease-out;
}

@keyframes vcFadeIn {
  from { opacity: 0; transform: translateY(4px); }
  to { opacity: 1; transform: translateY(0); }
}

.vc-pop-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 6px;
}

.vc-kind {
  font-size: 11px;
  font-weight: 700;
  padding: 2px 8px;
  border-radius: 999px;
  background: #fee2e2;
  color: #b91c1c;
}

.vc-kind.vc-warn {
  background: #fef3c7;
  color: #b45309;
}

.vc-kind.vc-context {
  background: #dbeafe;
  color: #1d4ed8;
}

.vc-close {
  border: none;
  background: transparent;
  color: #94a3b8;
  font-size: 16px;
  cursor: pointer;
  line-height: 1;
  padding: 2px 4px;
}

.vc-close:hover {
  color: #334155;
}

.vc-wrong-word {
  font-size: 13px;
  color: #dc2626;
  text-decoration: line-through;
  font-weight: 600;
  margin-bottom: 4px;
}

.vc-wrong-word.vc-context {
  color: #1d4ed8;
}

.vc-msg {
  font-size: 12px;
  color: #475569;
  margin-bottom: 10px;
}

.vc-suggs {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-bottom: 10px;
}

.vc-sugg-btn {
  border: none;
  background: #10b981;
  color: #ffffff;
  font-weight: 600;
  font-size: 13px;
  padding: 5px 11px;
  border-radius: 7px;
  cursor: pointer;
  transition: background 0.12s ease, transform 0.1s ease;
}

.vc-sugg-btn:hover {
  background: #059669;
  transform: translateY(-1px);
}

.vc-no-sugg {
  font-size: 12px;
  color: #94a3b8;
  font-style: italic;
  margin-bottom: 10px;
}

.vc-actions {
  display: flex;
  gap: 8px;
  border-top: 1px solid #f1f5f9;
  padding-top: 8px;
}

.vc-action-btn {
  flex: 1;
  border: 1px solid #e2e8f0;
  background: #f8fafc;
  color: #334155;
  font-size: 11.5px;
  font-weight: 600;
  padding: 5px 8px;
  border-radius: 6px;
  cursor: pointer;
  transition: background 0.12s ease;
}

.vc-action-btn:hover {
  background: #e2e8f0;
}
`;

function kindLabel(kind: IssueKind): string {
  switch (kind) {
    case 'context':
      return 'Ngữ cảnh câu';
    case 'telex_vni':
      return 'Lỗi gõ Telex / VNI';
    case 'tone_position':
      return 'Vị trí dấu thanh';
    case 'consonant_rule':
      return 'Luật chính tả';
    case 'invalid_tone':
      return 'Thanh điệu không hợp lệ';
    default:
      return 'Sai chính tả';
  }
}

function kindClass(kind: IssueKind): string | null {
  if (kind === 'context') return 'vc-context';
  if (kind === 'tone_position' || kind === 'telex_vni') return 'vc-warn';
  return null;
}

export class VietCheckOverlay {
  public readonly host: HTMLDivElement;
  private shadow: ShadowRoot;
  private underlinesLayer: HTMLDivElement;
  private badgeEl: HTMLDivElement;
  private popoverEl: HTMLDivElement | null = null;
  private activeIssueRects: IssueRect[] = [];
  private callbacks: OverlayCallbacks;
  private hidePopoverTimer: number | null = null;

  constructor(callbacks: OverlayCallbacks) {
    this.callbacks = callbacks;

    // Security: closed Shadow DOM prevents host page scripts from inspecting or tampering with UI
    this.host = document.createElement('div');
    this.shadow = this.host.attachShadow({ mode: 'closed' });

    const style = document.createElement('style');
    style.textContent = SHADOW_CSS;
    this.shadow.appendChild(style);

    this.underlinesLayer = document.createElement('div');
    this.underlinesLayer.className = 'vc-layer';
    this.shadow.appendChild(this.underlinesLayer);

    this.badgeEl = document.createElement('div');
    this.badgeEl.className = 'vc-badge';
    this.badgeEl.style.display = 'none';
    this.badgeEl.title = 'VietCheck — Chính tả & Ngữ cảnh Tiếng Việt';
    this.badgeEl.addEventListener('mousedown', (e) => e.preventDefault());
    this.badgeEl.addEventListener('click', () => {
      if (this.activeIssueRects.length > 0) {
        this.showPopover(this.activeIssueRects[0]);
      }
    });
    this.shadow.appendChild(this.badgeEl);

    document.documentElement.appendChild(this.host);
  }

  public isEventInside(e: Event): boolean {
    return e.composedPath().includes(this.host);
  }

  public render(targetEl: HTMLElement | null, issueRects: IssueRect[], totalIssues: number) {
    this.activeIssueRects = issueRects;
    this.underlinesLayer.replaceChildren();

    if (!targetEl) {
      this.badgeEl.style.display = 'none';
      this.hidePopover();
      return;
    }

    const bounds = targetEl.getBoundingClientRect();
    const isVisible =
      bounds.width >= 20 &&
      bounds.height >= 12 &&
      bounds.bottom > 0 &&
      bounds.top < window.innerHeight;

    if (!isVisible) {
      this.badgeEl.style.display = 'none';
      this.hidePopover();
      return;
    }

    this.badgeEl.style.display = 'inline-flex';
    this.badgeEl.style.left = `${Math.max(4, bounds.right - 30)}px`;
    this.badgeEl.style.top = `${Math.max(4, bounds.bottom - Math.min(28, Math.max(20, bounds.height)))}px`;
    if (totalIssues > 0) {
      this.badgeEl.classList.add('has-errors');
      this.badgeEl.textContent = String(totalIssues);
    } else {
      this.badgeEl.classList.remove('has-errors');
      this.badgeEl.textContent = '✓';
    }

    for (const item of issueRects) {
      const line = document.createElement('div');
      line.className = 'vc-underline';
      const extraClass = kindClass(item.issue.kind);
      if (extraClass) {
        line.classList.add(extraClass);
      }
      line.style.left = `${item.rect.left}px`;
      line.style.top = `${item.rect.top}px`;
      line.style.width = `${Math.max(6, item.rect.width)}px`;
      line.style.height = `${Math.max(14, item.rect.height)}px`;

      line.addEventListener('mouseenter', () => {
        this.cancelHidePopover();
        this.showPopover(item);
      });
      line.addEventListener('mouseleave', () => {
        this.scheduleHidePopover();
      });
      line.addEventListener('mousedown', (e) => {
        e.preventDefault();
        this.cancelHidePopover();
        this.showPopover(item);
      });

      this.underlinesLayer.appendChild(line);
    }
  }

  public showPopover(item: IssueRect) {
    this.hidePopover();

    const pop = document.createElement('div');
    pop.className = 'vc-popover';
    pop.addEventListener('mouseenter', () => this.cancelHidePopover());
    pop.addEventListener('mouseleave', () => this.scheduleHidePopover());
    pop.addEventListener('mousedown', (e) => e.preventDefault());

    const topRow = document.createElement('div');
    topRow.className = 'vc-pop-top';

    const kindBadge = document.createElement('span');
    kindBadge.className = 'vc-kind';
    const extraClass = kindClass(item.issue.kind);
    if (extraClass) {
      kindBadge.classList.add(extraClass);
    }
    kindBadge.textContent = kindLabel(item.issue.kind);

    const closeBtn = document.createElement('button');
    closeBtn.className = 'vc-close';
    closeBtn.type = 'button';
    closeBtn.textContent = '×';
    closeBtn.addEventListener('click', () => this.hidePopover());

    topRow.appendChild(kindBadge);
    topRow.appendChild(closeBtn);
    pop.appendChild(topRow);

    const wrongWord = document.createElement('div');
    wrongWord.className = 'vc-wrong-word';
    if (item.issue.kind === 'context') {
      wrongWord.classList.add('vc-context');
    }
    wrongWord.textContent = item.issue.word;
    pop.appendChild(wrongWord);

    const msg = document.createElement('div');
    msg.className = 'vc-msg';
    msg.textContent = item.issue.message;
    pop.appendChild(msg);

    if (item.issue.suggestions.length > 0) {
      const suggsWrap = document.createElement('div');
      suggsWrap.className = 'vc-suggs';
      for (const s of item.issue.suggestions.slice(0, 5)) {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'vc-sugg-btn';
        btn.textContent = s;
        btn.addEventListener('click', () => {
          this.hidePopover();
          this.callbacks.onApplySuggestion(item.issue, s);
        });
        suggsWrap.appendChild(btn);
      }
      pop.appendChild(suggsWrap);
    } else {
      const noSugg = document.createElement('div');
      noSugg.className = 'vc-no-sugg';
      noSugg.textContent = 'Không tìm thấy gợi ý phù hợp.';
      pop.appendChild(noSugg);
    }

    const actions = document.createElement('div');
    actions.className = 'vc-actions';

    const ignoreBtn = document.createElement('button');
    ignoreBtn.type = 'button';
    ignoreBtn.className = 'vc-action-btn';
    ignoreBtn.textContent = 'Bỏ qua';
    ignoreBtn.addEventListener('click', () => {
      this.hidePopover();
      this.callbacks.onIgnoreWord(item.issue.word);
    });

    const addDictBtn = document.createElement('button');
    addDictBtn.type = 'button';
    addDictBtn.className = 'vc-action-btn';
    addDictBtn.textContent = '+ Từ điển';
    addDictBtn.addEventListener('click', () => {
      this.hidePopover();
      this.callbacks.onAddToDictionary(item.issue.word);
    });

    actions.appendChild(ignoreBtn);
    actions.appendChild(addDictBtn);
    pop.appendChild(actions);

    const popWidth = 290;
    const left = Math.min(
      Math.max(8, item.rect.left),
      window.innerWidth - popWidth - 12
    );
    const spaceBelow = window.innerHeight - (item.rect.top + item.rect.height);
    if (spaceBelow >= 180) {
      pop.style.top = `${item.rect.top + item.rect.height + 6}px`;
    } else {
      pop.style.bottom = `${window.innerHeight - item.rect.top + 6}px`;
    }
    pop.style.left = `${left}px`;

    this.shadow.appendChild(pop);
    this.popoverEl = pop;
  }

  public hidePopover() {
    this.cancelHidePopover();
    if (this.popoverEl) {
      this.popoverEl.remove();
      this.popoverEl = null;
    }
  }

  private scheduleHidePopover() {
    this.cancelHidePopover();
    this.hidePopoverTimer = window.setTimeout(() => {
      this.hidePopover();
    }, 220);
  }

  private cancelHidePopover() {
    if (this.hidePopoverTimer !== null) {
      window.clearTimeout(this.hidePopoverTimer);
      this.hidePopoverTimer = null;
    }
  }

  public clear() {
    this.render(null, [], 0);
  }
}
