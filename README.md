Cần chạy với target thumbv7em-none-eabihf

```bash
rustup target add thumbv7em-none-eabihf
cargo build --target thumbv7em-none-eabihf
cargo run --target thumbv7em-none-eabihf
```

Ngoài ra, chúng ta cũng có thể biên dịch nó cho hệ thống máy chủ bằng cách truyền thêm các tham số liên kết:

```bash
# Linux
cargo rustc -- -C link-arg=-nostartfiles
# Windows
cargo rustc -- -C link-args="/ENTRY:_start /SUBSYSTEM:console"
# macOS
cargo rustc -- -C link-args="-e __start -static -nostartfiles"
```

Phải dùng bản nightly-2023-05-15-aarch64-apple-darwin
và thư viện bootloader = "0.9.23"
