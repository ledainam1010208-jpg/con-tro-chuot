# Con trỏ chuột

Con vật 3D chạy theo con trỏ chuột trên toàn màn hình, có bản Windows 10/11 x64 và bản MacBook: mèo đen, mèo cam, mèo tam thể, chó hoặc thỏ. Ngoài các con vật còn có khẩu súng, mỗi lần bấm chuột là một phát bắn.

![Cửa sổ Con Trỏ Chuột: các con vật ngồi trên nền gạch bông](so-sanh/giao-dien.png)

**Tải về:** [bộ cài Windows](https://github.com/ledainam1010208-jpg/con-tro-chuot/raw/main/Windows/Cai-dat-Con-Tro-Chuot.exe) | [bản MacBook](https://github.com/ledainam1010208-jpg/con-tro-chuot/raw/main/MacBook/ConTroChuot-MacBook.zip) ([hướng dẫn cài trên Mac](MacBook/README.md))

Bản đang cho tải: **3.1.0** cho cả Windows và MacBook, thêm khẩu súng.

**Bản chính thức đầu tiên**, ngày 2/1/2027: Windows 3.0.0 và MacBook 3.0.1.

| Thư mục | Nội dung |
|---|---|
| `Windows` | `Cai-dat-Con-Tro-Chuot.exe` để cài vào máy, hoặc `ConTroChuot.exe` để chạy thẳng không cần cài |
| `MacBook` | `ConTroChuot-MacBook.zip` cho chip Apple và Intel, cùng [hướng dẫn có hình](MacBook/README.md). `HUONG-DAN.txt` là bản chữ, có sẵn trong gói |
| `ma-nguon` | Mã nguồn cả hai bản |
| `so-sanh` | Ảnh giao diện, các con vật và hiệu ứng |

## Cách mở ứng dụng

### Windows

**Lần đầu**

1. [Tải bộ cài](https://github.com/ledainam1010208-jpg/con-tro-chuot/raw/main/Windows/Cai-dat-Con-Tro-Chuot.exe) rồi nhấp đúp vào tệp vừa tải.
2. Nếu Windows hiện "Windows protected your PC", chọn **More info**, rồi **Run anyway**. Cảnh báo này hiện ra vì ứng dụng chưa có chữ ký số trả phí.
3. Chọn **Cài đặt**. Ứng dụng tự mở khi cài xong. Không cần quyền quản trị.

**Những lần sau**, chọn một trong hai cách:

- Nhấp đúp biểu tượng **Con Trỏ Chuột** ngoài Desktop.
- Nhấn phím `Windows`, gõ **Con Trỏ Chuột**, nhấn Enter.

Muốn ứng dụng tự mở mỗi khi bật máy, bật công tắc **Tự chạy khi mở máy** trong cửa sổ ứng dụng.

**Đã mở mà không thấy cửa sổ?** Nhấp biểu tượng mèo cạnh đồng hồ. Nếu không thấy biểu tượng, chọn mũi tên **^** ở góc phải dưới màn hình.

**Tắt hẳn:** chọn **Thoát hẳn** trong cửa sổ. Dấu X chỉ đóng cửa sổ, con vật vẫn chạy.

Chỉ muốn dùng thử, không cài: tải và mở [ConTroChuot.exe](https://github.com/ledainam1010208-jpg/con-tro-chuot/raw/main/Windows/ConTroChuot.exe).

### MacBook

Đã chạy thử trên máy Mac của GitHub: chip Apple với macOS 15, 26 và 27, chip Intel với macOS 15. Chưa thử cuộn bằng trackpad thật và nhiều màn hình.

Chưa quen dùng Terminal hoặc gặp trục trặc thì xem [hướng dẫn từng bước có hình](MacBook/README.md). Làm nhanh:

1. [Tải gói cài](https://github.com/ledainam1010208-jpg/con-tro-chuot/raw/main/MacBook/ConTroChuot-MacBook.zip) vào mục Downloads rồi nhấp đúp để giải nén.
2. Mở Terminal, dán dòng sau rồi nhấn Return:

       bash ~/Downloads/ConTroChuot-MacBook/cai-dat.sh

3. Cửa sổ Con Trỏ Chuột tự hiện khi cài xong. Những lần sau, mở **ConTroChuot** trong thư mục Applications.

**Đã đóng cửa sổ?** Nhấp biểu tượng con vật trên thanh menu, góc phải trên màn hình, chọn **Mở bảng điều khiển**. Muốn tắt hẳn, chọn **Thoát hẳn**.

![Cửa sổ Con Trỏ Chuột trên MacBook](so-sanh/giao-dien-mac.png)

## Cách dùng

Hai bản có cùng một cửa sổ. Trong cửa sổ Con Trỏ Chuột, chọn con vật nào thì con đó ra ngoài chạy theo chuột, các con còn lại ngồi nhà. Ở dưới là kích thước và bốn công tắc:

- **Để lại dấu chân khi chạy**
- **Kêu khi bấm chuột**: mỗi con một tiếng riêng, mỗi lần cao thấp hơi khác nhau. Cần yên lặng thì tắt công tắc này.
- **Đổi con trỏ thành chấm đen**: mũi tên và bàn tay thành một chấm như trong video, điểm bấm ở giữa chấm. Tắt đi là con trỏ cũ trở lại. Trên Mac, chức năng này còn thử nghiệm.
- **Tự chạy khi mở máy**: khởi động cùng máy, không bật cửa sổ.

Đóng cửa sổ thì con vật vẫn chạy. Mở lại từ biểu tượng cạnh đồng hồ trên Windows (có thể nằm trong mũi tên ^), hoặc trên thanh menu của Mac. Muốn tắt, chọn Thoát hẳn.

| Bạn làm | Con vật làm |
|---|---|
| Di chuột | Đi hoặc chạy, xoay người theo hướng chuột |
| Dừng 0,5 giây | Ngồi xuống, chớp mắt, động đuôi |
| Để yên thêm 5 giây | Tự chơi: rình và vỗ con trỏ, chạy vòng quanh nó, hoặc chơi đồ chơi. Mèo có cuộn len, chó có bóng tennis, thỏ có cà rốt |
| Bấm / giữ nút chính | Kêu một tiếng và vỗ một nhịp / vỗ liên tục, nhanh dần |
| Kéo | Chạy theo |
| Cuộn xuống / lên, bằng bánh xe hoặc hai ngón trên touchpad | Lộn tới / lộn lùi |
| Vào ô nhập chữ | Mờ đi, hiện lại khi rời ô |

Khi đi và chạy, bàn chân chạm đất để lại dấu mờ dần trong khoảng 1 giây. Khi chọn con khác, con cũ cuộn tròn, xoay một vòng rồi biến thành con mới.

Riêng chó vẫy đuôi khi đi và khi ngồi; thỏ di chuyển bằng cách nhảy, thỉnh thoảng giật tai.

![Năm con vật ở các tư thế](so-sanh/cac-con-vat.png)

![Dấu chân và hiệu ứng đổi con](so-sanh/hieu-ung.png)

![Các con vật tự chơi với đồ chơi khi để yên chuột](so-sanh/tu-choi.png)

### Khẩu súng

Có từ bản 3.1.0. Chọn **Khẩu súng** trong hàng con vật thì súng đi theo và nòng luôn chĩa vào con trỏ.

| Bạn làm | Khẩu súng làm |
|---|---|
| Bấm nút chính | Bắn một phát: nổ, giật, lóe lửa, tia đạn bay tới con trỏ, khói, và một lỗ đạn mờ dần trong khoảng 2 giây. Giữ nút cũng chỉ ra một phát |
| Cuộn | Xoay vòng quanh ngón tay |
| Để yên 5 giây | Tự múa súng |
| Vào ô nhập chữ | Mờ đi, hiện lại khi rời ô |

Tắt tiếng nổ bằng công tắc **Kêu khi bấm chuột**, tắt lỗ đạn bằng công tắc **Để lại dấu chân khi chạy**.

![Khẩu súng ngắm theo các hướng, một phát bắn từ đầu tới cuối, và lúc tự múa](so-sanh/khau-sung.png)

## Khôi phục con trỏ (Windows)

Con trỏ gốc tự trở lại khi tạm dừng, thoát, hoặc ứng dụng bị tắt đột ngột (có một tiến trình `ConTroChuot.exe` thứ hai chỉ để canh việc này). Nếu cả hai tiến trình cùng bị tắt và chấm đen còn lại, chạy:

    Windows\ConTroChuot.exe --restore

Đăng xuất rồi đăng nhập lại cũng đưa con trỏ về như cũ. Ứng dụng không sửa bộ con trỏ trong Registry; nó chỉ ghi mục tự chạy (nếu bạn bật) và mục gỡ cài đặt.

## Gỡ bỏ

Windows: vào Settings, Apps, Installed apps, tìm Con Trỏ Chuột rồi chọn Uninstall. Nếu chỉ chạy thẳng không cài: tắt Tự chạy khi mở máy, chọn Thoát hẳn, rồi xóa tệp và `%APPDATA%\MeoConTro`.

Mac: tắt Tự chạy khi mở máy, chọn Thoát hẳn, rồi kéo ConTroChuot trong Applications vào Thùng rác.

## Build

Cả hai bản viết bằng Rust, dùng chung phần lõi và chỉ gọi hàm có sẵn của hệ điều hành. Bản Windows không cần cài thêm .NET hay Visual C++.

Cần [Rust](https://rustup.rs), Python (bản Mac cần thêm Pillow), và Visual Studio Build Tools kèm Windows SDK. Tại thư mục `ma-nguon`:

    cargo build --release --target x86_64-pc-windows-msvc
    python win\dong-goi.py target\x86_64-pc-windows-msvc\release\con-tro-chuot.exe ..\Windows

Bản MacBook build được ngay trên Windows, không cần Xcode:

    rustup target add aarch64-apple-darwin x86_64-apple-darwin
    cargo build --release --target aarch64-apple-darwin --target x86_64-apple-darwin
    python mac\dong-goi.py target ..\MacBook\ConTroChuot-MacBook.zip

Nếu thêm hàm hệ thống mới của Mac mà cargo báo `undefined symbol`, ghi tên hàm đó vào tệp `.tbd` tương ứng trong `mac\sdk`.

Kiểm tra, mất khoảng 1 phút:

    cargo test --release --target x86_64-pc-windows-msvc

Một trong các kiểm tra so từng điểm ảnh với tệp chuẩn `src\chuan.txt`. Khi cố ý đổi dáng, hành vi hay màu lông, đặt `$env:GHI_CHUAN = 1` rồi chạy lại để ghi tệp chuẩn mới.

| Muốn sửa | Tệp trong `ma-nguon\src` |
|---|---|
| Kích thước, tốc độ, nhịp vỗ, vòng lăn, thời gian dấu chân và đổi con | `config.rs` |
| Màu lông, hoa văn | `skins.rs` |
| Dáng từng loài | `rig.rs` |
| Khẩu súng và hiệu ứng bắn | `gun.rs` |
| Cách cư xử: đi, ngồi, vỗ, lăn, tự chơi | `brain.rs` |
| Cửa sổ điều khiển | `win\panel.rs`, `mac\panel.rs` |
| Cửa sổ cài đặt (Windows) | `win\setup.rs` |

Phông chữ Be Vietnam Pro dùng theo giấy phép OFL, xem `ma-nguon\fonts\OFL.txt`. Tiếng kêu là bản ghi CC0 từ freesound.org, riêng tiếng súng tự tạo bằng phép tính; nguồn từng tiếng trong `ma-nguon\tieng\NGUON.txt`.

## Giới hạn (Windows)

- Con vật không hiện trên màn hình UAC, màn hình khóa, trò chơi toàn màn hình độc quyền. Menu Start có thể nằm trên con vật.
- Chỉ mũi tên và bàn tay thành chấm. Con trỏ đổi cỡ, chờ và con trỏ riêng của ứng dụng được giữ nguyên.
- Chưa kiểm tra: nhiều màn hình, DPI 100%/150% thật, chuột đã đảo nút, touchpad của hãng khác không theo chuẩn precision touchpad.
