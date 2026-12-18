mod context;
mod dictionary;
mod suggester;
mod telex_vni;
mod vietnamese;

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::context::{ContextChecker, WordToken};
use crate::dictionary::Dictionary;
use crate::telex_vni::try_decode_telex_vni;
use crate::vietnamese::{
    check_syllable, is_vietnamese_letter, match_casing, normalize_nfc, SyllableCheck, ToneStyle,
};

/// Security & DoS protection limits
const MAX_TEXT_CHARS: usize = 50_000;
const MAX_ISSUES: usize = 200;
const MAX_CUSTOM_WORDS: usize = 2_000;
const MAX_CUSTOM_WORD_CHARS: usize = 64;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellIssue {
    /// Start offset in UTF-16 code units (matches JavaScript String indices)
    pub start: usize,
    /// End offset in UTF-16 code units (matches JavaScript String indices)
    pub end: usize,
    pub word: String,
    /// "context" | "telex_vni" | "tone_position" | "consonant_rule" | "invalid_tone" | "misspelling"
    pub kind: String,
    pub message: String,
    pub suggestions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckOptions {
    #[serde(default)]
    pub ignore_uppercase: bool,
    #[serde(default)]
    pub ignore_capitalized_mid_sentence: bool,
}

impl Default for CheckOptions {
    fn default() -> Self {
        Self {
            ignore_uppercase: true,
            ignore_capitalized_mid_sentence: false,
        }
    }
}

#[wasm_bindgen]
pub struct VietCheckEngine {
    style: ToneStyle,
    dict: Dictionary,
    context_checker: ContextChecker,
}

#[wasm_bindgen]
impl VietCheckEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(tone_style: Option<String>) -> Self {
        let style = tone_style
            .as_deref()
            .map(ToneStyle::from_str)
            .unwrap_or(ToneStyle::New);
        let dict = Dictionary::new(style);
        let context_checker = ContextChecker::new();
        Self {
            style,
            dict,
            context_checker,
        }
    }

    pub fn set_tone_style(&mut self, tone_style: &str) {
        let new_style = ToneStyle::from_str(tone_style);
        if new_style != self.style {
            self.style = new_style;
            self.dict.rebuild_candidates(new_style);
        }
    }

    pub fn add_custom_word(&mut self, word: &str) {
        if self.dict.custom_words.len() >= MAX_CUSTOM_WORDS {
            return;
        }
        let trimmed = word.trim();
        if trimmed.is_empty() || trimmed.chars().count() > MAX_CUSTOM_WORD_CHARS {
            return;
        }
        let normalized = normalize_nfc(trimmed);
        self.dict.add_custom_word(&normalized);
    }

    pub fn set_custom_words(&mut self, words: JsValue) {
        if let Ok(list) = serde_wasm_bindgen::from_value::<Vec<String>>(words) {
            let normalized: Vec<String> = list
                .into_iter()
                .take(MAX_CUSTOM_WORDS)
                .map(|w| w.trim().to_string())
                .filter(|w| !w.is_empty() && w.chars().count() <= MAX_CUSTOM_WORD_CHARS)
                .map(|w| normalize_nfc(&w))
                .collect();
            self.dict.set_custom_words(normalized);
        }
    }

    pub fn check_text(&self, text: &str) -> JsValue {
        let issues = self.check_text_native(text, &CheckOptions::default());
        serde_wasm_bindgen::to_value(&issues).unwrap_or(JsValue::NULL)
    }

    pub fn candidate_count(&self) -> usize {
        self.dict.candidates.len()
    }
}

impl VietCheckEngine {
    pub fn check_text_native(&self, text: &str, options: &CheckOptions) -> Vec<SpellIssue> {
        let mut issues = Vec::new();
        let tokens = tokenize_utf16(text, MAX_TEXT_CHARS);
        let mut flagged_token_indices = HashSet::new();

        // Pass 1: Syllable-level spelling, phonology, tone placement, and Telex/VNI checks
        for (tok_idx, token) in tokens.iter().enumerate() {
            if issues.len() >= MAX_ISSUES {
                break;
            }

            let raw = &token.text;

            // Skip pure numbers
            if raw.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }

            // Skip ALL-CAPS ASCII acronyms (e.g. NASA, HTML, API)
            if options.ignore_uppercase
                && raw.chars().count() >= 2
                && raw.chars().all(|c| !c.is_alphabetic() || c.is_uppercase())
                && raw.chars().all(|c| c.is_ascii_alphabetic())
            {
                continue;
            }

            let lower = &token.lower;
            if self.dict.is_ignored_or_custom(lower) {
                continue;
            }

            // 1. Check syllable rules
            match check_syllable(lower, self.style) {
                SyllableCheck::Valid => continue,
                SyllableCheck::ConsonantRule { corrected, message } => {
                    flagged_token_indices.insert(tok_idx);
                    issues.push(SpellIssue {
                        start: token.utf16_start,
                        end: token.utf16_end,
                        word: raw.clone(),
                        kind: "consonant_rule".to_string(),
                        message,
                        suggestions: vec![match_casing(raw, &corrected)],
                    });
                    continue;
                }
                SyllableCheck::WrongTonePosition { corrected, message } => {
                    flagged_token_indices.insert(tok_idx);
                    issues.push(SpellIssue {
                        start: token.utf16_start,
                        end: token.utf16_end,
                        word: raw.clone(),
                        kind: "tone_position".to_string(),
                        message,
                        suggestions: vec![match_casing(raw, &corrected)],
                    });
                    continue;
                }
                SyllableCheck::InvalidStopTone {
                    suggestions,
                    message,
                } => {
                    flagged_token_indices.insert(tok_idx);
                    let cased: Vec<String> = suggestions
                        .iter()
                        .map(|s| match_casing(raw, s))
                        .collect();
                    issues.push(SpellIssue {
                        start: token.utf16_start,
                        end: token.utf16_end,
                        word: raw.clone(),
                        kind: "invalid_tone".to_string(),
                        message,
                        suggestions: cased,
                    });
                    continue;
                }
                SyllableCheck::InvalidStructure => {}
            }

            // 2. Try Telex / VNI mistype detection
            if let Some((decoded, method)) = try_decode_telex_vni(lower, self.style) {
                flagged_token_indices.insert(tok_idx);
                let mut suggestions = vec![match_casing(raw, &decoded)];
                for s in suggester::suggest(&decoded, &self.dict, 3) {
                    let cased = match_casing(raw, &s);
                    if !suggestions.contains(&cased) {
                        suggestions.push(cased);
                    }
                }
                issues.push(SpellIssue {
                    start: token.utf16_start,
                    end: token.utf16_end,
                    word: raw.clone(),
                    kind: "telex_vni".to_string(),
                    message: format!(
                        "Có vẻ bạn bị lỗi gõ {} cho từ '{}'.",
                        method,
                        match_casing(raw, &decoded)
                    ),
                    suggestions,
                });
                continue;
            }

            // Skip words containing digits that weren't VNI (e.g., "v2", "100k", "3d")
            if raw.chars().any(|c| c.is_ascii_digit()) {
                continue;
            }

            // 3. General misspelling -> weighted suggestions
            flagged_token_indices.insert(tok_idx);
            let raw_suggestions = suggester::suggest(lower, &self.dict, 5);
            let suggestions: Vec<String> = raw_suggestions
                .into_iter()
                .map(|s| match_casing(raw, &s))
                .collect();

            issues.push(SpellIssue {
                start: token.utf16_start,
                end: token.utf16_end,
                word: raw.clone(),
                kind: "misspelling".to_string(),
                message: "Từ không đúng cấu trúc chính tả tiếng Việt.".to_string(),
                suggestions,
            });
        }

        // Pass 2: Sentence / clause-level contextual phrase checking
        if issues.len() < MAX_ISSUES {
            let ctx_issues = self
                .context_checker
                .check_tokens(&tokens, &flagged_token_indices);
            for ci in ctx_issues {
                if issues.len() >= MAX_ISSUES {
                    break;
                }
                // Respect user's custom dictionary for phrases too
                if self.dict.is_ignored_or_custom(&ci.phrase.to_lowercase()) {
                    continue;
                }
                issues.push(SpellIssue {
                    start: ci.utf16_start,
                    end: ci.utf16_end,
                    word: ci.phrase,
                    kind: "context".to_string(),
                    message: ci.message,
                    suggestions: vec![ci.suggestion],
                });
            }
        }

        // Sort all issues in reading order
        issues.sort_by_key(|i| i.start);
        issues
    }
}

/// Tokenize text into word tokens while tracking exact UTF-16 code unit offsets and clause boundaries.
fn tokenize_utf16(text: &str, max_chars: usize) -> Vec<WordToken> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = text.chars().take(max_chars).collect();
    let mut utf16_positions: Vec<usize> = Vec::with_capacity(chars.len() + 1);
    let mut acc = 0usize;
    for &c in &chars {
        utf16_positions.push(acc);
        acc += c.len_utf16();
    }
    utf16_positions.push(acc);

    let mut clause_id = 0usize;
    let mut i = 0;

    while i < chars.len() {
        if chars[i].is_whitespace() {
            if chars[i] == '\n' || chars[i] == '\r' {
                clause_id += 1;
            }
            i += 1;
            continue;
        }

        let chunk_start = i;
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        let chunk: String = chars[chunk_start..i].iter().collect();
        let is_url_or_email = chunk.contains("://")
            || chunk.contains('@')
            || chunk.starts_with("www.")
            || chunk.starts_with('#')
            || chunk.contains(".com")
            || chunk.contains(".vn")
            || chunk.contains(".org")
            || chunk.contains(".net");

        if is_url_or_email {
            clause_id += 1;
            continue;
        }

        let mut j = chunk_start;
        while j < i {
            if is_word_char(chars[j]) {
                let w_start = j;
                while j < i && is_word_char(chars[j]) {
                    j += 1;
                }
                let word: String = chars[w_start..j].iter().collect();
                let lower = normalize_nfc(&word).to_lowercase();
                tokens.push(WordToken {
                    text: word,
                    lower,
                    utf16_start: utf16_positions[w_start],
                    utf16_end: utf16_positions[j],
                    clause_id,
                });
            } else {
                if is_clause_separator(chars[j]) {
                    clause_id += 1;
                }
                j += 1;
            }
        }
    }

    tokens
}

fn is_word_char(c: char) -> bool {
    is_vietnamese_letter(c) || c.is_ascii_digit() || is_combining_mark(c)
}

fn is_combining_mark(c: char) -> bool {
    ('\u{0300}'..='\u{036F}').contains(&c)
}

fn is_clause_separator(c: char) -> bool {
    matches!(
        c,
        ',' | '.' | '!' | '?' | ';' | ':' | '(' | ')' | '[' | ']' | '{' | '}' | '"' | '“' | '”' | '—' | '–' | '/'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_vietnamese_sentence() {
        let engine = VietCheckEngine::new(Some("new".to_string()));
        let text = "Xin chào! Hôm nay trời rất đẹp, tôi đang học tiếng Việt và viết phần mềm bằng Rust.";
        let issues = engine.check_text_native(text, &CheckOptions::default());
        assert!(issues.is_empty(), "Expected no issues, got: {:?}", issues);
    }

    #[test]
    fn test_telex_and_vni_detection() {
        let engine = VietCheckEngine::new(Some("new".to_string()));
        let text = "Tooi dang hocj tieengs Vieetj va nguoiwf ban5 tieng61.";
        let issues = engine.check_text_native(text, &CheckOptions::default());

        let words: Vec<(&str, &str, Option<&str>)> = issues
            .iter()
            .map(|i| {
                (
                    i.word.as_str(),
                    i.kind.as_str(),
                    i.suggestions.first().map(|s| s.as_str()),
                )
            })
            .collect();

        assert!(words.contains(&("Tooi", "telex_vni", Some("Tôi"))), "{:?}", words);
        assert!(words.contains(&("hocj", "telex_vni", Some("học"))), "{:?}", words);
        assert!(words.contains(&("tieengs", "telex_vni", Some("tiếng"))), "{:?}", words);
        assert!(words.contains(&("Vieetj", "telex_vni", Some("Việt"))), "{:?}", words);
        assert!(words.contains(&("nguoiwf", "telex_vni", Some("người"))), "{:?}", words);
        assert!(words.contains(&("ban5", "telex_vni", Some("bạn"))), "{:?}", words);
        assert!(words.contains(&("tieng61", "telex_vni", Some("tiếng"))), "{:?}", words);
    }

    #[test]
    fn test_consonant_rules() {
        let engine = VietCheckEngine::new(Some("new".to_string()));
        let text = "Cái gế này ngĩ là ciểm tra ká.";
        let issues = engine.check_text_native(text, &CheckOptions::default());

        let find = |w: &str| issues.iter().find(|i| i.word == w);
        assert_eq!(find("gế").unwrap().suggestions[0], "ghế");
        assert_eq!(find("ngĩ").unwrap().suggestions[0], "nghĩ");
        assert_eq!(find("ciểm").unwrap().suggestions[0], "kiểm");
        assert_eq!(find("ká").unwrap().suggestions[0], "cá");
    }

    #[test]
    fn test_tone_position_new_vs_old() {
        let engine_new = VietCheckEngine::new(Some("new".to_string()));
        let issues_new = engine_new.check_text_native("hòa bình và khỏe mạnh", &CheckOptions::default());
        assert_eq!(issues_new.len(), 2, "{:?}", issues_new);
        assert_eq!(issues_new[0].suggestions[0], "hoà");
        assert_eq!(issues_new[1].suggestions[0], "khoẻ");

        let engine_old = VietCheckEngine::new(Some("old".to_string()));
        let issues_old = engine_old.check_text_native("hoà bình và khoẻ mạnh", &CheckOptions::default());
        assert_eq!(issues_old.len(), 2, "{:?}", issues_old);
        assert_eq!(issues_old[0].suggestions[0], "hòa");
        assert_eq!(issues_old[1].suggestions[0], "khỏe");
    }

    #[test]
    fn test_stop_coda_tone_rule() {
        let engine = VietCheckEngine::new(Some("new".to_string()));
        let issues = engine.check_text_native("Tôi hoc bài rất tôt.", &CheckOptions::default());
        assert_eq!(issues.len(), 2, "{:?}", issues);
        assert_eq!(issues[0].kind, "invalid_tone");
        assert!(issues[0].suggestions.contains(&"học".to_string()));
        assert!(issues[1].suggestions.contains(&"tốt".to_string()));
    }

    #[test]
    fn test_gi_and_qu_special_cases() {
        let engine = VietCheckEngine::new(Some("new".to_string()));
        let text = "Gì vậy? Giữ gìn quốc gia, giếng nước, giết thời gian, quý giá, quyền lợi.";
        let issues = engine.check_text_native(text, &CheckOptions::default());
        assert!(issues.is_empty(), "Expected no issues, got: {:?}", issues);
    }

    #[test]
    fn test_utf16_offsets_match_js() {
        let engine = VietCheckEngine::new(Some("new".to_string()));
        let text = "Tôi gế";
        let issues = engine.check_text_native(text, &CheckOptions::default());
        assert_eq!(issues.len(), 1);
        let utf16: Vec<u16> = text.encode_utf16().collect();
        let slice = String::from_utf16(&utf16[issues[0].start..issues[0].end]).unwrap();
        assert_eq!(slice, "gế");
    }

    #[test]
    fn test_contextual_sentence_checking() {
        let engine = VietCheckEngine::new(Some("new".to_string()));

        // Exact user example: "ngoái ra, em kiểm tra" -> "ngoài ra"
        let issues1 = engine.check_text_native("ngoái ra, em kiểm tra", &CheckOptions::default());
        assert_eq!(issues1.len(), 1, "{:?}", issues1);
        assert_eq!(issues1[0].kind, "context");
        assert_eq!(issues1[0].word, "ngoái ra");
        assert_eq!(issues1[0].suggestions[0], "ngoài ra");

        // Capitalized start + multiple contextual issues in one sentence
        let issues2 = engine.check_text_native(
            "Ngoái ra, em kiểm trà hệ thóng và sử lý lỗi, vô hình chung đã chuẩn đoán sai.",
            &CheckOptions::default(),
        );
        let pairs: Vec<(&str, &str)> = issues2
            .iter()
            .map(|i| (i.word.as_str(), i.suggestions[0].as_str()))
            .collect();
        assert!(pairs.contains(&("Ngoái ra", "Ngoài ra")), "{:?}", pairs);
        assert!(pairs.contains(&("kiểm trà", "kiểm tra")), "{:?}", pairs);
        assert!(pairs.contains(&("hệ thóng", "hệ thống")), "{:?}", pairs);
        assert!(pairs.contains(&("sử lý", "xử lý")), "{:?}", pairs);
        assert!(pairs.contains(&("vô hình chung", "vô hình trung")), "{:?}", pairs);
        assert!(pairs.contains(&("chuẩn đoán", "chẩn đoán")), "{:?}", pairs);
    }

    #[test]
    fn test_duplicate_function_word_and_clause_boundary() {
        let engine = VietCheckEngine::new(Some("new".to_string()));

        let dup = engine.check_text_native("Tôi và và bạn cùng kiểm tra.", &CheckOptions::default());
        assert_eq!(dup.len(), 1, "{:?}", dup);
        assert_eq!(dup[0].word, "và và");
        assert_eq!(dup[0].suggestions[0], "và");

        // Punctuation separates clauses -> "ngoái, ra" should NOT be merged as a phrase
        let separated = engine.check_text_native("Em quay ngoái, ra cửa xem.", &CheckOptions::default());
        assert!(separated.is_empty(), "Expected no issues across comma, got: {:?}", separated);
    }

    #[test]
    fn test_fuzzy_collocation_missing_char() {
        let engine = VietCheckEngine::new(Some("new".to_string()));

        // User's exact example: "trong quá trìn" -> "quá trình"
        let issues = engine.check_text_native("trong quá trìn làm việc", &CheckOptions::default());
        assert_eq!(issues.len(), 1, "{:?}", issues);
        assert_eq!(issues[0].kind, "context");
        assert_eq!(issues[0].word, "quá trìn");
        assert_eq!(issues[0].suggestions[0], "quá trình");

        // Symmetric fuzzy match: "trìn bày" -> "trình bày", "chương trìn" -> "chương trình"
        let issues2 = engine.check_text_native(
            "Em trìn bày lại chương trìn này.",
            &CheckOptions::default(),
        );
        let pairs: Vec<(&str, &str)> = issues2
            .iter()
            .map(|i| (i.word.as_str(), i.suggestions[0].as_str()))
            .collect();
        assert!(pairs.contains(&("trìn bày", "trình bày")), "{:?}", pairs);
        assert!(pairs.contains(&("chương trìn", "chương trình")), "{:?}", pairs);

        // No false positives on valid "quá ..." phrases
        let valid = engine.check_text_native(
            "Quá trình này có quá nhiều việc và quá trời lỗi trong quá khứ.",
            &CheckOptions::default(),
        );
        assert!(valid.is_empty(), "Expected no issues, got: {:?}", valid);
    }

    #[test]
    fn test_dos_limits_bounded() {
        let engine = VietCheckEngine::new(Some("new".to_string()));
        let huge = "gế ".repeat(10_000);
        let issues = engine.check_text_native(&huge, &CheckOptions::default());
        assert_eq!(issues.len(), MAX_ISSUES);
    }
}
