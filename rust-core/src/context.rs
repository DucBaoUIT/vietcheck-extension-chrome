use std::collections::{HashMap, HashSet};

use crate::vietnamese::{base_ascii_char, match_casing, normalize_nfc};

#[derive(Debug, Clone)]
pub struct WordToken {
    pub text: String,
    pub lower: String,
    pub utf16_start: usize,
    pub utf16_end: usize,
    /// Clause/sentence group ID — tokens across punctuation (`, . ! ? ; : ( ) \n`) have different clause_id
    pub clause_id: usize,
}

#[derive(Debug, Clone)]
pub struct ContextIssue {
    pub utf16_start: usize,
    pub utf16_end: usize,
    pub phrase: String,
    pub suggestion: String,
    pub message: String,
}

/// Curated explicit 2-word and 3-word real-word Vietnamese contextual errors.
/// Format: (wrong_phrase_lower, correct_phrase_lower, explanation)
const EXPLICIT_PHRASE_RULES: &[(&str, &str, &str)] = &[
    ("sử lý", "xử lý", "Cụm từ đúng chính tả trong ngữ cảnh này là 'xử lý'."),
    ("xử dụng", "sử dụng", "Cụm từ đúng chính tả là 'sử dụng'."),
    ("chuẩn đoán", "chẩn đoán", "Trong y khoa/kỹ thuật, từ đúng là 'chẩn đoán' (khám và kết luận)."),
    ("bổ xung", "bổ sung", "Cụm từ đúng chính tả là 'bổ sung'."),
    ("sát nhập", "sáp nhập", "Cụm từ đúng chính tả là 'sáp nhập'."),
    ("xát nhập", "sáp nhập", "Cụm từ đúng chính tả là 'sáp nhập'."),
    ("vô hình chung", "vô hình trung", "Thành ngữ đúng chính tả là 'vô hình trung'."),
    ("tựu chung", "tựu trung", "Cụm từ đúng chính tả là 'tựu trung'."),
    ("cập nhập", "cập nhật", "Cụm từ đúng chính tả là 'cập nhật'."),
    ("trân thành", "chân thành", "Cụm từ đúng chính tả là 'chân thành'."),
    ("chân trọng", "trân trọng", "Cụm từ đúng chính tả là 'trân trọng'."),
    ("dành giật", "giành giật", "Cụm từ đúng chính tả là 'giành giật'."),
    ("giành dụm", "dành dụm", "Cụm từ đúng chính tả là 'dành dụm'."),
    ("sáng lạn", "xán lạn", "Cụm từ đúng chính tả là 'xán lạn'."),
    ("suông sẻ", "suôn sẻ", "Cụm từ đúng chính tả là 'suôn sẻ'."),
    ("chấp bút", "chắp bút", "Cụm từ đúng chính tả là 'chắp bút'."),
    ("xuất sắt", "xuất sắc", "Cụm từ đúng chính tả là 'xuất sắc'."),
    ("suất sắc", "xuất sắc", "Cụm từ đúng chính tả là 'xuất sắc'."),
    ("đề suất", "đề xuất", "Cụm từ đúng chính tả là 'đề xuất'."),
    ("sản suất", "sản xuất", "Cụm từ đúng chính tả là 'sản xuất'."),
    ("xản xuất", "sản xuất", "Cụm từ đúng chính tả là 'sản xuất'."),
    ("xản phẩm", "sản phẩm", "Cụm từ đúng chính tả là 'sản phẩm'."),
    ("chính sát", "chính xác", "Cụm từ đúng chính tả là 'chính xác'."),
    ("tập chung", "tập trung", "Cụm từ đúng chính tả là 'tập trung'."),
    ("bánh trưng", "bánh chưng", "Cụm từ đúng chính tả là 'bánh chưng'."),
    ("đẹp đẻ", "đẹp đẽ", "Từ láy đúng chính tả là 'đẹp đẽ'."),
    ("mạnh mẻ", "mạnh mẽ", "Từ láy đúng chính tả là 'mạnh mẽ'."),
    ("sạch sẻ", "sạch sẽ", "Từ láy đúng chính tả là 'sạch sẽ'."),
    ("rỏ ràng", "rõ ràng", "Cụm từ đúng chính tả là 'rõ ràng'."),
    ("kỹ lưởng", "kỹ lưỡng", "Cụm từ đúng chính tả là 'kỹ lưỡng'."),
    ("dể dàng", "dễ dàng", "Cụm từ đúng chính tả là 'dễ dàng'."),
    ("bắt buột", "bắt buộc", "Cụm từ đúng chính tả là 'bắt buộc'."),
    ("xắp xếp", "sắp xếp", "Cụm từ đúng chính tả là 'sắp xếp'."),
    ("sắp sếp", "sắp xếp", "Cụm từ đúng chính tả là 'sắp xếp'."),
    ("sấp xếp", "sắp xếp", "Cụm từ đúng chính tả là 'sắp xếp'."),
    ("xem sét", "xem xét", "Cụm từ đúng chính tả là 'xem xét'."),
    ("chao đổi", "trao đổi", "Cụm từ đúng chính tả là 'trao đổi'."),
    ("chiển khai", "triển khai", "Cụm từ đúng chính tả là 'triển khai'."),
    ("chực tiếp", "trực tiếp", "Cụm từ đúng chính tả là 'trực tiếp'."),
    ("chách nhiệm", "trách nhiệm", "Cụm từ đúng chính tả là 'trách nhiệm'."),
    ("trương trình", "chương trình", "Cụm từ đúng chính tả là 'chương trình'."),
    ("trất lượng", "chất lượng", "Cụm từ đúng chính tả là 'chất lượng'."),
    ("sác nhận", "xác nhận", "Cụm từ đúng chính tả là 'xác nhận'."),
    ("sây dựng", "xây dựng", "Cụm từ đúng chính tả là 'xây dựng'."),
    ("phát chiển", "phát triển", "Cụm từ đúng chính tả là 'phát triển'."),
    ("lịch xử", "lịch sử", "Cụm từ đúng chính tả là 'lịch sử'."),
    ("hổ trợ", "hỗ trợ", "Cụm từ đúng chính tả là 'hỗ trợ'."),
    ("nghĩ ngơi", "nghỉ ngơi", "Cụm từ đúng chính tả là 'nghỉ ngơi'."),
    ("nghĩ phép", "nghỉ phép", "Cụm từ đúng chính tả là 'nghỉ phép'."),
    ("nghĩ hè", "nghỉ hè", "Cụm từ đúng chính tả là 'nghỉ hè'."),
    ("đặt biệt", "đặc biệt", "Cụm từ đúng chính tả là 'đặc biệt'."),
    ("mặt dù", "mặc dù", "Liên từ đúng chính tả là 'mặc dù'."),
    ("sữa chữa", "sửa chữa", "Cụm từ đúng chính tả là 'sửa chữa'."),
    ("chĩnh sửa", "chỉnh sửa", "Cụm từ đúng chính tả là 'chỉnh sửa'."),
    ("chỉnh sữa", "chỉnh sửa", "Cụm từ đúng chính tả là 'chỉnh sửa'."),
    ("kiễm tra", "kiểm tra", "Cụm từ đúng chính tả là 'kiểm tra'."),
    ("kỷ thuật", "kỹ thuật", "Cụm từ đúng chính tả là 'kỹ thuật'."),
    ("cãm ơn", "cảm ơn", "Cụm từ đúng chính tả là 'cảm ơn'."),
    ("cãm thấy", "cảm thấy", "Cụm từ đúng chính tả là 'cảm thấy'."),
    ("xin lổi", "xin lỗi", "Cụm từ đúng chính tả là 'xin lỗi'."),
    ("lổi chính tả", "lỗi chính tả", "Cụm từ đúng chính tả là 'lỗi chính tả'."),
    ("sơ xuất", "sơ suất", "Cụm từ đúng chính tả là 'sơ suất'."),
    ("xơ suất", "sơ suất", "Cụm từ đúng chính tả là 'sơ suất'."),
    ("xơ xuất", "sơ suất", "Cụm từ đúng chính tả là 'sơ suất'."),
    ("thăm quan", "tham quan", "Cụm từ chuẩn chính tả là 'tham quan'."),
    ("bảng lĩnh", "bản lĩnh", "Cụm từ đúng chính tả là 'bản lĩnh'."),
    ("trí mạng", "chí mạng", "Cụm từ đúng chính tả là 'chí mạng'."),
    ("chỉnh chu", "chỉn chu", "Cụm từ đúng chính tả là 'chỉn chu'."),
    ("dư giả", "dư dả", "Cụm từ đúng chính tả là 'dư dả'."),
    ("giả thiết", "giả thuyết", "Trong khoa học, khi nói về lập luận chưa chứng minh dùng 'giả thuyết'."),
    ("lãng mạng", "lãng mạn", "Cụm từ đúng chính tả là 'lãng mạn'."),
    ("nhận chức", "nhậm chức", "Cụm từ chuẩn trang trọng là 'nhậm chức'."),
    ("xáng suốt", "sáng suốt", "Cụm từ đúng chính tả là 'sáng suốt'."),
    ("chau chuốt", "trau chuốt", "Cụm từ đúng chính tả là 'trau chuốt'."),
    ("chau dồi", "trau dồi", "Cụm từ đúng chính tả là 'trau dồi'."),
];

/// High-confidence fixed Vietnamese 2-word collocations used for:
/// 1) Exact-skeleton tone/diacritic mismatch ("ngoái ra" -> "ngoài ra", "hệ thóng" -> "hệ thống")
/// 2) 1-edit-distance typo matching on the non-common syllable ("quá trìn" -> "quá trình", "trìn bày" -> "trình bày")
const STRONG_COLLOCATIONS: &[&str] = &[
    // Liên từ & cụm chuyển ý
    "ngoài ra",
    "tuy nhiên",
    "mặc dù",
    "bởi vì",
    "cho nên",
    "hơn nữa",
    "chẳng hạn",
    "đặc biệt",
    "tất nhiên",
    "đương nhiên",
    "ngược lại",
    "trước hết",
    "cuối cùng",
    "tóm lại",
    "nói chung",
    "đồng thời",
    "bên cạnh",
    "mặt khác",
    "nhìn chung",
    "thực tế",
    "thậm chí",
    "nhất là",
    "ít nhất",
    "hầu hết",
    "phần lớn",
    "toàn bộ",
    // Các cụm từ với "trình", "tình", "trường", "hoạt", "chuyển"...
    "quá trình",
    "chương trình",
    "quy trình",
    "lộ trình",
    "lịch trình",
    "hành trình",
    "lập trình",
    "công trình",
    "giáo trình",
    "trình bày",
    "trình duyệt",
    "trình độ",
    "tình hình",
    "tình trạng",
    "tình huống",
    "trường hợp",
    "môi trường",
    "thị trường",
    "hoạt động",
    "chuyển đổi",
    "trao đổi",
    "thay đổi",
    "khởi động",
    "tự động",
    "cộng đồng",
    "đồng nghiệp",
    "bộ phận",
    "phòng ban",
    "công ty",
    "doanh nghiệp",
    "tổ chức",
    "cơ quan",
    "đơn vị",
    "cạnh tranh",
    "chiến lược",
    "giải thích",
    "đề nghị",
    "đề cập",
    "thảo luận",
    "thống nhất",
    "cam kết",
    "đảm bảo",
    "tuân thủ",
    "kiểm soát",
    "giám sát",
    "quản lý",
    "điều hành",
    "phối hợp",
    "hợp tác",
    "hỗ trợ",
    "tư vấn",
    "đào tạo",
    "tuyển dụng",
    "thử nghiệm",
    "nghiệm thu",
    "bàn giao",
    "vận chuyển",
    "giao hàng",
    "đặt hàng",
    "sử dụng",
    "áp dụng",
    "tận dụng",
    "xây dựng",
    "thiết kế",
    "chỉnh sửa",
    "cải thiện",
    "cải tiến",
    "khắc phục",
    "xử lý",
    "đáp ứng",
    "phục vụ",
    "chăm sóc",
    "liên hệ",
    "liên lạc",
    "thông báo",
    "công bố",
    "giới thiệu",
    "mô tả",
    "liệt kê",
    "tổng kết",
    "tóm tắt",
    "nhận xét",
    "so sánh",
    "lựa chọn",
    "phê duyệt",
    "xác thực",
    "xác minh",
    "chứng minh",
    "bảo vệ",
    "phòng ngừa",
    "ngăn chặn",
    "hạn chế",
    "giảm thiểu",
    "tăng cường",
    "mở rộng",
    "duy trì",
    "tiếp tục",
    "tạm dừng",
    "chấm dứt",
    "hủy bỏ",
    "loại bỏ",
    "thay thế",
    "chuyển giao",
    "truy cập",
    "đăng nhập",
    "đăng xuất",
    "đăng ký",
    "tìm kiếm",
    "sắp xếp",
    "hiển thị",
    "sao chép",
    "khởi tạo",
    "kết thúc",
    "bắt đầu",
    "xuất hiện",
    "phụ thuộc",
    "tương thích",
    "tương ứng",
    "tương tự",
    "khác biệt",
    "chính thức",
    "tạm thời",
    "vĩnh viễn",
    "ngẫu nhiên",
    "liên tục",
    "định kỳ",
    "thường xuyên",
    "chắc chắn",
    "nhất định",
    "hoàn toàn",
    "tuyệt đối",
    "tương đối",
    "cơ bản",
    "chủ yếu",
    "trọng tâm",
    "cốt lõi",
    "nổi bật",
    "phổ biến",
    "thông dụng",
    "chuyên nghiệp",
    "chuyên môn",
    "nghiệp vụ",
    "kỹ năng",
    "kiến thức",
    "năng lực",
    "thái độ",
    "phong cách",
    "điều kiện",
    "hoàn cảnh",
    "bối cảnh",
    "sự kiện",
    "sự cố",
    "rủi ro",
    "nguy cơ",
    "hậu quả",
    "tác động",
    "ý nghĩa",
    "mục đích",
    "vai trò",
    "vị trí",
    "chức năng",
    "nhiệm vụ",
    "công cụ",
    "phương tiện",
    "thiết bị",
    "tài nguyên",
    "nguồn lực",
    "nhân sự",
    "nhân lực",
    "tài chính",
    "kinh tế",
    "xã hội",
    "văn hóa",
    "giáo dục",
    "pháp lý",
    "quy định",
    "minh họa",
    "ví dụ",
    "đặc trưng",
    "đặc điểm",
    "tính chất",
    "bản chất",
    "hiện tượng",
    "xu hướng",
    "tiềm năng",
    "triển vọng",
    "tầm nhìn",
    "sứ mệnh",
    "cảm xúc",
    "cảm giác",
    "cảm nhận",
    "suy nghĩ",
    "ý tưởng",
    "quan điểm",
    "góc nhìn",
    "nhận định",
    "kết luận",
    "giả thuyết",
    "bằng chứng",
    "số liệu",
    "chỉ số",
    "tỷ lệ",
    "mức độ",
    "phạm vi",
    "quy mô",
    "kích thước",
    "trọng lượng",
    "khoảng cách",
    "thời điểm",
    "thời hạn",
    "tiến độ",
    // Động từ & cụm phổ biến khác
    "kiểm tra",
    "chính tả",
    "ngữ pháp",
    "văn bản",
    "hệ thống",
    "ứng dụng",
    "công việc",
    "thời gian",
    "kế hoạch",
    "báo cáo",
    "hợp đồng",
    "khách hàng",
    "nhân viên",
    "sản phẩm",
    "dịch vụ",
    "chất lượng",
    "hiệu quả",
    "bảo mật",
    "an toàn",
    "thông tin",
    "dữ liệu",
    "tài khoản",
    "mật khẩu",
    "giao diện",
    "tính năng",
    "người dùng",
    "trải nghiệm",
    "cập nhật",
    "xác nhận",
    "phản hồi",
    "yêu cầu",
    "đề xuất",
    "giải quyết",
    "hoàn thành",
    "triển khai",
    "vận hành",
    "bảo trì",
    "nâng cấp",
    "tối ưu",
    "đánh giá",
    "phân tích",
    "thống kê",
    "tổng hợp",
    "chia sẻ",
    "kết nối",
    "đồng bộ",
    "lưu trữ",
    "sao lưu",
    "khôi phục",
    "cài đặt",
    "cấu hình",
    "hướng dẫn",
    "tài liệu",
    "dự án",
    "mục tiêu",
    "kết quả",
    "vấn đề",
    "nguyên nhân",
    "giải pháp",
    "phương án",
    "tiêu chuẩn",
    "nguyên tắc",
    "chính sách",
    "điều khoản",
    "trách nhiệm",
    "quyền lợi",
    "nghĩa vụ",
    "thách thức",
    "khó khăn",
    "thuận lợi",
    "ưu điểm",
    "nhược điểm",
    "lợi ích",
    "giá trị",
    "chi phí",
    "doanh thu",
    "lợi nhuận",
    "ngân sách",
    "thanh toán",
    "hóa đơn",
    "biên bản",
    "hồ sơ",
    "thủ tục",
    "chứng từ",
    "kỹ thuật",
    "công nghệ",
    "ngôn ngữ",
    "phần mềm",
    "liên quan",
    "ảnh hưởng",
    "quyết định",
    "thực hiện",
    "phát triển",
    "kinh nghiệm",
    "cảm ơn",
    "xin lỗi",
    "xin chào",
    "tạm biệt",
    "chúc mừng",
    "trân trọng",
    "chân thành",
    "kính gửi",
    "kính chào",
    "vui lòng",
    "sẵn sàng",
    "thoải mái",
    "cẩn thận",
    "chính xác",
    "rõ ràng",
    "chi tiết",
    "cụ thể",
    "đầy đủ",
    "kịp thời",
    "nhanh chóng",
    "dễ dàng",
    "đơn giản",
    "phức tạp",
    "quan trọng",
    "cần thiết",
    "phù hợp",
    "hợp lý",
    "khả thi",
    "ổn định",
    "bền vững",
    "minh bạch",
    "công bằng",
    "khách quan",
    "chủ quan",
    "tích cực",
    "tiêu cực",
    "nghiêm túc",
    "tuyệt vời",
    "bình thường",
    "hiệu suất",
    "tốc độ",
    "dung lượng",
    "bộ nhớ",
    "mọi người",
    "chúng tôi",
    "chúng ta",
    "hiện tại",
    "hiện nay",
    "tương lai",
    "quá khứ",
    "hôm nay",
    "ngày mai",
    "hôm qua",
    "tiếng việt",
    "việt nam",
];

/// Legitimate 2-word pairs that should never be falsely flagged.
const VALID_PAIR_ALLOWLIST: &[&str] = &[
    "cám ơn",
    "hòa bình",
    "hoà bình",
    "khỏe mạnh",
    "khoẻ mạnh",
    "mặt trời",
    "tự tin",
    "xem xét",
    "chẩn đoán",
    "bổ sung",
    "sáp nhập",
    "dành dụm",
    "giành giật",
    "nghiêm khắc",
    "chính phủ",
    "thời tiết",
    "báo thức",
    "báo mới",
    "hệ số",
    "tài năng",
    "nhân dân",
    "khách sạn",
    "dịch chuyển",
    "chất xám",
    "hiệu trưởng",
    "bảo hiểm",
    "bảo hành",
    "bảo quản",
    "an ninh",
    "thông minh",
    "dữ dội",
    "tính toán",
    "người lớn",
    "người nhà",
    "trải qua",
    "xác định",
    "phản ánh",
    "phản ứng",
    "yêu thích",
    "yêu thương",
    "đề bài",
    "giải trí",
    "hoàn hảo",
    "nâng cao",
    "đánh dấu",
    "phân bổ",
    "phân loại",
    "tổng quan",
    "kết hợp",
    "lưu ý",
    "cài cắm",
    "hướng tới",
    "nguyên bản",
    "giải thưởng",
    "phương pháp",
    "tiêu đề",
    "chính trị",
    "điều chỉnh",
    "quyền hạn",
    "lợi thế",
    "giá cả",
    "hóa học",
    "hồ bơi",
    "kỹ sư",
    "phần cứng",
    "thực chất",
    "thực sự",
    "phát hiện",
    "phát hành",
    "cảm thấy",
    "chúc phúc",
    "vui vẻ",
    "cẩn trọng",
    "chi nhánh",
    "cụ ông",
    "cụ bà",
    "quan tâm",
    "cần cù",
    "ổn thỏa",
    "chủ động",
    "tích lũy",
    "tiêu dùng",
    "tiêu biểu",
    "bình tĩnh",
    "bình luận",
    "hiện đại",
    "quá tải",
    "quá mức",
    "quá trời",
    "quá nhiều",
    "quá lớn",
    "quá nhỏ",
    "quá nhanh",
    "quá chậm",
    "quá đẹp",
    "quá tốt",
    "quá xa",
    "quá gần",
    "quá lâu",
    "quá sớm",
    "quá muộn",
    "quá đáng",
    "quá cố",
    "quá sức",
    "quá chừng",
];

/// Function words that should not appear twice consecutively in Vietnamese.
const NO_REPEAT_WORDS: &[&str] = &[
    "và", "của", "là", "trong", "với", "cho", "được", "không", "những", "các", "để", "nhưng",
    "bởi", "vì", "nên", "khi", "nếu", "thì", "hoặc", "hay", "rằng", "mà", "đã", "đang", "sẽ",
    "tuy", "mặc", "ngoài",
];

/// Common real Vietnamese standalone syllables that must NEVER be replaced by fuzzy 1-edit collocation matching
/// (prevents false positives like "quá trời", "quá tính", "quá tin", "quá lâu", etc.).
const SAFE_STANDALONE_WORDS: &[&str] = &[
    "là", "của", "và", "có", "trong", "không", "được", "người", "với", "cho", "một", "các",
    "những", "đã", "này", "để", "khi", "về", "như", "từ", "đến", "cũng", "nhiều", "rất",
    "tôi", "bạn", "chúng", "ta", "họ", "anh", "chị", "em", "ông", "bà", "mình", "ai", "gì",
    "sẽ", "đang", "bị", "do", "vì", "nên", "nhưng", "mà", "hay", "hoặc", "nếu", "thì",
    "làm", "đi", "nói", "biết", "thấy", "muốn", "cần", "phải", "thể", "đây", "đó", "kia",
    "nào", "sao", "thế", "vậy", "rồi", "lại", "còn", "hơn", "nhất", "quá", "lắm", "chỉ",
    "mới", "vẫn", "đều", "cùng", "theo", "trên", "dưới", "sau", "trước", "giữa", "ngoài",
    "bên", "qua", "ra", "vào", "lên", "xuống", "tiếng", "việt", "nam", "nhà", "nước", "việc",
    "ngày", "năm", "tháng", "giờ", "phút", "giây", "hôm", "nay", "mai", "tối", "sáng", "trưa",
    "chiều", "đêm", "thời", "gian", "cuộc", "sống", "công", "học", "sinh", "viên", "trường",
    "lớp", "thầy", "cô", "sách", "bài", "viết", "đọc", "nghe", "hiểu", "nghĩ", "tưởng",
    "chính", "tả", "lỗi", "sửa", "đúng", "sai", "tốt", "xấu", "đẹp", "lớn", "nhỏ", "cao",
    "thấp", "nhanh", "chậm", "dễ", "khó", "cũ", "ít", "đủ", "thiếu", "hết", "xong", "bắt",
    "đầu", "kết", "thúc", "giúp", "hỗ", "trợ", "dùng", "sử", "dụng", "chạy", "tạo", "mở",
    "đóng", "lưu", "xóa", "thêm", "bớt", "đổi", "chọn", "tìm", "kiếm", "xem", "gửi", "nhận",
    "trả", "lời", "hỏi", "cảm", "ơn", "xin", "chào", "tạm", "biệt", "chúc", "mừng", "vui",
    "buồn", "khỏe", "mạnh", "hòa", "bình", "hạnh", "phúc", "thành", "yêu", "thương", "quý",
    "trọng", "kính", "tin", "tính", "tình", "trình", "trời", "đất", "gió", "mưa", "nắng",
    "lạnh", "nóng", "ấm", "mát", "xa", "gần", "lâu", "sớm", "muộn", "mức", "tải", "sức",
    "đáng", "khứ", "cố", "bài", "bàn", "bạn", "bản", "bán", "bận", "bắt", "bằng", "bên",
    "bệnh", "biến", "biết", "bình", "bỏ", "bộ", "bốn", "bước", "buổi", "cách", "cái", "cần",
    "cấp", "câu", "cây", "cha", "chạy", "chất", "châu", "chết", "chia", "chiếc", "chiến",
    "chín", "chịu", "chỗ", "chơi", "chờ", "chợ", "chủ", "chưa", "chữ", "chức", "chứng",
    "con", "còn", "cửa", "cứng", "cứu", "dài", "dạy", "dân", "dần", "dẫn", "dấu", "dậy",
    "dịch", "diện", "dịp", "dòng", "dù", "dưới", "dừng", "dựng", "đá", "đặc", "đặt", "đầy",
    "đem", "đen", "đeo", "để", "đều", "địa", "điểm", "điện", "điều", "đỉnh", "định", "đỏ",
    "đọc", "đòi", "đón", "đóng", "độ", "độc", "đội", "đông", "đồng", "động", "đời", "đợi",
    "đơn", "đủ", "đưa", "đứng", "đường", "gái", "gặp", "gần", "ghế", "giá", "già", "giải",
    "giảm", "giản", "giao", "giáo", "giàu", "giấy", "giữ", "giữa", "góc", "gọi", "gồm",
    "góp", "gốc", "gửi", "hai", "hàng", "hành", "hào", "hãy", "hệ", "hiện", "hình", "hoa",
    "hóa", "hoàn", "hoạt", "hỏi", "họp", "hợp", "hướng", "hưởng", "hữu", "kém", "kéo",
    "kể", "kế", "kết", "khá", "khả", "khác", "khách", "khai", "khám", "khắp", "khí", "khoa",
    "khoảng", "khỏe", "khối", "khỏi", "khó", "khu", "khung", "kiểm", "kiến", "kiện", "kiểu",
    "kim", "kinh", "kịp", "kỳ", "kỹ", "lạ", "lạc", "lái", "lại", "làm", "làng", "lạnh",
    "lao", "lập", "lấy", "lệ", "lễ", "lịch", "liên", "liệu", "lo", "loại", "loài", "lòng",
    "lối", "lỗi", "lợi", "lớp", "lời", "lớn", "luật", "lúc", "luôn", "lựa", "lực", "lượng",
    "lưu", "lý", "mã", "mãi", "mạng", "mạnh", "mất", "mật", "mẫu", "màu", "máy", "may",
    "mặc", "mặt", "mắt", "mẹ", "mềm", "mệt", "miền", "miễn", "minh", "mọi", "món", "mỏng",
    "mỗi", "mối", "môi", "một", "mở", "mới", "mua", "mùa", "mục", "mũi", "muốn", "mức",
    "mừng", "mỹ", "nắm", "nằm", "năng", "nặng", "nấu", "nền", "nêu", "nếu", "ngành", "ngay",
    "ngắn", "nghe", "nghề", "nghệ", "nghỉ", "nghĩ", "nghĩa", "ngoại", "ngọc", "ngon", "ngôn",
    "ngồi", "ngủ", "nguyên", "nguyễn", "nguồn", "ngữ", "nhạc", "nhanh", "nhau", "nhắc",
    "nhằm", "nhận", "nhập", "nhất", "nhẹ", "nhiều", "nhiệm", "nhiên", "nhiệt", "nhìn", "nhỏ",
    "nhóm", "nhớ", "nhờ", "như", "nhưng", "niềm", "nói", "nổi", "nội", "nông", "nóng", "nơi",
    "nữ", "nửa", "nữa", "nước", "ổn", "phá", "phải", "phản", "phạm", "phần", "phân", "phát",
    "pháp", "phép", "phía", "phí", "phim", "phó", "phố", "phổ", "phòng", "phỏng", "phụ",
    "phú", "phủ", "phục", "phút", "phương", "qua", "quả", "quá", "quân", "quận", "quần",
    "quản", "quan", "quán", "quang", "quảng", "quay", "quê", "quên", "quy", "quý", "quyền",
    "quyết", "quyển", "ra", "rằng", "rất", "rẻ", "riêng", "rõ", "rồi", "rộng", "rơi", "rời",
    "rút", "rừng", "rượu", "sạch", "sách", "sai", "sản", "sáng", "sang", "sao", "sát", "sau",
    "sáu", "sâu", "sẽ", "số", "sống", "sông", "sớm", "sơn", "sở", "sợ", "sửa", "sữa", "sức",
    "sự", "tả", "tác", "tách", "tại", "tài", "tải", "tạm", "tám", "tạo", "tập", "tất", "tắt",
    "tâm", "tầm", "tấm", "tận", "tầng", "tăng", "tây", "tên", "tệ", "thả", "thái", "tham",
    "thăm", "tháng", "thắng", "thẳng", "thành", "thánh", "thạo", "thảo", "thấp", "thật",
    "thấy", "thầy", "thay", "thẻ", "thế", "thể", "thêm", "theo", "thi", "thị", "thích",
    "thiếu", "thiết", "thiện", "thịt", "thoát", "thôi", "thông", "thống", "thời", "thú",
    "thủ", "thu", "thư", "thứ", "thử", "thừa", "thực", "thương", "thường", "thưởng", "tích",
    "tiệc", "tiền", "tiến", "tiện", "tiếng", "tiếp", "tiết", "tiêu", "tìm", "tím", "tín",
    "to", "tòa", "toàn", "toán", "tốc", "tôi", "tối", "tội", "tôn", "tồn", "tổ", "tổn",
    "tổng", "tốt", "tờ", "tới", "tra", "trả", "trà", "trai", "trái", "trải", "trạm", "trăm",
    "trận", "trạng", "tranh", "tránh", "trao", "trắng", "trẻ", "trên", "trí", "trị", "triển",
    "triệu", "tròn", "trọng", "trồng", "trống", "trở", "trợ", "trời", "trụ", "trừ", "trưa",
    "trực", "trung", "trúng", "trước", "trường", "trưởng", "truyền", "tủ", "tuần", "tuân",
    "túi", "tuổi", "tùy", "tuy", "tuyển", "tuyệt", "tư", "từ", "tự", "tức", "từng", "tươi",
    "tương", "tường", "tưởng", "tượng", "tử", "tỷ", "ưu", "ủy", "vai", "vài", "vải", "vạn",
    "văn", "vấn", "vận", "vẫn", "vàng", "vào", "vật", "vậy", "vẽ", "vẻ", "về", "vệ", "vết",
    "vì", "vị", "ví", "việc", "viên", "viện", "viết", "việt", "vinh", "vĩnh", "vốn", "với",
    "vợ", "vụ", "vũ", "vua", "vui", "vùng", "vừa", "vượt", "vững", "xa", "xã", "xác", "xanh",
    "xây", "xấu", "xe", "xem", "xét", "xếp", "xin", "xóa", "xong", "xu", "xử", "xuân",
    "xuất", "xung", "xuống", "xuyên", "yên", "yếu", "yêu",
];

pub struct ContextChecker {
    explicit_2gram: HashMap<String, (&'static str, &'static str)>,
    explicit_3gram: HashMap<String, (&'static str, &'static str)>,
    valid_2grams: HashSet<String>,
    /// Index: (ascii_w1, exact_w2) -> canonical phrase
    by_second_word: HashMap<(String, String), &'static str>,
    /// Index: (exact_w1, ascii_w2) -> canonical phrase
    by_first_word: HashMap<(String, String), &'static str>,
    /// Index: exact_w1 -> Vec<(w2_ascii, canonical_phrase)> for 1-edit fuzzy matching
    fuzzy_by_first: HashMap<String, Vec<(String, &'static str)>>,
    /// Index: exact_w2 -> Vec<(w1_ascii, canonical_phrase)> for 1-edit fuzzy matching
    fuzzy_by_second: HashMap<String, Vec<(String, &'static str)>>,
    safe_standalone: HashSet<String>,
    no_repeat: HashSet<&'static str>,
}

impl ContextChecker {
    pub fn new() -> Self {
        let mut explicit_2gram = HashMap::new();
        let mut explicit_3gram = HashMap::new();

        for &(wrong, right, msg) in EXPLICIT_PHRASE_RULES {
            if wrong == right || msg.is_empty() {
                continue;
            }
            let word_count = wrong.split_whitespace().count();
            if word_count == 2 {
                explicit_2gram.insert(normalize_nfc(wrong), (right, msg));
            } else if word_count == 3 {
                explicit_3gram.insert(normalize_nfc(wrong), (right, msg));
            }
        }

        let mut valid_2grams = HashSet::new();
        let mut by_second_word = HashMap::new();
        let mut by_first_word = HashMap::new();
        let mut fuzzy_by_first: HashMap<String, Vec<(String, &'static str)>> = HashMap::new();
        let mut fuzzy_by_second: HashMap<String, Vec<(String, &'static str)>> = HashMap::new();

        for &phrase in VALID_PAIR_ALLOWLIST {
            valid_2grams.insert(normalize_nfc(phrase));
        }

        for &phrase in STRONG_COLLOCATIONS {
            let norm = normalize_nfc(phrase);
            valid_2grams.insert(norm);

            let parts: Vec<&str> = phrase.split_whitespace().collect();
            if parts.len() == 2 {
                let w1 = normalize_nfc(parts[0]);
                let w2 = normalize_nfc(parts[1]);
                let tl1 = to_ascii_skeleton(&w1);
                let tl2 = to_ascii_skeleton(&w2);

                by_second_word.entry((tl1.clone(), w2.clone())).or_insert(phrase);
                by_first_word.entry((w1.clone(), tl2.clone())).or_insert(phrase);

                if tl2.len() >= 4 {
                    fuzzy_by_first.entry(w1).or_default().push((tl2, phrase));
                }
                if tl1.len() >= 4 {
                    fuzzy_by_second.entry(w2).or_default().push((tl1, phrase));
                }
            }
        }

        let safe_standalone: HashSet<String> = SAFE_STANDALONE_WORDS
            .iter()
            .map(|w| normalize_nfc(w))
            .collect();
        let no_repeat: HashSet<&'static str> = NO_REPEAT_WORDS.iter().copied().collect();

        Self {
            explicit_2gram,
            explicit_3gram,
            valid_2grams,
            by_second_word,
            by_first_word,
            fuzzy_by_first,
            fuzzy_by_second,
            safe_standalone,
            no_repeat,
        }
    }

    /// Analyze sentence tokens for contextual phrase errors and duplicate function words.
    pub fn check_tokens(
        &self,
        tokens: &[WordToken],
        flagged_indices: &HashSet<usize>,
    ) -> Vec<ContextIssue> {
        let mut issues = Vec::new();
        let mut consumed = HashSet::new();
        let n = tokens.len();

        let mut i = 0;
        while i < n {
            if flagged_indices.contains(&i) || consumed.contains(&i) {
                i += 1;
                continue;
            }

            // 1. Check 3-gram explicit rules
            if i + 2 < n
                && tokens[i].clause_id == tokens[i + 1].clause_id
                && tokens[i + 1].clause_id == tokens[i + 2].clause_id
                && !flagged_indices.contains(&(i + 1))
                && !flagged_indices.contains(&(i + 2))
            {
                let key3 = format!(
                    "{} {} {}",
                    tokens[i].lower,
                    tokens[i + 1].lower,
                    tokens[i + 2].lower
                );
                if let Some(&(right, msg)) = self.explicit_3gram.get(&key3) {
                    let orig = format!(
                        "{} {} {}",
                        tokens[i].text,
                        tokens[i + 1].text,
                        tokens[i + 2].text
                    );
                    issues.push(ContextIssue {
                        utf16_start: tokens[i].utf16_start,
                        utf16_end: tokens[i + 2].utf16_end,
                        phrase: orig,
                        suggestion: match_phrase_casing(&tokens[i].text, right),
                        message: msg.to_string(),
                    });
                    consumed.insert(i);
                    consumed.insert(i + 1);
                    consumed.insert(i + 2);
                    i += 3;
                    continue;
                }
            }

            // 2. Check 2-gram rules within same clause
            if i + 1 < n
                && tokens[i].clause_id == tokens[i + 1].clause_id
                && !flagged_indices.contains(&(i + 1))
                && !consumed.contains(&(i + 1))
            {
                let w1 = &tokens[i].lower;
                let w2 = &tokens[i + 1].lower;

                // 2a. Duplicate function word (e.g., "và và", "của của")
                if w1 == w2 && self.no_repeat.contains(w1.as_str()) {
                    let orig = format!("{} {}", tokens[i].text, tokens[i + 1].text);
                    issues.push(ContextIssue {
                        utf16_start: tokens[i].utf16_start,
                        utf16_end: tokens[i + 1].utf16_end,
                        phrase: orig,
                        suggestion: tokens[i].text.clone(),
                        message: format!("Từ '{}' bị lặp liên tiếp.", tokens[i].text),
                    });
                    consumed.insert(i);
                    consumed.insert(i + 1);
                    i += 2;
                    continue;
                }

                let key2 = format!("{} {}", w1, w2);

                // 2b. Explicit 2-gram real-word error rules
                if let Some(&(right, msg)) = self.explicit_2gram.get(&key2) {
                    let orig = format!("{} {}", tokens[i].text, tokens[i + 1].text);
                    issues.push(ContextIssue {
                        utf16_start: tokens[i].utf16_start,
                        utf16_end: tokens[i + 1].utf16_end,
                        phrase: orig,
                        suggestion: match_phrase_casing(&tokens[i].text, right),
                        message: msg.to_string(),
                    });
                    consumed.insert(i);
                    consumed.insert(i + 1);
                    i += 2;
                    continue;
                }

                if !self.valid_2grams.contains(&key2) {
                    let tl1 = to_ascii_skeleton(w1);
                    let tl2 = to_ascii_skeleton(w2);

                    // 2c. Exact-skeleton tone/diacritic mismatch ("ngoái ra" -> "ngoài ra", "hệ thóng" -> "hệ thống")
                    let matched_collocation = self
                        .by_second_word
                        .get(&(tl1.clone(), w2.clone()))
                        .copied()
                        .or_else(|| self.by_first_word.get(&(w1.clone(), tl2.clone())).copied());

                    if let Some(canonical) = matched_collocation {
                        if canonical != key2 {
                            let orig = format!("{} {}", tokens[i].text, tokens[i + 1].text);
                            let suggestion = match_phrase_casing(&tokens[i].text, canonical);
                            issues.push(ContextIssue {
                                utf16_start: tokens[i].utf16_start,
                                utf16_end: tokens[i + 1].utf16_end,
                                phrase: orig,
                                suggestion: suggestion.clone(),
                                message: format!(
                                    "Có vẻ sai dấu thanh theo ngữ cảnh câu — ý bạn là '{}'?",
                                    suggestion
                                ),
                            });
                            consumed.insert(i);
                            consumed.insert(i + 1);
                            i += 2;
                            continue;
                        }
                    }

                    // 2d. Fuzzy 1-edit typo on non-common syllable ("quá trìn" -> "quá trình", "trìn bày" -> "trình bày")
                    let mut fuzzy_match: Option<&'static str> = None;

                    if !self.safe_standalone.contains(w2) {
                        if let Some(cands) = self.fuzzy_by_first.get(w1) {
                            for (cand_ascii, canonical) in cands {
                                if ascii_edit_distance_is_one(&tl2, cand_ascii) {
                                    fuzzy_match = Some(*canonical);
                                    break;
                                }
                            }
                        }
                    }

                    if fuzzy_match.is_none() && !self.safe_standalone.contains(w1) {
                        if let Some(cands) = self.fuzzy_by_second.get(w2) {
                            for (cand_ascii, canonical) in cands {
                                if ascii_edit_distance_is_one(&tl1, cand_ascii) {
                                    fuzzy_match = Some(*canonical);
                                    break;
                                }
                            }
                        }
                    }

                    if let Some(canonical) = fuzzy_match {
                        let orig = format!("{} {}", tokens[i].text, tokens[i + 1].text);
                        let suggestion = match_phrase_casing(&tokens[i].text, canonical);
                        issues.push(ContextIssue {
                            utf16_start: tokens[i].utf16_start,
                            utf16_end: tokens[i + 1].utf16_end,
                            phrase: orig,
                            suggestion: suggestion.clone(),
                            message: format!(
                                "Có vẻ gõ thiếu/nhầm ký tự trong cụm từ — ý bạn là '{}'?",
                                suggestion
                            ),
                        });
                        consumed.insert(i);
                        consumed.insert(i + 1);
                        i += 2;
                        continue;
                    }
                }
            }

            i += 1;
        }

        issues
    }
}

fn to_ascii_skeleton(word: &str) -> String {
    word.chars().map(base_ascii_char).collect()
}

/// Fast exact check: returns true iff Damerau-Levenshtein distance between two ASCII strings is exactly 1
/// (1 insertion, 1 deletion, 1 substitution, or 1 adjacent transposition).
fn ascii_edit_distance_is_one(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let m = ab.len();
    let n = bb.len();

    if m == n {
        let mut diffs = Vec::new();
        for idx in 0..m {
            if ab[idx] != bb[idx] {
                diffs.push(idx);
                if diffs.len() > 2 {
                    return false;
                }
            }
        }
        return match diffs.len() {
            1 => true,
            2 => {
                let (i, j) = (diffs[0], diffs[1]);
                j == i + 1 && ab[i] == bb[j] && ab[j] == bb[i]
            }
            _ => false,
        };
    }

    if m.abs_diff(n) != 1 {
        return false;
    }

    let (shorter, longer) = if m < n { (ab, bb) } else { (bb, ab) };
    let mut i = 0;
    let mut j = 0;
    let mut skipped = false;
    while i < shorter.len() && j < longer.len() {
        if shorter[i] == longer[j] {
            i += 1;
            j += 1;
        } else if !skipped {
            skipped = true;
            j += 1;
        } else {
            return false;
        }
    }
    true
}

fn match_phrase_casing(first_word_template: &str, phrase: &str) -> String {
    let mut parts = phrase.splitn(2, ' ');
    let first = parts.next().unwrap_or(phrase);
    let rest = parts.next();
    let cased_first = match_casing(first_word_template, first);
    match rest {
        Some(r) => format!("{} {}", cased_first, r),
        None => cased_first,
    }
}
