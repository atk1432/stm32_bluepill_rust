## 2. Quy trình đóng góp (Pull Request)

1. **Fork** repository này về tài khoản GitHub của bạn (hoặc tạo nhánh trực tiếp nếu bạn là Collaborator).
2. **Clone** repo về máy:
   ```bash
   git clone https://github.com/<ten-tai-khoan-cua-ban>/<ten-repo>.git
   cd <ten-repo>
   ```
3. **Tạo nhánh (branch) mới** từ nhánh `main` với tên ngắn gọn, rõ mục đích:
   ```bash
   git checkout -b feat/add-uart-driver
   # hoặc: fix/gpio-crh-bitmask
   ```
4. **Viết code và kiểm tra** trước khi commit:
   ```bash
   # Kiểm tra biên dịch cho STM32F103
   cargo build --release

   # Tự động format code theo chuẩn Rust
   cargo fmt

   # Kiểm tra cảnh báo code
   cargo clippy --target thumbv7m-none-eabi
   ```
5. **Commit** với tiền tố rõ ràng:
   * `feat:` thêm tính năng/driver mới (ví dụ: `feat: add UART1 blocking transmit`)
   * `fix:` sửa lỗi (ví dụ: `fix: correct GPIOC clock enable bit`)
   * `docs:` cập nhật tài liệu, README, comment
   * `refactor:` tối ưu cấu trúc code nhưng không đổi hành vi
6. **Push** nhánh lên GitHub và mở **Pull Request (PR)** gửi về nhánh `main`.
