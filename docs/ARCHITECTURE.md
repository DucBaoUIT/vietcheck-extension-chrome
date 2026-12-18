# Kiến trúc hệ thống — VietCheck

## 1. Tổng quan

VietCheck tách biệt rõ ràng thành 2 tầng để vừa đạt hiệu năng native vừa đảm bảo tương thích CSP trên mọi trang web:

```mermaid
flowchart LR
    Page["Trang web (textarea / input / contenteditable)"]
    CS["Content Script (content.js)\n- Trích xuất văn bản & đo tọa độ\n- Closed Shadow DOM Overlay & Popover"]
    SW["Background Service Worker (background.js)\n- Xác thực sender & payload\n- Quản lý chrome.storage.sync"]
    WASM["Rust Core (vietcheck_core_bg.wasm)\n- Pass 1: Âm tiết, luật dấu, Telex/VNI\n- Pass 2: Ngữ cảnh câu & cụm từ"]

    Page -->|focus / input / scroll| CS
    CS -->|chrome.runtime.sendMessage CHECK_TEXT| SW
    SW -->|wasm-bindgen| WASM
    WASM -->|SpellIssue[] UTF-16 offsets| SW
    SW -->|CheckTextResponse| CS
    CS -->|Gạch chân & Popover 1-click| Page
```

### Tại sao chạy WASM trong Background Service Worker?
- Nhiều trang web lớn (Gmail, GitHub, Notion...) áp dụng chính sách CSP nghiêm ngặt không cho phép `wasm-unsafe-eval` trong ngữ cảnh trang web.
- Đặt WASM trong Background Service Worker giúp module luôn chạy dưới CSP riêng của Extension, chỉ nạp bộ nhớ **1 lần duy nhất** cho toàn trình duyệt thay vì nhân bản ở từng tab, đồng thời không cần khai báo `web_accessible_resources`.

---

## 2. Pipeline phân tích trong lõi Rust (`rust-core/src/`)

| File | Trách nhiệm |
|---|---|
| `lib.rs` | Export `VietCheckEngine` qua `wasm-bindgen`, bộ tách từ theo **UTF-16 code unit offsets** (khớp trực tiếp `String.prototype.slice` của JS), theo dõi `clause_id` theo dấu câu, áp đặt giới hạn chống DoS (`MAX_TEXT_CHARS`, `MAX_ISSUES`, `MAX_CUSTOM_WORDS`). |
| `vietnamese.rs` | Chuẩn hóa Unicode NFC, tách `(phụ âm đầu, cụm nguyên âm, âm cuối, thanh điệu)`, kiểm tra luật `c/k`, `g/gh`, `ng/ngh`, xử lý đặc biệt `gi`/`qu`, luật thanh sắc/nặng với âm cuối tắc `p/t/c/ch`, và kiểm tra vị trí đặt dấu thanh theo kiểu mới (`hoà, khoẻ`) hoặc kiểu cũ (`hòa, khỏe`). |
| `telex_vni.rs` | Nhận diện và giải mã lỗi gõ dính phím Telex (`aa, ee, oo, aw, ow, uw, dd, s/f/r/x/j`) và VNI (`1..9`) khi chuỗi chưa hợp lệ nhưng kết quả giải mã là âm tiết tiếng Việt chuẩn. |
| `dictionary.rs` | Sinh tập âm tiết tiếng Việt chuẩn, danh sách âm tiết tần suất cao để ưu tiên thứ hạng gợi ý, từ vay mượn phổ biến và từ điển người dùng. |
| `suggester.rs` | Thuật toán **Weighted Damerau-Levenshtein** có trọng số thấp hơn cho sai dấu thanh cùng chữ cái gốc, nhầm phím QWERTY lân cận và cặp phụ âm dễ nhầm tiếng Việt (`s/x`, `l/n`, `r/d`, `c/k`, `d/đ`). |
| `context.rs` | **Pass 2 — Kiểm tra ngữ cảnh câu** trong cùng mệnh đề (`clause_id`): (1) luật cụm 2-3 từ hay viết nhầm (`sử lý` → `xử lý`, `chuẩn đoán` → `chẩn đoán`, `vô hình chung` → `vô hình trung`...), (2) tự động bắt lỗi sai dấu/mũ trên cụm từ cố định (`ngoái ra` → `ngoài ra`, `kiểm trà` → `kiểm tra`, `hệ thóng` → `hệ thống`), (3) bắt lỗi lặp từ chức năng liên tiếp (`và và`, `của của`). |

---

## 3. Tầng Chrome Extension (`extension/src/`)

- **`background/service-worker.ts`**: Điểm vào duy nhất của WASM engine, đồng bộ cấu hình qua `chrome.storage.sync`.
- **`content/measure.ts`**:
  - Lọc bỏ ô nhập liệu nhạy cảm (password, OTP, thẻ tín dụng...).
  - Đo tọa độ từ/cụm từ sai bằng kỹ thuật **Mirror Div** cho `<textarea>` / `<input>` và **DOM Range API** cho `contenteditable`.
  - Xác minh chuỗi gốc trước khi thay thế (`slice(start, end) === issue.word`) nhằm tránh sai lệch vị trí khi người dùng đang gõ nhanh.
- **`content/overlay.ts`**: Tạo UI trong **closed Shadow DOM** gồm gạch chân theo 3 nhóm màu (đỏ / vàng cam / xanh dương), huy hiệu đếm lỗi góc ô nhập liệu và popover gợi ý sửa lỗi.
- **`content/index.ts`**: Điều phối sự kiện (`focusin`, `input`, `scroll`, `resize`, `ResizeObserver`), debounce 200ms và đồng bộ cài đặt tức thì qua `chrome.storage.onChanged`.
- **`popup/`**: Giao diện bật/tắt, chọn kiểu dấu thanh, kiểm tra nhanh và quản lý từ điển cá nhân.
