# VietCheck — Extension kiểm tra chính tả & ngữ cảnh Tiếng Việt (Rust + WebAssembly)

Extension trình duyệt Chrome (Manifest V3) kiểm tra chính tả và ngữ cảnh câu Tiếng Việt tương tự Grammarly, chạy **100% offline** ngay trên trình duyệt bằng **Rust + WebAssembly (WASM)**.

## Tính năng nổi bật

- **Kiểm tra nguyên câu theo ngữ cảnh (Contextual Phrase Engine)**:
  - Phát hiện lỗi **sai dấu thanh / sai chữ trong cụm từ cố định** dù từng tiếng riêng lẻ đều đúng âm tiết — ví dụ:
    - `ngoái ra, em kiểm tra` → **`ngoài ra`**, `kiểm trà` → **`kiểm tra`**, `hệ thóng` → **`hệ thống`**
    - `sử lý` → **`xử lý`**, `xử dụng` → **`sử dụng`**, `chuẩn đoán` → **`chẩn đoán`**, `bổ xung` → **`bổ sung`**, `vô hình chung` → **`vô hình trung`**, `cập nhập` → **`cập nhật`**
  - Phát hiện **lỗi lặp từ chức năng liên tiếp** (`và và`, `của của`...) và tôn trọng ranh giới mệnh đề theo dấu câu (`, . ! ? ; :`).
- **Kiểm tra âm tiết, luật chính tả & lỗi gõ Telex/VNI**:
  - Luật phụ âm đầu `c/k`, `g/gh`, `ng/ngh`, `gi`, `qu`.
  - Luật thanh điệu cho âm cuối tắc (`p, t, c, ch` chỉ đi với thanh sắc/nặng).
  - Vị trí đặt dấu thanh theo **Kiểu mới** (`hoà, khoẻ, thuý`) hoặc **Kiểu cũ** (`hòa, khỏe, thúy`).
  - Khôi phục lỗi dính phím **Telex / VNI** (`tieengs` → `tiếng`, `vieetj` → `việt`, `nguoiwf` → `người`, `ban5` → `bạn`, `tieng61` → `tiếng`).
- **Giao diện trực quan giống Grammarly**:
  - Gạch chân **đỏ**: Sai chính tả / luật phụ âm / thanh điệu.
  - Gạch chân **vàng cam**: Sai vị trí dấu thanh / lỗi gõ Telex-VNI.
  - Gạch chân **xanh dương**: Lỗi ngữ cảnh câu / cụm từ / lặp từ.
  - Thay thế 1-click, **Bỏ qua**, hoặc **+ Từ điển** cá nhân (đồng bộ qua `chrome.storage.sync`).
- **Bảo mật & Quyền riêng tư tối đa**:
  - 100% xử lý cục bộ, không gửi dữ liệu người dùng ra máy chủ bên ngoài.
  - Tự động bỏ qua ô mật khẩu, OTP, số thẻ tín dụng, API key (`autocomplete`, `type`, `name`, `spellcheck="false"`, `data-vietcheck="off"`).
  - Giao diện cô lập trong **closed Shadow DOM**, không khai báo `web_accessible_resources` (chống fingerprinting), loại bỏ hoàn toàn `innerHTML` (chống DOM XSS), xác thực sender/payload và giới hạn tài nguyên chống DoS.

## Cài đặt vào Chrome (Load Unpacked)

1. Mở Chrome và truy cập: `chrome://extensions/`
2. Bật **Developer mode** (góc trên bên phải).
3. Bấm **Load unpacked** và chọn thư mục:
   ```
   /Users/ducbao/Documents/Tool/extensions/extension/dist
   ```
4. Mở trang thử nghiệm `test-page.html` (hoặc bất kỳ trang web nào có ô nhập liệu) để trải nghiệm ngay.
   *(Nếu đã cài bản cũ trước đó, chỉ cần nhấn nút **Reload** ↻ trên thẻ VietCheck trong `chrome://extensions/`.)*

## Tài liệu chi tiết

- [Kiến trúc hệ thống (docs/ARCHITECTURE.md)](docs/ARCHITECTURE.md)
- [Mô hình mối đe dọa & Bảo mật (docs/SECURITY.md)](docs/SECURITY.md)

## Lệnh phát triển & Build

```bash
# 1. Chạy toàn bộ unit test lõi Rust
PATH="/opt/homebrew/opt/rustup/bin:$PATH" cargo test --manifest-path rust-core/Cargo.toml

# 2. Biên dịch Rust -> WebAssembly (có tối ưu wasm-opt)
PATH="/opt/homebrew/opt/rustup/bin:$PATH" npm run build:wasm --prefix extension

# 3. Kiểm tra kiểu TypeScript & đóng gói Extension vào extension/dist/
npm run typecheck --prefix extension
npm run build:ext --prefix extension
```
