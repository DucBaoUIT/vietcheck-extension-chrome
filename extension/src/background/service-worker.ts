import init, { VietCheckEngine } from '../wasm/vietcheck_core';
import { loadSettings, saveSettings } from '../shared/storage';
import type {
  CheckTextResponse,
  SpellIssue,
  ToneStyle,
  VietCheckSettings,
} from '../shared/types';

const MAX_TEXT_LENGTH = 50_000;
const MAX_CUSTOM_WORDS = 2_000;
const MAX_WORD_LENGTH = 64;

let engine: VietCheckEngine | null = null;
let currentSettings: VietCheckSettings | null = null;
let initPromise: Promise<void> | null = null;

async function ensureInitialized(): Promise<void> {
  if (engine && currentSettings) return;
  if (!initPromise) {
    initPromise = (async () => {
      const wasmUrl = chrome.runtime.getURL('wasm/vietcheck_core_bg.wasm');
      await init({ module_or_path: wasmUrl });
      const settings = await loadSettings();
      currentSettings = settings;
      engine = new VietCheckEngine(settings.toneStyle);
      if (settings.customWords.length > 0) {
        engine.set_custom_words(settings.customWords);
      }
    })().catch((err) => {
      initPromise = null;
      throw err;
    });
  }
  await initPromise;
}

function isPlainObject(val: unknown): val is Record<string, unknown> {
  return typeof val === 'object' && val !== null && !Array.isArray(val);
}

function sanitizeToneStyle(val: unknown, fallback: ToneStyle): ToneStyle {
  return val === 'new' || val === 'old' ? val : fallback;
}

function sanitizeWord(val: unknown): string | null {
  if (typeof val !== 'string') return null;
  const cleaned = val.trim().toLowerCase();
  if (!cleaned || cleaned.length > MAX_WORD_LENGTH) return null;
  return cleaned;
}

function sanitizeWordList(val: unknown, fallback: string[]): string[] {
  if (!Array.isArray(val)) return fallback;
  const seen = new Set<string>();
  const out: string[] = [];
  for (const item of val) {
    if (out.length >= MAX_CUSTOM_WORDS) break;
    const cleaned = sanitizeWord(item);
    if (cleaned && !seen.has(cleaned)) {
      seen.add(cleaned);
      out.push(cleaned);
    }
  }
  return out;
}

chrome.runtime.onMessage.addListener(
  (message: unknown, sender, sendResponse) => {
    // Security: only accept messages originating from this extension itself
    if (sender.id !== chrome.runtime.id) {
      sendResponse({ ok: false, enabled: false, issues: [], error: 'Unauthorized sender' });
      return false;
    }

    if (!isPlainObject(message) || typeof message.type !== 'string') {
      sendResponse({ ok: false, enabled: false, issues: [], error: 'Invalid message payload' });
      return false;
    }

    (async () => {
      try {
        await ensureInitialized();
        if (!engine || !currentSettings) {
          sendResponse({ ok: false, enabled: false, issues: [], error: 'Engine not initialized' });
          return;
        }

        switch (message.type) {
          case 'CHECK_TEXT': {
            if (typeof message.text !== 'string') {
              sendResponse({ ok: false, enabled: false, issues: [], error: 'Invalid text field' });
              return;
            }
            if (!currentSettings.enabled) {
              const res: CheckTextResponse = { ok: true, enabled: false, issues: [] };
              sendResponse(res);
              return;
            }
            const boundedText =
              message.text.length > MAX_TEXT_LENGTH
                ? message.text.slice(0, MAX_TEXT_LENGTH)
                : message.text;
            const t0 = performance.now();
            const rawIssues = engine.check_text(boundedText) as SpellIssue[];
            const elapsedMs = Math.round((performance.now() - t0) * 100) / 100;
            const res: CheckTextResponse = {
              ok: true,
              enabled: true,
              issues: Array.isArray(rawIssues) ? rawIssues : [],
              elapsedMs,
            };
            sendResponse(res);
            return;
          }

          case 'GET_SETTINGS': {
            sendResponse({ ok: true, settings: currentSettings });
            return;
          }

          case 'UPDATE_SETTINGS': {
            if (!isPlainObject(message.patch)) {
              sendResponse({ ok: false, error: 'Invalid settings patch' });
              return;
            }
            const patch = message.patch;
            const next: VietCheckSettings = {
              enabled: typeof patch.enabled === 'boolean' ? patch.enabled : currentSettings.enabled,
              toneStyle: sanitizeToneStyle(patch.toneStyle, currentSettings.toneStyle),
              customWords:
                patch.customWords !== undefined
                  ? sanitizeWordList(patch.customWords, currentSettings.customWords)
                  : currentSettings.customWords,
            };
            currentSettings = next;
            engine.set_tone_style(next.toneStyle);
            engine.set_custom_words(next.customWords);
            await saveSettings(next);
            sendResponse({ ok: true, settings: next });
            return;
          }

          case 'ADD_CUSTOM_WORD': {
            const cleaned = sanitizeWord(message.word);
            if (!cleaned) {
              sendResponse({ ok: false, error: 'Invalid word' });
              return;
            }
            if (
              !currentSettings.customWords.includes(cleaned) &&
              currentSettings.customWords.length < MAX_CUSTOM_WORDS
            ) {
              const next: VietCheckSettings = {
                ...currentSettings,
                customWords: [...currentSettings.customWords, cleaned],
              };
              currentSettings = next;
              engine.add_custom_word(cleaned);
              await saveSettings(next);
            }
            sendResponse({ ok: true, settings: currentSettings });
            return;
          }

          case 'REMOVE_CUSTOM_WORD': {
            const cleaned = sanitizeWord(message.word);
            if (!cleaned) {
              sendResponse({ ok: false, error: 'Invalid word' });
              return;
            }
            const next: VietCheckSettings = {
              ...currentSettings,
              customWords: currentSettings.customWords.filter((w) => w !== cleaned),
            };
            currentSettings = next;
            engine.set_custom_words(next.customWords);
            await saveSettings(next);
            sendResponse({ ok: true, settings: currentSettings });
            return;
          }

          default:
            sendResponse({ ok: false, error: 'Unknown message type' });
        }
      } catch (err) {
        sendResponse({
          ok: false,
          enabled: false,
          issues: [],
          error: err instanceof Error ? err.message : String(err),
        });
      }
    })();

    return true;
  }
);
