# Tài liệu Bảo mật — VietCheck

Tài liệu này mô tả mô hình mối đe dọa (Threat Model) và các lớp phòng vệ đã được triển khai trong mã nguồn VietCheck nhằm hạn chế tối đa bề mặt tấn công trên Chrome Extension và WebAssembly.

---

## 1. Quyền hạn tối thiểu (Least Privilege)

Trong `extension/public/manifest.json`:
- **Quyền duy nhất**: `permissions: ["storage"]` (chỉ dùng để lưu cài đặt kiểu dấu thanh và từ điển cá nhân của người dùng).
- **Không yêu cầu** `tabs`, `cookies`, `webRequest`, `clipboardRead`, hay `host_permissions` để gọi mạng.
- **Không khai báo `web_accessible_resources`**: File `.wasm` chỉ được nạp nội bộ bởi Background Service Worker, giúp ngăn trang web bên thứ 3 dò quét (`extension fingerprinting`) xem người dùng có cài VietCheck hay không.
- **CSP chặt chẽ cho Extension Pages**:
  ```json
  "extension_pages": "script-src 'self' 'wasm-unsafe-eval'; object-src 'none'"
  ```

---

## 2. Bảo vệ dữ liệu nhạy cảm của người dùng

1. **100% Offline, không truyền dữ liệu ra ngoài**: Mọi xử lý diễn ra cục bộ trong WASM sandbox của Chrome; không có bất kỳ lời gọi `fetch` / `XMLHttpRequest` / `WebSocket` nào ra Internet.
2. **Tự động loại trừ ô nhập liệu nhạy cảm** (`extension/src/content/measure.ts`):
   - Chỉ gắn vào `textarea`, `contenteditable`, và `input` dạng `text` / `search` (bỏ qua `password`, `email`, `tel`, `number`, `hidden`...).
   - Chặn toàn bộ trường có `autocomplete` chứa `password`, `cc-`, `one-time-code`, `otp`, `cvv`, `cvc`, `csc`, `pin`, `secret`, `token`, `webauthn`.
   - Chặn các trường có thuộc tính `name` hoặc `id` khớp từ khóa nhạy cảm (`password`, `passwd`, `pwd`, `otp`, `cvv`, `cvc`, `credit_card`, `pin_code`, `api_key`, `access_token`, `private_key`...).
   - Cho phép website chủ động tắt bằng `data-vietcheck="off"`.

---

## 3. Chống XSS, Tampering và Injection

- **Loại bỏ hoàn toàn `innerHTML`**: Toàn bộ giao diện trong `overlay.ts`, `popup.ts`, và `measure.ts` chỉ sử dụng `document.createElement`, `textContent` và `replaceChildren()`. Dữ liệu văn bản từ trang web hoặc từ điển không bao giờ được phân tích như HTML.
- **Closed Shadow DOM** (`extension/src/content/overlay.ts`):
  - Giao diện gạch chân và popover được gắn vào `attachShadow({ mode: 'closed' })` và không đặt `id` cố định dễ đoán trên DOM.
  - Mã JavaScript của trang web không thể truy cập `shadowRoot` để đọc gợi ý, giả mạo nút bấm hoặc chèn CSS/DOM vào giao diện VietCheck.
  - Content script dùng `Symbol.for(...)` cục bộ để chống khởi tạo trùng lặp thay vì dựa vào DOM element dễ bị trang web giả mạo.
- **Kiểm tra khớp nội dung trước khi thay thế** (`replaceIssueInElement`):
  - Trước khi ghi đè từ gợi ý vào ô nhập liệu, hệ thống kiểm tra `value.slice(issue.start, issue.end) === issue.word` (hoặc `range.toString() === issue.word`), ngăn chặn tình trạng lệch offset làm hỏng nội dung khi DOM thay đổi đột ngột.

---

## 4. Xác thực thông điệp & Chống DoS (Denial of Service)

- **Xác thực nguồn gửi (`sender.id`)** (`extension/src/background/service-worker.ts`):
  - Mọi thông điệp gửi đến `chrome.runtime.onMessage` đều phải thỏa `sender.id === chrome.runtime.id`. Yêu cầu từ extension khác hoặc ngữ cảnh ngoài sẽ bị từ chối ngay lập tức.
- **Kiểm tra schema nghiêm ngặt ở runtime**:
  - Xác thực kiểu dữ liệu cho từng trường (`type`, `text`, `enabled`, `toneStyle` chỉ nhận `'new' | 'old'`, `word` cắt khoảng trắng và giới hạn độ dài).
- **Giới hạn tài nguyên hai lớp (JS + Rust/WASM)**:
  - `MAX_TEXT_LENGTH = 50_000` ký tự mỗi lần kiểm tra (tránh trang web độc hại nhồi hàng megabyte gây treo tab/worker).
  - `MAX_ISSUES = 200` lỗi tối đa mỗi lần trả về (giới hạn số node DOM overlay).
  - `MAX_CUSTOM_WORDS = 2_000` từ và `MAX_CUSTOM_WORD_CHARS = 64` ký tự mỗi từ (tránh lạm dụng `chrome.storage.sync` và bộ nhớ WASM).

---

## 5. Lưu ý bảo mật khi phát triển tiếp

- Không thêm `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `eval`, hoặc `new Function` vào bất kỳ file nào trong `extension/src/`.
- Nếu sau này bổ sung tính năng tùy chọn gọi API bên ngoài (ví dụ LLM sửa văn phong), cần tách thành quyền `optional_host_permissions` do người dùng chủ động cấp phép và hiển thị cảnh báo rõ trước khi gửi văn bản.
- Luôn giữ `cargo test` và `npm run typecheck` xanh trước khi đóng gói phát hành.
