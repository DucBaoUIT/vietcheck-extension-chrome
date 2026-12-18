use std::collections::HashSet;

use crate::vietnamese::{
    build_syllable, check_syllable, is_stop_coda, is_vowel, SyllableCheck, Tone, ToneStyle,
    VALID_ONSETS, VALID_RIMES,
};

/// Common loanwords, abbreviations, and tech/office words frequently mixed into Vietnamese text.
const COMMON_LOANWORDS: &[&str] = &[
    "ok", "wifi", "email", "internet", "website", "web", "app", "api", "url", "link",
    "file", "folder", "pdf", "doc", "docx", "excel", "word", "chrome", "google", "facebook",
    "zalo", "youtube", "gmail", "iphone", "android", "windows", "macos", "linux", "rust",
    "karaoke", "cafe", "coffee", "video", "audio", "photo", "camera", "laptop", "phone",
    "online", "offline", "login", "logout", "admin", "user", "test", "bug", "code", "dev",
    "server", "client", "cloud", "data", "chat", "inbox", "comment", "like", "share", "post",
    "km", "cm", "mm", "kg", "mg", "ml", "vnd", "vnđ", "usd", "tp", "hcm", "hn", "vn",
    "marketing", "sale", "sales", "team", "project", "meeting", "deadline", "report",
    "review", "feedback", "update", "download", "upload", "backup", "check", "extension",
    "grammarly", "vietcheck", "telex", "vni", "unicode", "utf", "wasm", "html", "css", "js",
    "ts", "json", "http", "https", "id", "ip", "ai", "ml", "it", "hr", "pr", "ceo", "cto",
    "kpi", "okr", "cv", "jd", "faq", "vip", "pro", "max", "mini", "plus", "ultra",
];

/// High-frequency Vietnamese syllables to boost suggestion ranking.
const COMMON_SYLLABLES: &[&str] = &[
    "là", "của", "và", "có", "trong", "không", "được", "người", "với", "cho", "một", "các",
    "những", "đã", "này", "để", "khi", "về", "như", "từ", "đến", "cũng", "nhiều", "rất",
    "tôi", "bạn", "chúng", "ta", "họ", "anh", "chị", "em", "ông", "bà", "mình", "ai", "gì",
    "sẽ", "đang", "bị", "do", "vì", "nên", "nhưng", "mà", "hay", "hoặc", "nếu", "thì",
    "làm", "đi", "nói", "biết", "thấy", "muốn", "cần", "phải", "nên", "có", "thể", "đây",
    "đó", "kia", "nào", "sao", "thế", "vậy", "rồi", "lại", "còn", "hơn", "nhất", "rất",
    "quá", "lắm", "chỉ", "mới", "vẫn", "đều", "cùng", "theo", "trên", "dưới", "sau", "trước",
    "giữa", "ngoài", "bên", "qua", "ra", "vào", "lên", "xuống", "lại", "tiếng", "việt",
    "nam", "nhà", "nước", "việc", "ngày", "năm", "tháng", "giờ", "phút", "giây", "hôm",
    "nay", "mai", "qua", "tối", "sáng", "trưa", "chiều", "đêm", "thời", "gian", "cuộc",
    "sống", "công", "học", "sinh", "viên", "trường", "lớp", "thầy", "cô", "sách", "bài",
    "viết", "đọc", "nghe", "hiểu", "nghĩ", "tưởng", "chính", "tả", "lỗi", "sửa", "đúng",
    "sai", "tốt", "xấu", "đẹp", "lớn", "nhỏ", "cao", "thấp", "nhanh", "chậm", "dễ", "khó",
    "mới", "cũ", "nhiều", "ít", "đủ", "thiếu", "hết", "xong", "bắt", "đầu", "kết", "thúc",
    "giúp", "hỗ", "trợ", "dùng", "sử", "dụng", "chạy", "tạo", "mở", "đóng", "lưu", "xóa",
    "thêm", "bớt", "đổi", "chọn", "tìm", "kiếm", "xem", "gửi", "nhận", "trả", "lời", "hỏi",
    "cảm", "ơn", "xin", "chào", "tạm", "biệt", "chúc", "mừng", "vui", "buồn", "khỏe", "mạnh",
    "hòa", "bình", "hạnh", "phúc", "thành", "yêu", "thương", "quý", "trọng", "kính", "tin",
    "hệ", "thống", "trình", "duyệt", "máy", "tính", "điện", "thoại", "mạng", "ứng", "phần",
    "mềm", "ngôn", "ngữ", "văn", "bản", "câu", "chữ", "từ", "dấu", "thanh", "âm", "tiết",
];

pub struct Dictionary {
    /// All generated valid syllables for suggestion candidate search (indexed by base length)
    pub candidates: Vec<String>,
    pub common_set: HashSet<String>,
    pub loanwords: HashSet<String>,
    pub custom_words: HashSet<String>,
}

impl Dictionary {
    pub fn new(style: ToneStyle) -> Self {
        let common_set: HashSet<String> = COMMON_SYLLABLES.iter().map(|s| s.to_string()).collect();
        let loanwords: HashSet<String> = COMMON_LOANWORDS.iter().map(|s| s.to_string()).collect();
        let candidates = generate_candidate_syllables(style);
        Self {
            candidates,
            common_set,
            loanwords,
            custom_words: HashSet::new(),
        }
    }

    pub fn rebuild_candidates(&mut self, style: ToneStyle) {
        self.candidates = generate_candidate_syllables(style);
    }

    pub fn is_ignored_or_custom(&self, word_lower: &str) -> bool {
        self.custom_words.contains(word_lower) || self.loanwords.contains(word_lower)
    }

    pub fn is_common(&self, word_lower: &str) -> bool {
        self.common_set.contains(word_lower)
    }

    pub fn add_custom_word(&mut self, word: &str) {
        let lower = word.trim().to_lowercase();
        if !lower.is_empty() {
            self.custom_words.insert(lower);
        }
    }

    pub fn set_custom_words(&mut self, words: Vec<String>) {
        self.custom_words = words
            .into_iter()
            .map(|w| w.trim().to_lowercase())
            .filter(|w| !w.is_empty())
            .collect();
    }
}

/// Generate valid Vietnamese syllables for candidate matching in the suggester.
/// Uses the canonical Vietnamese onset + rime + tone rules.
fn generate_candidate_syllables(style: ToneStyle) -> Vec<String> {
    let mut set = HashSet::with_capacity(12000);
    let all_tones = [
        Tone::Ngang,
        Tone::Huyen,
        Tone::Sac,
        Tone::Hoi,
        Tone::Nga,
        Tone::Nang,
    ];
    let stop_tones = [Tone::Sac, Tone::Nang];

    for &onset in VALID_ONSETS {
        for &rime in VALID_RIMES {
            let rchars: Vec<char> = rime.chars().collect();
            let mut v_end = 0;
            while v_end < rchars.len() && is_vowel(rchars[v_end]) {
                v_end += 1;
            }
            if v_end == 0 {
                continue;
            }
            let vowels = &rchars[..v_end];
            let coda: String = rchars[v_end..].iter().collect();

            // Skip invalid onset + first vowel combos early
            let first_v = vowels[0];
            match onset {
                "c" if matches!(first_v, 'e' | 'ê' | 'i' | 'y') => continue,
                "k" if !matches!(first_v, 'e' | 'ê' | 'i' | 'y') => continue,
                "g" if matches!(first_v, 'e' | 'ê' | 'i') => continue,
                "gh" if !matches!(first_v, 'e' | 'ê' | 'i') => continue,
                "ng" if matches!(first_v, 'e' | 'ê' | 'i') => continue,
                "ngh" if !matches!(first_v, 'e' | 'ê' | 'i') => continue,
                // Avoid redundant "qu" + "u..." / "o..." except valid ones
                "qu" if matches!(first_v, 'u' | 'ư') => continue,
                // "gi" + "i" handled as "g" + "i" or "gi" + other vowels
                "gi" if first_v == 'i' => continue,
                _ => {}
            }

            let tones: &[Tone] = if is_stop_coda(&coda) {
                &stop_tones
            } else {
                &all_tones
            };

            for &tone in tones {
                let syl = build_syllable(onset, vowels, &coda, tone, style);
                if check_syllable(&syl, style) == SyllableCheck::Valid {
                    set.insert(syl);
                }
            }
        }
    }

    // Also add special "gi" + "ê..." syllables (giết, giếng, giễu, giêng)
    for &rime in &["êt", "êng", "êu", "êm", "ên", "êp", "êc"] {
        let rchars: Vec<char> = rime.chars().collect();
        let vowels = &rchars[..1];
        let coda: String = rchars[1..].iter().collect();
        let tones: &[Tone] = if is_stop_coda(&coda) {
            &stop_tones
        } else {
            &all_tones
        };
        for &tone in tones {
            let syl = build_syllable("gi", vowels, &coda, tone, style);
            set.insert(syl);
        }
    }

    // Ensure all common syllables are included
    for &s in COMMON_SYLLABLES {
        set.insert(s.to_string());
    }

    set.into_iter().collect()
}
