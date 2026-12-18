use crate::dictionary::Dictionary;
use crate::vietnamese::{base_ascii_char, strip_tone};

/// Return top `limit` closest Vietnamese syllable suggestions for `word_lower`.
pub fn suggest(word_lower: &str, dict: &Dictionary, limit: usize) -> Vec<String> {
    let target_chars: Vec<char> = word_lower.chars().collect();
    let target_len = target_chars.len();
    if target_len == 0 {
        return Vec::new();
    }

    let target_ascii: Vec<char> = target_chars.iter().map(|&c| base_ascii_char(c)).collect();
    let max_cost = if target_len <= 2 { 1.6 } else { 2.3 };

    let mut scored: Vec<(f32, &str)> = Vec::new();

    for cand in &dict.candidates {
        let cand_len = cand.chars().count();
        if cand_len.abs_diff(target_len) > 2 {
            continue;
        }

        let cand_chars: Vec<char> = cand.chars().collect();
        // Fast lower-bound check on ASCII skeleton first character or length
        let cand_ascii: Vec<char> = cand_chars.iter().map(|&c| base_ascii_char(c)).collect();

        // Quick heuristic filter: if neither first nor last ASCII char matches and word is >= 4 chars,
        // still allow if they share at least 2 ASCII chars.
        if target_len >= 4
            && target_ascii[0] != cand_ascii[0]
            && target_ascii[target_len - 1] != cand_ascii[cand_len - 1]
        {
            let shared = target_ascii
                .iter()
                .filter(|c| cand_ascii.contains(c))
                .count();
            if shared + 2 < target_len {
                continue;
            }
        }

        let mut dist = weighted_damerau_levenshtein(&target_chars, &cand_chars);
        if dist <= max_cost {
            if dict.is_common(cand) {
                dist -= 0.35;
            }
            scored.push((dist, cand.as_str()));
        }
    }

    scored.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut results = Vec::with_capacity(limit);
    for (_, cand) in scored.into_iter() {
        if cand != word_lower && !results.iter().any(|r| r == cand) {
            results.push(cand.to_string());
            if results.len() >= limit {
                break;
            }
        }
    }
    results
}

fn substitution_cost(a: char, b: char) -> f32 {
    if a == b {
        return 0.0;
    }

    // Same base vowel with different tone (e.g., á vs à)
    if let (Some((ba, _)), Some((bb, _))) = (strip_tone(a), strip_tone(b)) {
        if ba == bb {
            return 0.3;
        }
        // Same ASCII vowel with different diacritic (e.g., a vs ă vs â, o vs ô vs ơ)
        if base_ascii_char(a) == base_ascii_char(b) {
            return 0.45;
        }
    }

    // d <-> đ
    if (a == 'd' && b == 'đ') || (a == 'đ' && b == 'd') {
        return 0.35;
    }

    // Common Vietnamese confusion pairs (s/x, l/n, r/d, c/k)
    let pair = if a < b { (a, b) } else { (b, a) };
    if matches!(
        pair,
        ('s', 'x') | ('l', 'n') | ('d', 'r') | ('c', 'k') | ('i', 'y')
    ) {
        return 0.55;
    }

    // Adjacent QWERTY keys
    if is_qwerty_adjacent(base_ascii_char(a), base_ascii_char(b)) {
        return 0.7;
    }

    1.0
}

fn is_qwerty_adjacent(a: char, b: char) -> bool {
    const ROWS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
    let pos = |ch: char| -> Option<(isize, isize)> {
        for (r, row) in ROWS.iter().enumerate() {
            if let Some(c) = row.find(ch) {
                return Some((r as isize, c as isize));
            }
        }
        None
    };
    if let (Some((r1, c1)), Some((r2, c2))) = (pos(a), pos(b)) {
        return (r1 - r2).abs() <= 1 && (c1 - c2).abs() <= 1;
    }
    false
}

fn weighted_damerau_levenshtein(a: &[char], b: &[char]) -> f32 {
    let m = a.len();
    let n = b.len();
    let mut dp = vec![vec![0.0_f32; n + 1]; m + 1];

    for i in 0..=m {
        dp[i][0] = i as f32;
    }
    for j in 0..=n {
        dp[0][j] = j as f32;
    }

    for i in 1..=m {
        for j in 1..=n {
            let sub = dp[i - 1][j - 1] + substitution_cost(a[i - 1], b[j - 1]);
            let del = dp[i - 1][j] + 1.0;
            let ins = dp[i][j - 1] + 1.0;
            let mut best = sub.min(del).min(ins);

            // Adjacent transposition
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(dp[i - 2][j - 2] + 0.65);
            }

            dp[i][j] = best;
        }
    }

    dp[m][n]
}
