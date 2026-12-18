export type ToneStyle = 'new' | 'old';

export type IssueKind =
  | 'context'
  | 'telex_vni'
  | 'tone_position'
  | 'consonant_rule'
  | 'invalid_tone'
  | 'misspelling';

export interface SpellIssue {
  /** UTF-16 start index matching JS String */
  start: number;
  /** UTF-16 end index matching JS String */
  end: number;
  word: string;
  kind: IssueKind;
  message: string;
  suggestions: string[];
}

export interface VietCheckSettings {
  enabled: boolean;
  toneStyle: ToneStyle;
  customWords: string[];
}

export const DEFAULT_SETTINGS: VietCheckSettings = {
  enabled: true,
  toneStyle: 'new',
  customWords: [],
};

export const STORAGE_KEY = 'vietcheck_settings_v1';

export type RuntimeMessage =
  | { type: 'CHECK_TEXT'; text: string }
  | { type: 'GET_SETTINGS' }
  | { type: 'UPDATE_SETTINGS'; patch: Partial<VietCheckSettings> }
  | { type: 'ADD_CUSTOM_WORD'; word: string }
  | { type: 'REMOVE_CUSTOM_WORD'; word: string };

export interface CheckTextResponse {
  ok: boolean;
  enabled: boolean;
  issues: SpellIssue[];
  elapsedMs?: number;
  error?: string;
}
