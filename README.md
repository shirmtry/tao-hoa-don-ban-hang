# 🧾 Tạo Hóa Đơn Bán Hàng
**Hóa đơn nhìn gọn gàng, chuyên nghiệp — thêm món, tính tổng tự động, bấm in là xong.**

_Lập hóa đơn bán lẻ và in trực tiếp từ trình duyệt, không cần phần mềm kế toán._

![Rust](https://img.shields.io/badge/Rust-WebAssembly-1d4e3e?style=for-the-badge&logo=rust)
![Privacy](https://img.shields.io/badge/Privacy-100%25%20Client--Side-1d4e3e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge)

## 💡 Tại sao lại làm tool này?

Khách mua nhiều món, tính nhẩm dễ **sót món, sai tổng**. Một tờ hóa đơn rõ ràng giúp cả bạn và khách đều yên tâm.

Dùng cho shop nhỏ, quán ăn, bán online — không cần đăng ký, không cần mạng.

## ✨ Tính năng nổi bật

* ➕ **Thêm bao nhiêu món cũng được**: Mỗi dòng gồm tên hàng, số lượng, đơn giá; thành tiền tự tính.
* 🧮 **Tổng tiền tự động**: Cộng đúng đến từng đồng, không sợ sai.
* 🖨️ **In hóa đơn**: Bản in chỉ gồm hóa đơn, gọn trên một trang giấy.
* ⬇️ **Tải CSV**: Xuất danh sách món để mở bằng Excel hoặc Google Sheets.
* 🔒 **Riêng tư 100%**: Mọi thứ xử lý ngay trên máy bạn. Không có server, không lưu dữ liệu của bạn đi đâu cả.

## 🚀 Chạy nhanh trên máy

Cài Rust stable bằng rustup. Chạy hai lệnh sau một lần để cài đích WebAssembly và Trunk.

```shell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

```shell
git clone https://github.com/shirmtry/tao-hoa-don-ban-hang.git
cd tao-hoa-don-ban-hang
cargo test --locked
trunk serve
```

Mở http://localhost:5173. Trunk biên dịch Rust thành WebAssembly và tạo mã nạp mô-đun cho trình duyệt.

```shell
trunk build --release
```

Đưa nguyên thư mục `dist/` lên máy chủ tĩnh. Máy chủ cần trả về `application/wasm` cho tệp `.wasm`. Đường dẫn tài nguyên tương đối cho phép đặt ứng dụng trong thư mục con. Có thể dùng các lệnh npm cũ sau khi cài Trunk.

Dữ liệu cũ trong localStorage được đọc lại khi bạn dùng cùng trình duyệt, giao thức, tên miền và cổng.

## 🎮 Cách dùng

1. Nhập tên cửa hàng, SĐT, tên khách và ngày lập.
2. Thêm từng dòng hàng: tên, số lượng, đơn giá. Bấm ✕ để xóa dòng.
3. Xem trước hóa đơn và tổng cộng bên dưới.
4. Bấm In hóa đơn hoặc Tải CSV nếu cần lưu.

## ☕ Donate / Ủng hộ tác giả

Nếu thấy tool giúp bạn tiết kiệm thời gian, mời tác giả ly cà phê nha **hẹ hẹ**!

| Ngân hàng | Số tài khoản |
| --- | --- |
| **MB Bank** | `0374756847` |

Made with ❤️ & Rust · **Tạo Hóa Đơn Bán Hàng**
