import { DEFAULT_SETTINGS, STORAGE_KEY, type VietCheckSettings } from './types';

export async function loadSettings(): Promise<VietCheckSettings> {
  try {
    const data = await chrome.storage.sync.get(STORAGE_KEY);
    const saved = data[STORAGE_KEY] as Partial<VietCheckSettings> | undefined;
    return {
      enabled: typeof saved?.enabled === 'boolean' ? saved.enabled : DEFAULT_SETTINGS.enabled,
      toneStyle: saved?.toneStyle === 'old' || saved?.toneStyle === 'new' ? saved.toneStyle : DEFAULT_SETTINGS.toneStyle,
      customWords: Array.isArray(saved?.customWords)
        ? saved.customWords.filter((w): w is string => typeof w === 'string')
        : [],
    };
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

export async function saveSettings(settings: VietCheckSettings): Promise<void> {
  await chrome.storage.sync.set({ [STORAGE_KEY]: settings });
}
