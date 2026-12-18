use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tone {
    Ngang = 0, // no tone
    Huyen = 1, // `
    Sac = 2,   // '
    Hoi = 3,   // ?
    Nga = 4,   // ~
    Nang = 5,  // .
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToneStyle {
    /// Kiểu mới (hoà, khoẻ, thuý — dấu đặt ở nguyên âm thứ 2)
    New,
    /// Kiểu cũ (hòa, khỏe, thúy — dấu đặt ở nguyên âm thứ 1)
    Old,
}

impl ToneStyle {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "old" => ToneStyle::Old,
            _ => ToneStyle::New,
        }
    }
}

/// Base vowels (12 Vietnamese vowels, lowercase, without tone)
const VOWEL_TABLE: [(char, [char; 6]); 12] = [
    ('a', ['a', 'à', 'á', 'ả', 'ã', 'ạ']),
    ('ă', ['ă', 'ằ', 'ắ', 'ẳ', 'ẵ', 'ặ']),
    ('â', ['â', 'ầ', 'ấ', 'ẩ', 'ẫ', 'ậ']),
    ('e', ['e', 'è', 'é', 'ẻ', 'ẽ', 'ẹ']),
    ('ê', ['ê', 'ề', 'ế', 'ể', 'ễ', 'ệ']),
    ('i', ['i', 'ì', 'í', 'ỉ', 'ĩ', 'ị']),
    ('o', ['o', 'ò', 'ó', 'ỏ', 'õ', 'ọ']),
    ('ô', ['ô', 'ồ', 'ố', 'ổ', 'ỗ', 'ộ']),
    ('ơ', ['ơ', 'ờ', 'ớ', 'ở', 'ỡ', 'ợ']),
    ('u', ['u', 'ù', 'ú', 'ủ', 'ũ', 'ụ']),
    ('ư', ['ư', 'ừ', 'ứ', 'ử', 'ữ', 'ự']),
    ('y', ['y', 'ỳ', 'ý', 'ỷ', 'ỹ', 'ỵ']),
];

pub fn normalize_nfc(s: &str) -> String {
    s.nfc().collect()
}

pub fn strip_tone(c: char) -> Option<(char, Tone)> {
    let lower = c.to_lowercase().next()?;
    for (base, forms) in VOWEL_TABLE.iter() {
        for (idx, &form) in forms.iter().enumerate() {
            if form == lower {
                let tone = match idx {
                    0 => Tone::Ngang,
                    1 => Tone::Huyen,
                    2 => Tone::Sac,
                    3 => Tone::Hoi,
                    4 => Tone::Nga,
                    5 => Tone::Nang,
                    _ => Tone::Ngang,
                };
                return Some((*base, tone));
            }
        }
    }
    None
}

pub fn apply_tone(base_vowel: char, tone: Tone) -> char {
    for (base, forms) in VOWEL_TABLE.iter() {
        if *base == base_vowel {
            return forms[tone as usize];
        }
    }
    base_vowel
}

pub fn is_vowel(c: char) -> bool {
    strip_tone(c).is_some()
}

pub fn is_vietnamese_letter(c: char) -> bool {
    if c.is_ascii_alphabetic() {
        return true;
    }
    let lower = c.to_lowercase().next().unwrap_or(c);
    lower == 'đ' || is_vowel(lower)
}

pub fn has_diacritic_mark(base_vowel: char) -> bool {
    matches!(base_vowel, 'ă' | 'â' | 'ê' | 'ô' | 'ơ' | 'ư')
}

pub fn base_ascii_char(c: char) -> char {
    let lower = c.to_lowercase().next().unwrap_or(c);
    if lower == 'đ' {
        return 'd';
    }
    if let Some((base, _)) = strip_tone(lower) {
        return match base {
            'a' | 'ă' | 'â' => 'a',
            'e' | 'ê' => 'e',
            'i' => 'i',
            'o' | 'ô' | 'ơ' => 'o',
            'u' | 'ư' => 'u',
            'y' => 'y',
            _ => lower,
        };
    }
    lower
}

/// Apply casing of `template` to `word`.
pub fn match_casing(template: &str, word: &str) -> String {
    let chars: Vec<char> = template.chars().collect();
    if chars.is_empty() {
        return word.to_string();
    }
    let all_upper = chars.iter().all(|c| !c.is_alphabetic() || c.is_uppercase());
    if all_upper && chars.len() > 1 {
        return word.to_uppercase();
    }
    if chars[0].is_uppercase() {
        let mut out = String::new();
        let mut wchars = word.chars();
        if let Some(first) = wchars.next() {
            for uc in first.to_uppercase() {
                out.push(uc);
            }
        }
        out.extend(wchars);
        return out;
    }
    word.to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyllableCheck {
    Valid,
    ConsonantRule {
        corrected: String,
        message: String,
    },
    WrongTonePosition {
        corrected: String,
        message: String,
    },
    InvalidStopTone {
        suggestions: Vec<String>,
        message: String,
    },
    InvalidStructure,
}

/// All valid Vietnamese rimes (vần, without tone).
pub const VALID_RIMES: &[&str] = &[
    // Open syllables (no coda)
    "a", "e", "ê", "i", "o", "ô", "ơ", "u", "ư", "y",
    // Diphthongs & triphthongs (no coda)
    "ai", "ao", "au", "ay", "âu", "ây",
    "eo", "êu",
    "ia", "iêu", "iu",
    "oa", "oai", "oao", "oay", "oe", "oeo", "oi", "ôi", "ơi",
    "ua", "uây", "uê", "ui", "uôi", "uơ", "uy", "uya", "uyu",
    "ưa", "ưi", "ươi", "ươu", "ưu",
    "ya", "yêu",
    // -c coda
    "ac", "ăc", "âc", "ec", "iêc", "oac", "oăc", "oc", "ôc", "uc", "uôc", "ưc", "ươc", "yêc",
    // -ch coda
    "ach", "êch", "ich", "oach", "uêch", "uych",
    // -m coda
    "am", "ăm", "âm", "em", "êm", "iêm", "im", "oam", "oăm", "om", "ôm", "ơm", "um", "uôm", "ưm", "ươm", "yêm",
    // -n coda
    "an", "ăn", "ân", "en", "ên", "iên", "in", "oan", "oăn", "on", "ôn", "ơn", "uân", "uên", "un", "uôn", "uyên", "ưn", "ươn", "yên",
    // -ng coda
    "ang", "ăng", "âng", "eng", "êng", "iêng", "oang", "oăng", "ong", "ông", "uâng", "ung", "uông", "ưng", "ương", "yêng",
    // -nh coda
    "anh", "ênh", "inh", "oanh", "uênh", "uynh",
    // -p coda
    "ap", "ăp", "âp", "ep", "êp", "iêp", "ip", "oap", "op", "ôp", "ơp", "uâp", "up", "uyp", "ươp", "yêp",
    // -t coda
    "at", "ăt", "ât", "et", "êt", "iêt", "it", "oat", "oăt", "ot", "ôt", "ơt", "uât", "uêt", "ut", "uôt", "uyt", "uyêt", "ưt", "ươt", "yêt",
];

pub const VALID_ONSETS: &[&str] = &[
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];

pub const VALID_CODAS: &[&str] = &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];

pub fn is_valid_rime(rime: &str) -> bool {
    VALID_RIMES.contains(&rime)
}

pub fn is_stop_coda(coda: &str) -> bool {
    matches!(coda, "p" | "t" | "c" | "ch")
}

/// Compute the canonical vowel index (within `vowels`) where the tone mark should be placed.
pub fn canonical_tone_index(
    onset: &str,
    vowels: &[char],
    coda: &str,
    style: ToneStyle,
) -> usize {
    let n = vowels.len();
    if n <= 1 {
        return 0;
    }

    // Special: ươ -> tone always goes on ơ
    for i in 0..n - 1 {
        if vowels[i] == 'ư' && vowels[i + 1] == 'ơ' {
            return i + 1;
        }
    }

    // If there is a unique vowel with a diacritic (ă, â, ê, ô, ơ, ư), tone goes on it
    let marked: Vec<usize> = vowels
        .iter()
        .enumerate()
        .filter(|(_, &v)| has_diacritic_mark(v))
        .map(|(i, _)| i)
        .collect();
    if marked.len() == 1 {
        return marked[0];
    }

    // Triphthong (3 vowels): tone goes on the middle vowel
    if n == 3 {
        return 1;
    }

    // Diphthong (2 vowels) without unique diacritic
    if !coda.is_empty() {
        // Has coda -> tone on second vowel (toán, hoàng, tuần, khuyến...)
        return 1;
    }

    // No coda, 2 vowels:
    let pair = (vowels[0], vowels[1]);
    match pair {
        ('o', 'a') | ('o', 'e') | ('u', 'y') => {
            // Note: for onset "qu", 'u' is already consumed into onset "qu", so "quý" has n=1.
            // Here we handle hòa/hoà, khỏe/khoẻ, thúy/thuý, hủy/huỷ.
            let _ = onset;
            match style {
                ToneStyle::New => 1,
                ToneStyle::Old => 0,
            }
        }
        // Special case: "uơ" (huơ, thuở) -> ơ already caught by `marked`, but fallback:
        ('u', 'ơ') => 1,
        // All other open diphthongs (ai, ao, au, ay, eo, ia, iu, oi, ua, ui, ưa, ưu, ya...): first vowel
        _ => 0,
    }
}

/// Reconstruct a syllable with tone placed at the canonical position.
pub fn build_syllable(
    onset: &str,
    vowels: &[char],
    coda: &str,
    tone: Tone,
    style: ToneStyle,
) -> String {
    let tone_idx = canonical_tone_index(onset, vowels, coda, style);
    let mut out = String::from(onset);
    for (i, &v) in vowels.iter().enumerate() {
        if i == tone_idx {
            out.push(apply_tone(v, tone));
        } else {
            out.push(v);
        }
    }
    out.push_str(coda);
    out
}

/// Analyze a single lowercase NFC Vietnamese word.
pub fn check_syllable(word_lower: &str, style: ToneStyle) -> SyllableCheck {
    let chars: Vec<char> = word_lower.chars().collect();
    if chars.is_empty() {
        return SyllableCheck::InvalidStructure;
    }

    // Every character must be a Vietnamese letter
    if !chars.iter().all(|&c| is_vietnamese_letter(c)) {
        return SyllableCheck::InvalidStructure;
    }

    // 1. Extract onset, handling special cases `gi` and `qu` (including misplaced tone on i/u)
    let mut onset = String::new();
    let mut idx = 0;
    let mut misplaced_onset_tone: Option<Tone> = None;

    if chars.len() >= 2 && chars[0] == 'q' {
        if let Some((base_u, t)) = strip_tone(chars[1]) {
            if base_u == 'u' {
                onset.push_str("qu");
                idx = 2;
                if t != Tone::Ngang {
                    misplaced_onset_tone = Some(t);
                }
            } else {
                return SyllableCheck::InvalidStructure;
            }
        } else {
            return SyllableCheck::InvalidStructure;
        }
    } else if chars.len() >= 2 && chars[0] == 'g' {
        if let Some((base_i, t)) = strip_tone(chars[1]) {
            if base_i == 'i' {
                // Check if there's another vowel after `gi`
                let has_following_vowel = chars.len() > 2 && is_vowel(chars[2]);
                if has_following_vowel {
                    onset.push_str("gi");
                    idx = 2;
                    if t != Tone::Ngang {
                        misplaced_onset_tone = Some(t);
                    }
                } else {
                    // Words like "gì", "gìn", "gỉ", "gi" -> onset is "gi", vowel is "i"
                    onset.push('g');
                    idx = 1;
                }
            } else {
                onset.push('g');
                idx = 1;
            }
        } else {
            // gh...
            while idx < chars.len() && !is_vowel(chars[idx]) {
                onset.push(chars[idx]);
                idx += 1;
            }
        }
    } else {
        while idx < chars.len() && !is_vowel(chars[idx]) {
            onset.push(chars[idx]);
            idx += 1;
        }
    }

    if !VALID_ONSETS.contains(&onset.as_str()) {
        return SyllableCheck::InvalidStructure;
    }

    // 2. Extract vowel cluster
    let mut vowels_base: Vec<char> = Vec::new();
    let mut tone = Tone::Ngang;
    let mut actual_tone_idx: Option<usize> = None;
    let mut tone_count = 0usize;

    if let Some(t) = misplaced_onset_tone {
        tone = t;
        tone_count += 1;
    }

    while idx < chars.len() {
        if let Some((base, t)) = strip_tone(chars[idx]) {
            if t != Tone::Ngang {
                tone = t;
                actual_tone_idx = Some(vowels_base.len());
                tone_count += 1;
            }
            vowels_base.push(base);
            idx += 1;
        } else {
            break;
        }
    }

    if vowels_base.is_empty() || tone_count > 1 {
        return SyllableCheck::InvalidStructure;
    }

    // 3. Extract coda
    let coda: String = chars[idx..].iter().collect();
    if !VALID_CODAS.contains(&coda.as_str()) {
        return SyllableCheck::InvalidStructure;
    }

    // Check rime validity
    let mut rime: String = vowels_base.iter().collect();
    rime.push_str(&coda);

    // Special case: onset "gi" followed by rime starting with "ê" (e.g., giết, giếng, giễu, giêng)
    // is valid because the "i" of "gi" merges with "iê".
    let rime_valid = if onset == "gi" && matches!(rime.as_str(), "êt" | "êng" | "êu" | "êm" | "ên" | "êp" | "êc") {
        true
    } else {
        is_valid_rime(&rime)
    };

    if !rime_valid {
        return SyllableCheck::InvalidStructure;
    }

    // 4. Check onset + vowel orthographic rules (c/k, g/gh, ng/ngh)
    let first_v = vowels_base[0];
    let is_front_vowel_e_i = matches!(first_v, 'e' | 'ê' | 'i');
    let is_front_vowel_e_i_y = matches!(first_v, 'e' | 'ê' | 'i' | 'y');

    match onset.as_str() {
        "c" if is_front_vowel_e_i_y => {
            let corrected = build_syllable("k", &vowels_base, &coda, tone, style);
            return SyllableCheck::ConsonantRule {
                corrected,
                message: "Luật chính tả: trước e, ê, i, y phải viết 'k' thay vì 'c'.".to_string(),
            };
        }
        "k" if !is_front_vowel_e_i_y => {
            let corrected = build_syllable("c", &vowels_base, &coda, tone, style);
            return SyllableCheck::ConsonantRule {
                corrected,
                message: "Luật chính tả: 'k' chỉ đứng trước e, ê, i, y; trường hợp này dùng 'c'.".to_string(),
            };
        }
        "g" if matches!(first_v, 'e' | 'ê') => {
            let corrected = build_syllable("gh", &vowels_base, &coda, tone, style);
            return SyllableCheck::ConsonantRule {
                corrected,
                message: "Luật chính tả: trước e, ê phải viết 'gh' thay vì 'g'.".to_string(),
            };
        }
        "gh" if !is_front_vowel_e_i => {
            let corrected = build_syllable("g", &vowels_base, &coda, tone, style);
            return SyllableCheck::ConsonantRule {
                corrected,
                message: "Luật chính tả: 'gh' chỉ đứng trước e, ê, i; trường hợp này dùng 'g'.".to_string(),
            };
        }
        "ng" if is_front_vowel_e_i => {
            let corrected = build_syllable("ngh", &vowels_base, &coda, tone, style);
            return SyllableCheck::ConsonantRule {
                corrected,
                message: "Luật chính tả: trước e, ê, i phải viết 'ngh' thay vì 'ng'.".to_string(),
            };
        }
        "ngh" if !is_front_vowel_e_i => {
            let corrected = build_syllable("ng", &vowels_base, &coda, tone, style);
            return SyllableCheck::ConsonantRule {
                corrected,
                message: "Luật chính tả: 'ngh' chỉ đứng trước e, ê, i; trường hợp này dùng 'ng'.".to_string(),
            };
        }
        _ => {}
    }

    // 5. Check stop coda tone rule (p, t, c, ch ONLY allow Sac or Nang)
    if is_stop_coda(&coda) && !matches!(tone, Tone::Sac | Tone::Nang) {
        let s_sac = build_syllable(&onset, &vowels_base, &coda, Tone::Sac, style);
        let s_nang = build_syllable(&onset, &vowels_base, &coda, Tone::Nang, style);
        return SyllableCheck::InvalidStopTone {
            suggestions: vec![s_nang, s_sac],
            message: format!(
                "Âm tiết kết thúc bằng '{}' chỉ có thể mang thanh sắc hoặc thanh nặng.",
                coda
            ),
        };
    }

    // 6. Check tone placement
    if tone != Tone::Ngang {
        let expected_idx = canonical_tone_index(&onset, &vowels_base, &coda, style);
        if misplaced_onset_tone.is_some() || actual_tone_idx != Some(expected_idx) {
            let corrected = build_syllable(&onset, &vowels_base, &coda, tone, style);
            if corrected != word_lower {
                let style_label = match style {
                    ToneStyle::New => "kiểu mới",
                    ToneStyle::Old => "kiểu cũ",
                };
                return SyllableCheck::WrongTonePosition {
                    corrected,
                    message: format!("Đặt sai vị trí dấu thanh (theo quy tắc {}).", style_label),
                };
            }
        }
    }

    SyllableCheck::Valid
}
