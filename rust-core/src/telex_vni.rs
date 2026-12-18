use crate::vietnamese::{
    build_syllable, check_syllable, is_vowel, strip_tone, SyllableCheck, Tone, ToneStyle,
};

/// Try to decode a mistyped Telex or VNI word into a valid Vietnamese syllable.
/// Returns `Some((decoded_word, method_name))` if decoding yields a valid Vietnamese syllable.
pub fn try_decode_telex_vni(word_lower: &str, style: ToneStyle) -> Option<(String, &'static str)> {
    // Try VNI first if it contains digits 1..=9 and at least one letter
    if word_lower.chars().any(|c| matches!(c, '1'..='9'))
        && word_lower.chars().any(|c| c.is_alphabetic())
    {
        if let Some(decoded) = decode_vni(word_lower, style) {
            if decoded != word_lower && check_syllable(&decoded, style) == SyllableCheck::Valid {
                return Some((decoded, "VNI"));
            }
        }
    }

    // Try Telex if it contains only alphabetic chars
    if word_lower.chars().all(|c| c.is_alphabetic()) {
        if let Some(decoded) = decode_telex(word_lower, style) {
            if decoded != word_lower && check_syllable(&decoded, style) == SyllableCheck::Valid {
                return Some((decoded, "Telex"));
            }
        }
    }

    None
}

fn decode_vni(word: &str, style: ToneStyle) -> Option<String> {
    let mut letters: Vec<char> = Vec::new();
    let mut tone = Tone::Ngang;
    let mut modified = false;

    for c in word.chars() {
        match c {
            '1' => {
                tone = Tone::Sac;
                modified = true;
            }
            '2' => {
                tone = Tone::Huyen;
                modified = true;
            }
            '3' => {
                tone = Tone::Hoi;
                modified = true;
            }
            '4' => {
                tone = Tone::Nga;
                modified = true;
            }
            '5' => {
                tone = Tone::Nang;
                modified = true;
            }
            '6' => {
                // Circumflex: a->â, e->ê, o->ô
                if apply_circumflex(&mut letters) {
                    modified = true;
                } else {
                    return None;
                }
            }
            '7' => {
                // Horn: uo->ươ, o->ơ, u->ư
                if apply_horn(&mut letters) {
                    modified = true;
                } else {
                    return None;
                }
            }
            '8' => {
                // Breve: a->ă
                if apply_breve(&mut letters) {
                    modified = true;
                } else {
                    return None;
                }
            }
            '9' => {
                // d->đ
                if let Some(pos) = letters.iter().position(|&ch| ch == 'd') {
                    letters[pos] = 'đ';
                    modified = true;
                } else {
                    return None;
                }
            }
            '0' => return None,
            _ => {
                if let Some((base, t)) = strip_tone(c) {
                    if t != Tone::Ngang && tone == Tone::Ngang {
                        tone = t;
                    }
                    letters.push(base);
                } else {
                    letters.push(c);
                }
            }
        }
    }

    if !modified {
        return None;
    }

    reconstruct_from_letters(&letters, tone, style)
}

fn decode_telex(word: &str, style: ToneStyle) -> Option<String> {
    let chars: Vec<char> = word.chars().collect();
    if chars.len() < 2 {
        return None;
    }

    let mut letters: Vec<char> = Vec::new();
    let mut tone = Tone::Ngang;
    let mut modified = false;
    let mut i = 0;

    // Handle leading `dd` -> `đ`
    if chars.len() >= 2 && chars[0] == 'd' && chars[1] == 'd' {
        letters.push('đ');
        i = 2;
        modified = true;
    }

    while i < chars.len() {
        let c = chars[i];
        let is_last = i + 1 == chars.len();
        let has_vowel_already = letters.iter().any(|&ch| is_vowel(ch));

        // Tone key at the end (or right before another modifier at the end)
        if has_vowel_already && is_last {
            if let Some(t) = telex_tone(c) {
                tone = t;
                modified = true;
                i += 1;
                continue;
            }
        }

        // Tone key second-to-last followed by modifier (e.g. "nguoiwf" has w then f, "nguoifw" has f then w)
        if has_vowel_already && i + 2 == chars.len() && telex_tone(c).is_some() && chars[i + 1] == 'w' {
            tone = telex_tone(c).unwrap();
            modified = true;
            i += 1;
            continue;
        }

        // `w` -> horn/breve
        if c == 'w' && has_vowel_already {
            if apply_horn(&mut letters) || apply_breve(&mut letters) {
                modified = true;
                i += 1;
                continue;
            }
        }

        // Doubled vowels: aa -> â, ee -> ê, oo -> ô (adjacent or separated by consonant like "dduocj" / "tooi" / "tiengs")
        if matches!(c, 'a' | 'e' | 'o') && has_vowel_already {
            // Adjacent double vowel
            if letters.last() == Some(&c) {
                if let Some(last) = letters.last_mut() {
                    *last = match c {
                        'a' => 'â',
                        'e' => 'ê',
                        'o' => 'ô',
                        _ => *last,
                    };
                    modified = true;
                    i += 1;
                    continue;
                }
            }
            // Non-adjacent trailing vowel key (e.g. "tienge" -> "tiêng", "toio" -> "tôi")
            if is_last || (i + 2 == chars.len() && telex_tone(chars[i + 1]).is_some()) {
                if let Some(pos) = letters.iter().rposition(|&ch| ch == c) {
                    letters[pos] = match c {
                        'a' => 'â',
                        'e' => 'ê',
                        'o' => 'ô',
                        _ => letters[pos],
                    };
                    modified = true;
                    i += 1;
                    continue;
                }
            }
        }

        // Trailing `d` when word starts with `d` (e.g. "duocjd" or "dand" -> "đan")
        if c == 'd' && !letters.is_empty() && letters[0] == 'd' && has_vowel_already {
            letters[0] = 'đ';
            modified = true;
            i += 1;
            continue;
        }

        if let Some((base, t)) = strip_tone(c) {
            if t != Tone::Ngang && tone == Tone::Ngang {
                tone = t;
            }
            letters.push(base);
        } else {
            letters.push(c);
        }
        i += 1;
    }

    if !modified {
        return None;
    }

    reconstruct_from_letters(&letters, tone, style)
}

fn telex_tone(c: char) -> Option<Tone> {
    match c {
        's' => Some(Tone::Sac),
        'f' => Some(Tone::Huyen),
        'r' => Some(Tone::Hoi),
        'x' => Some(Tone::Nga),
        'j' => Some(Tone::Nang),
        _ => None,
    }
}

fn apply_circumflex(letters: &mut [char]) -> bool {
    for ch in letters.iter_mut().rev() {
        match *ch {
            'a' => {
                *ch = 'â';
                return true;
            }
            'e' => {
                *ch = 'ê';
                return true;
            }
            'o' => {
                *ch = 'ô';
                return true;
            }
            _ => {}
        }
    }
    false
}

fn apply_horn(letters: &mut [char]) -> bool {
    // Check for `uo` or `ưo` -> `ươ`
    if letters.len() >= 2 {
        for i in 0..letters.len() - 1 {
            if (letters[i] == 'u' || letters[i] == 'ư') && letters[i + 1] == 'o' {
                // Only convert `u` to `ư` if it's not part of `qu`
                if i > 0 && letters[i - 1] == 'q' {
                    letters[i + 1] = 'ơ';
                    return true;
                }
                letters[i] = 'ư';
                letters[i + 1] = 'ơ';
                return true;
            }
        }
    }
    for ch in letters.iter_mut().rev() {
        match *ch {
            'o' => {
                *ch = 'ơ';
                return true;
            }
            'u' => {
                *ch = 'ư';
                return true;
            }
            _ => {}
        }
    }
    false
}

fn apply_breve(letters: &mut [char]) -> bool {
    for ch in letters.iter_mut().rev() {
        if *ch == 'a' {
            *ch = 'ă';
            return true;
        }
    }
    false
}

fn reconstruct_from_letters(letters: &[char], tone: Tone, style: ToneStyle) -> Option<String> {
    if letters.is_empty() {
        return None;
    }

    // Split into onset, vowels, coda
    let mut idx = 0;
    let mut onset = String::new();

    if letters.len() >= 2 && letters[0] == 'q' && letters[1] == 'u' {
        onset.push_str("qu");
        idx = 2;
    } else if letters.len() >= 3 && letters[0] == 'g' && letters[1] == 'i' && is_vowel(letters[2]) {
        onset.push_str("gi");
        idx = 2;
    } else {
        while idx < letters.len() && !is_vowel(letters[idx]) {
            onset.push(letters[idx]);
            idx += 1;
        }
    }

    let mut vowels = Vec::new();
    while idx < letters.len() && is_vowel(letters[idx]) {
        vowels.push(letters[idx]);
        idx += 1;
    }

    if vowels.is_empty() {
        return None;
    }

    let coda: String = letters[idx..].iter().collect();
    Some(build_syllable(&onset, &vowels, &coda, tone, style))
}
