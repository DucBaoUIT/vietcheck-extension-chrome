import type { CheckTextResponse, SpellIssue, ToneStyle, VietCheckSettings } from '../shared/types';

const toggleEnabled = document.getElementById('toggle-enabled') as HTMLInputElement;
const toneRadios = document.querySelectorAll<HTMLInputElement>('input[name="toneStyle"]');
const quickInput = document.getElementById('quick-input') as HTMLTextAreaElement;
const quickResults = document.getElementById('quick-results') as HTMLDivElement;
const customWordInput = document.getElementById('custom-word-input') as HTMLInputElement;
const addWordBtn = document.getElementById('add-word-btn') as HTMLButtonElement;
const customWordsList = document.getElementById('custom-words-list') as HTMLDivElement;
const dictCount = document.getElementById('dict-count') as HTMLSpanElement;

let quickTimer: number | null = null;

function renderSettings(settings: VietCheckSettings) {
  toggleEnabled.checked = settings.enabled;
  toneRadios.forEach((radio) => {
    radio.checked = radio.value === settings.toneStyle;
  });

  dictCount.textContent = String(settings.customWords.length);
  customWordsList.replaceChildren();

  if (settings.customWords.length === 0) {
    const empty = document.createElement('span');
    empty.className = 'empty-hint';
    empty.textContent = 'Chưa có từ nào.';
    customWordsList.appendChild(empty);
    return;
  }

  for (const word of settings.customWords) {
    const chip = document.createElement('span');
    chip.className = 'chip';
    chip.textContent = word;

    const removeBtn = document.createElement('button');
    removeBtn.type = 'button';
    removeBtn.textContent = '×';
    removeBtn.title = 'Xóa khỏi từ điển';
    removeBtn.addEventListener('click', async () => {
      const res = await chrome.runtime.sendMessage({ type: 'REMOVE_CUSTOM_WORD', word });
      if (res?.ok && res.settings) {
        renderSettings(res.settings);
        runQuickCheck();
      }
    });

    chip.appendChild(removeBtn);
    customWordsList.appendChild(chip);
  }
}

async function runQuickCheck() {
  const text = quickInput.value;
  if (!text.trim()) {
    quickResults.replaceChildren();
    return;
  }
  const res = (await chrome.runtime.sendMessage({
    type: 'CHECK_TEXT',
    text,
  })) as CheckTextResponse;

  quickResults.replaceChildren();

  if (!res?.ok) {
    const errEl = document.createElement('span');
    errEl.className = 'quick-muted';
    errEl.textContent = res?.error || 'Không thể kiểm tra.';
    quickResults.appendChild(errEl);
    return;
  }

  if (!res.enabled) {
    const offEl = document.createElement('span');
    offEl.className = 'quick-muted';
    offEl.textContent = 'VietCheck đang tạm tắt.';
    quickResults.appendChild(offEl);
    return;
  }

  if (res.issues.length === 0) {
    const okEl = document.createElement('span');
    okEl.className = 'quick-ok';
    okEl.textContent = `✓ Không phát hiện lỗi chính tả (${res.elapsedMs ?? 0}ms)`;
    quickResults.appendChild(okEl);
    return;
  }

  for (const issue of res.issues) {
    quickResults.appendChild(createIssueRow(issue));
  }
}

function createIssueRow(issue: SpellIssue): HTMLElement {
  const row = document.createElement('div');
  row.className = issue.kind === 'context' ? 'quick-item quick-item-context' : 'quick-item';

  const header = document.createElement('div');
  header.className = 'quick-item-header';

  const wordEl = document.createElement('span');
  wordEl.className = issue.kind === 'context' ? 'quick-word quick-word-context' : 'quick-word';
  wordEl.textContent = issue.word;

  header.appendChild(wordEl);
  row.appendChild(header);

  const msgEl = document.createElement('div');
  msgEl.className = 'quick-msg';
  msgEl.textContent = issue.message;
  row.appendChild(msgEl);

  if (issue.suggestions.length > 0) {
    const suggs = document.createElement('div');
    suggs.className = 'quick-suggs';
    for (const s of issue.suggestions.slice(0, 4)) {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'quick-sugg-btn';
      btn.textContent = s;
      btn.addEventListener('click', () => {
        const val = quickInput.value;
        if (val.slice(issue.start, issue.end) === issue.word) {
          quickInput.value = val.slice(0, issue.start) + s + val.slice(issue.end);
          runQuickCheck();
        }
      });
      suggs.appendChild(btn);
    }
    row.appendChild(suggs);
  }

  return row;
}

async function init() {
  const res = await chrome.runtime.sendMessage({ type: 'GET_SETTINGS' });
  if (res?.ok && res.settings) {
    renderSettings(res.settings);
  }

  toggleEnabled.addEventListener('change', async () => {
    const updated = await chrome.runtime.sendMessage({
      type: 'UPDATE_SETTINGS',
      patch: { enabled: toggleEnabled.checked },
    });
    if (updated?.ok && updated.settings) {
      renderSettings(updated.settings);
      runQuickCheck();
    }
  });

  toneRadios.forEach((radio) => {
    radio.addEventListener('change', async () => {
      if (!radio.checked) return;
      const updated = await chrome.runtime.sendMessage({
        type: 'UPDATE_SETTINGS',
        patch: { toneStyle: radio.value as ToneStyle },
      });
      if (updated?.ok && updated.settings) {
        renderSettings(updated.settings);
        runQuickCheck();
      }
    });
  });

  quickInput.addEventListener('input', () => {
    if (quickTimer !== null) window.clearTimeout(quickTimer);
    quickTimer = window.setTimeout(runQuickCheck, 180);
  });

  const handleAddWord = async () => {
    const word = customWordInput.value.trim();
    if (!word) return;
    const res = await chrome.runtime.sendMessage({ type: 'ADD_CUSTOM_WORD', word });
    if (res?.ok && res.settings) {
      customWordInput.value = '';
      renderSettings(res.settings);
      runQuickCheck();
    }
  };

  addWordBtn.addEventListener('click', handleAddWord);
  customWordInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') handleAddWord();
  });
}

init();
