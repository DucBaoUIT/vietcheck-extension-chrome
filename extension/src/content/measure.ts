import type { SpellIssue } from '../shared/types';

export interface IssueRect {
  issue: SpellIssue;
  issueIndex: number;
  rect: { left: number; top: number; width: number; height: number };
}

export interface TextNodeSegment {
  node: Text;
  start: number;
  end: number;
}

const SENSITIVE_AUTOCOMPLETE_RE =
  /(password|cc-|one-time-code|webauthn)/i;
const SENSITIVE_ATTR_RE =
  /\b(password|passwd|pwd|otp|otp_code|cvv|cvc|credit_?card|card_?number|pin_?code|api_?key|access_?token|private_?key)\b/i;

function isSensitiveField(el: HTMLElement): boolean {
  if (el.getAttribute('data-vietcheck') === 'off') return true;

  const autocomplete = el.getAttribute('autocomplete') ?? '';
  if (autocomplete && SENSITIVE_AUTOCOMPLETE_RE.test(autocomplete)) {
    return true;
  }

  const attrs = [
    el.getAttribute('name') ?? '',
    el.id ?? '',
  ].join(' ');
  if (attrs && SENSITIVE_ATTR_RE.test(attrs)) {
    return true;
  }

  return false;
}

export function isEditableElement(el: Element | null, overlayHost?: HTMLElement): el is HTMLElement {
  if (!el || !(el instanceof HTMLElement)) return false;
  if (overlayHost && (el === overlayHost || overlayHost.contains(el))) return false;
  if (isSensitiveField(el)) return false;

  if (el instanceof HTMLTextAreaElement) {
    return !el.readOnly && !el.disabled;
  }
  if (el instanceof HTMLInputElement) {
    const allowed = new Set(['text', 'search', '']);
    return allowed.has(el.type) && !el.readOnly && !el.disabled;
  }
  if (el.isContentEditable) {
    return true;
  }
  return false;
}

export function getEditableRoot(el: HTMLElement): HTMLElement {
  if (el instanceof HTMLTextAreaElement || el instanceof HTMLInputElement) {
    return el;
  }
  let curr: HTMLElement = el;
  while (curr.parentElement && curr.parentElement.isContentEditable) {
    curr = curr.parentElement;
  }
  return curr;
}

export function extractText(el: HTMLElement): { text: string; segments: TextNodeSegment[] } {
  if (el instanceof HTMLTextAreaElement || el instanceof HTMLInputElement) {
    return { text: el.value, segments: [] };
  }

  const segments: TextNodeSegment[] = [];
  const parts: string[] = [];
  let offset = 0;

  const walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
  let node: Node | null;
  while ((node = walker.nextNode())) {
    const textNode = node as Text;
    const val = textNode.nodeValue ?? '';
    if (val.length === 0) continue;
    segments.push({ node: textNode, start: offset, end: offset + val.length });
    parts.push(val);
    offset += val.length;
  }

  return { text: parts.join(''), segments };
}

const MIRROR_STYLE_PROPS: (keyof CSSStyleDeclaration)[] = [
  'direction',
  'boxSizing',
  'width',
  'height',
  'overflowX',
  'overflowY',
  'borderTopWidth',
  'borderRightWidth',
  'borderBottomWidth',
  'borderLeftWidth',
  'borderStyle',
  'paddingTop',
  'paddingRight',
  'paddingBottom',
  'paddingLeft',
  'fontStyle',
  'fontVariant',
  'fontWeight',
  'fontStretch',
  'fontSize',
  'fontSizeAdjust',
  'lineHeight',
  'fontFamily',
  'textAlign',
  'textTransform',
  'textIndent',
  'textDecoration',
  'letterSpacing',
  'wordSpacing',
  'tabSize',
];

let sharedMirror: HTMLDivElement | null = null;

function getMirror(): HTMLDivElement {
  if (!sharedMirror) {
    sharedMirror = document.createElement('div');
    sharedMirror.setAttribute('aria-hidden', 'true');
    sharedMirror.style.position = 'fixed';
    sharedMirror.style.top = '-99999px';
    sharedMirror.style.left = '-99999px';
    sharedMirror.style.visibility = 'hidden';
    sharedMirror.style.pointerEvents = 'none';
    sharedMirror.style.zIndex = '-1';
    document.documentElement.appendChild(sharedMirror);
  }
  return sharedMirror;
}

export function measureIssues(
  el: HTMLElement,
  issues: SpellIssue[],
  segments: TextNodeSegment[]
): IssueRect[] {
  if (issues.length === 0) return [];
  const bounds = el.getBoundingClientRect();
  if (bounds.width === 0 || bounds.height === 0) return [];

  if (el instanceof HTMLTextAreaElement || el instanceof HTMLInputElement) {
    return measureInputOrTextarea(el, issues, bounds);
  }
  return measureContentEditable(issues, segments, bounds);
}

function measureInputOrTextarea(
  el: HTMLTextAreaElement | HTMLInputElement,
  issues: SpellIssue[],
  bounds: DOMRect
): IssueRect[] {
  const mirror = getMirror();
  const computed = window.getComputedStyle(el);

  for (const prop of MIRROR_STYLE_PROPS) {
    const val = computed[prop];
    if (typeof val === 'string') {
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      (mirror.style as any)[prop] = val;
    }
  }

  const isInput = el instanceof HTMLInputElement;
  mirror.style.whiteSpace = isInput ? 'pre' : 'pre-wrap';
  mirror.style.wordWrap = isInput ? 'normal' : 'break-word';
  mirror.style.overflowWrap = isInput ? 'normal' : 'break-word';
  mirror.style.width = `${bounds.width}px`;
  mirror.style.height = 'auto';

  const text = el.value;
  const sorted = issues
    .map((issue, issueIndex) => ({ issue, issueIndex }))
    .sort((a, b) => a.issue.start - b.issue.start);

  mirror.replaceChildren();
  let cursor = 0;
  const spans: { span: HTMLSpanElement; issue: SpellIssue; issueIndex: number }[] = [];

  for (const { issue, issueIndex } of sorted) {
    if (issue.start < cursor || issue.end > text.length) continue;
    if (issue.start > cursor) {
      mirror.appendChild(document.createTextNode(text.slice(cursor, issue.start)));
    }
    const span = document.createElement('span');
    span.textContent = text.slice(issue.start, issue.end);
    mirror.appendChild(span);
    spans.push({ span, issue, issueIndex });
    cursor = issue.end;
  }
  if (cursor < text.length) {
    mirror.appendChild(document.createTextNode(text.slice(cursor)));
  }

  const mirrorRect = mirror.getBoundingClientRect();
  const results: IssueRect[] = [];

  for (const { span, issue, issueIndex } of spans) {
    const rects = span.getClientRects();
    for (const r of Array.from(rects)) {
      const left = bounds.left + (r.left - mirrorRect.left) - el.scrollLeft;
      const top = bounds.top + (r.top - mirrorRect.top) - el.scrollTop;
      const width = r.width;
      const height = r.height;

      if (
        left + width < bounds.left + 2 ||
        left > bounds.right - 2 ||
        top + height < bounds.top + 2 ||
        top > bounds.bottom - 2
      ) {
        continue;
      }

      const clippedLeft = Math.max(left, bounds.left + 2);
      const clippedRight = Math.min(left + width, bounds.right - 2);
      if (clippedRight <= clippedLeft) continue;

      results.push({
        issue,
        issueIndex,
        rect: {
          left: clippedLeft,
          top,
          width: clippedRight - clippedLeft,
          height,
        },
      });
    }
  }

  return results;
}

function measureContentEditable(
  issues: SpellIssue[],
  segments: TextNodeSegment[],
  bounds: DOMRect
): IssueRect[] {
  const results: IssueRect[] = [];

  for (let issueIndex = 0; issueIndex < issues.length; issueIndex++) {
    const issue = issues[issueIndex];
    const range = createRangeForOffsets(segments, issue.start, issue.end);
    if (!range) continue;

    const rects = range.getClientRects();
    for (const r of Array.from(rects)) {
      if (r.width === 0 || r.height === 0) continue;
      if (
        r.right < bounds.left ||
        r.left > bounds.right ||
        r.bottom < bounds.top ||
        r.top > bounds.bottom
      ) {
        continue;
      }
      results.push({
        issue,
        issueIndex,
        rect: {
          left: r.left,
          top: r.top,
          width: r.width,
          height: r.height,
        },
      });
    }
  }

  return results;
}

export function createRangeForOffsets(
  segments: TextNodeSegment[],
  start: number,
  end: number
): Range | null {
  let startNode: Text | null = null;
  let startOffset = 0;
  let endNode: Text | null = null;
  let endOffset = 0;

  for (const seg of segments) {
    if (!startNode && start >= seg.start && start <= seg.end) {
      startNode = seg.node;
      startOffset = start - seg.start;
    }
    if (end >= seg.start && end <= seg.end) {
      endNode = seg.node;
      endOffset = end - seg.start;
      break;
    }
  }

  if (!startNode || !endNode) return null;
  try {
    const range = document.createRange();
    range.setStart(startNode, startOffset);
    range.setEnd(endNode, endOffset);
    return range;
  } catch {
    return null;
  }
}

export function replaceIssueInElement(
  el: HTMLElement,
  issue: SpellIssue,
  replacement: string,
  segments: TextNodeSegment[]
): boolean {
  // Guard against stale offsets: verify exact text match before replacing
  if (el instanceof HTMLTextAreaElement || el instanceof HTMLInputElement) {
    if (el.value.slice(issue.start, issue.end) !== issue.word) {
      return false;
    }
    el.focus();
    el.setSelectionRange(issue.start, issue.end);
    const inserted = document.execCommand('insertText', false, replacement);
    if (!inserted) {
      el.setRangeText(replacement, issue.start, issue.end, 'end');
      el.dispatchEvent(
        new InputEvent('input', {
          bubbles: true,
          inputType: 'insertReplacementText',
          data: replacement,
        })
      );
    }
    return true;
  }

  if (el.isContentEditable) {
    const range = createRangeForOffsets(segments, issue.start, issue.end);
    if (!range || range.toString() !== issue.word) return false;
    el.focus();
    const sel = window.getSelection();
    if (sel) {
      sel.removeAllRanges();
      sel.addRange(range);
      const inserted = document.execCommand('insertText', false, replacement);
      if (inserted) return true;
    }
    range.deleteContents();
    range.insertNode(document.createTextNode(replacement));
    el.dispatchEvent(new InputEvent('input', { bubbles: true }));
    return true;
  }

  return false;
}
