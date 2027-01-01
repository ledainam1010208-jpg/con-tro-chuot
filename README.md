# Con trỏ chuột

Con vật 3D chạy theo con trỏ chuột trên toàn màn hình, có bản Windows 10/11 x64 và bản MacBook: mèo đen, mèo cam, mèo tam thể, chó hoặc thỏ.

![Cửa sổ Con Trỏ Chuột: các con vật ngồi trên nền gạch bông](so-sanh/giao-dien.png)

**Tải về:** [bộ cài Windows](Windows/Cai-dat-Con-Tro-Chuot.exe) | [bản MacBook](MacBook/ConTroChuot-MacBook.zip) ([hướng dẫn cài trên Mac](MacBook/HUONG-DAN.txt))

| Thư mục | Nội dung |
|---|---|
| `Windows` | `Cai-dat-Con-Tro-Chuot.exe` để cài vào máy, hoặc `ConTroChuot.exe` để chạy thẳng không cần cài |
| `MacBook` | `ConTroChuot-MacBook.zip` cho chip Apple và Intel, cùng `HUONG-DAN.txt` |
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

Đã chạy thử trên máy Mac của GitHub: chip M1 với macOS 15 và 26, chip Intel với macOS 15. Chưa thử cuộn bằng trackpad thật và nhiều màn hình.

1. [Tải gói cài](https://github.com/ledainam1010208-jpg/con-tro-chuot/raw/main/MacBook/ConTroChuot-MacBook.zip) vào mục Downloads rồi nhấp đúp để giải nén.
2. Mở Terminal, dán dòng sau rồi nhấn Return:

       bash ~/Downloads/ConTroChuot-MacBook/cai-dat.sh

3. Cửa sổ Con Trỏ Chuột tự hiện khi cài xong. Những lần sau, mở **ConTroChuot** trong thư mục Applications.

**Đã đóng cửa sổ?** Nhấp biểu tượng con vật trên thanh menu, góc phải trên màn hình, chọn **Mở bảng điều khiển**. Muốn tắt hẳn, chọn **Thoát hẳn**.

Chi tiết hơn trong [HUONG-DAN.txt](MacBook/HUONG-DAN.txt).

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

## Khôi phục con trỏ (Windows)

Con trỏ gốc tự trở lại khi tạm dừng, thoát, hoặc ứng dụng bị tắt đột ngột (có một tiến trình `ConTroChuot.exe` thứ hai chỉ để canh việc này). Nếu cả hai tiến trình cùng bị tắt và chấm đen còn lại, chạy:

    Windows\ConTroChuot.exe --restore

Đăng xuất rồi đăng nhập lại cũng đưa con trỏ về như cũ. Ứng dụng không sửa bộ con trỏ trong Registry; nó chỉ ghi mục tự chạy (nếu bạn bật) và mục gỡ cài đặt.

## Gỡ bỏ

Windows: vào Settings, Apps, Installed apps, tìm Con Trỏ Chuột rồi chọn Uninstall. Nếu chỉ chạy thẳng không cài: tắt Tự chạy khi mở máy, chọn Thoát hẳn, rồi xóa tệp và `%APPDATA%\MeoConTro`.

Mac: tắt Tự chạy khi mở máy, chọn Thoát hẳn, rồi kéo ConTroChuot trong Applications vào Thùng rác.

## Build

Windows: cần Visual Studio 2022 và bộ tham chiếu .NET Framework 4.8. Trong PowerShell, tại thư mục `ma-nguon`:

    $msbuild = "C:\Program Files\Microsoft Visual Studio\2022\Community\MSBuild\Current\Bin\MSBuild.exe"
    & $msbuild ConTroChuot.csproj /p:Configuration=Release /p:Platform=x64
    & $msbuild setup\CaiDat.csproj /p:Configuration=Release /p:Platform=x64

MacBook: viết bằng Rust, chỉ dùng hàm có sẵn của macOS. Build được ngay trên Windows, không cần Xcode; cần [Rust](https://rustup.rs) và Python có Pillow. Tại thư mục `ma-nguon\mac`:

    rustup target add aarch64-apple-darwin x86_64-apple-darwin
    cargo build --release --target aarch64-apple-darwin --target x86_64-apple-darwin
    python dong-goi.py target ConTroChuot-MacBook.zip

Nếu thêm hàm hệ thống mới mà cargo báo `undefined symbol`, ghi tên hàm đó vào tệp `.tbd` tương ứng trong `mac\sdk`.

Phần lõi của bản Mac là bản dịch từng dòng của mã C#. Khi sửa dáng, hành vi hay màu lông bên C#, sửa cả bên Rust rồi đối chiếu từng điểm ảnh (trên Windows, cần thêm .NET 10 SDK), tại thư mục `ma-nguon`:

    dotnet run -c Release --project so-khop -- mac\src\chuan.txt
    cd mac
    cargo test

## Lệnh phụ (Windows)

    ConTroChuot.exe --preview              cửa sổ thử, không đổi con trỏ hệ thống
    ConTroChuot.exe --sheet anh.png [toi] [den|cam|tam-the|cho|tho]
                                         xuất bảng 25 tư thế, thêm "toi" để có nền tối
    ConTroChuot.exe --selftest kq.txt      tự kiểm tra (khoảng 2 phút), ghi kết quả ra tệp

Thông số cảm giác (kích thước, tốc độ, nhịp vỗ, vòng lăn, chiều lăn, thời gian dấu chân, thời gian đổi con) nằm trong `ma-nguon\src\Config.cs`, màu lông và hoa văn trong `Skins.cs`, dáng từng loài trong `Rig.cs`; bản Mac có các tệp cùng tên trong `mac\src`. Giao diện bản Windows nằm trong `ControlWindow.xaml` và `Theme.xaml`, bản Mac trong `mac\src\mac\panel.rs`. Hai bản dùng chung phông chữ và tiếng kêu. Phông chữ Be Vietnam Pro dùng theo giấy phép OFL, xem `ma-nguon\fonts\OFL.txt`. Tiếng kêu là bản ghi CC0 từ freesound.org, nguồn từng tiếng trong `ma-nguon\tieng\NGUON.txt`.

## Giới hạn (Windows)

- Con vật không hiện trên màn hình UAC, màn hình khóa, trò chơi toàn màn hình độc quyền. Menu Start có thể nằm trên con vật.
- Chỉ mũi tên và bàn tay thành chấm. Con trỏ đổi cỡ, chờ và con trỏ riêng của ứng dụng được giữ nguyên.
- Chưa kiểm tra: nhiều màn hình, DPI 100%/150% thật, chuột đã đảo nút, touchpad của hãng khác không theo chuẩn precision touchpad.
