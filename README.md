## 1. Chuẩn bị môi trường phát triển

Đảm bảo máy bạn đã cài đặt:
* **Rust toolchain** (bản stable mới nhất qua `rustup`).
* **Target ARM Cortex-M3:**
  ```bash
  rustup target add thumbv7m-none-eabi
  ```
* **Công cụ format và kiểm tra code:**
  ```bash
  rustup component add rustfmt clippy
  ```
* *(Tùy chọn)* `probe-rs` để nạp và test trực tiếp trên mạch Blue Pill qua ST-Link v2:
  ```bash
  cargo install probe-rs-tools --locked
  ```
