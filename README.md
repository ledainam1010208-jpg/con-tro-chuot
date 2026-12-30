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

## Chạy trên MacBook

Xem `MacBook\HUONG-DAN.txt`. Bản này chưa được chạy thử trên máy Mac thật.

## Dùng trên Windows

Mở `Windows\Cai-dat-Con-Tro-Chuot.exe` rồi chọn Cài đặt. Bộ cài tạo lối tắt ở Start Menu và Desktop, chỉ cài cho tài khoản của bạn, không cần quyền quản trị. Nếu chỉ muốn dùng thử, mở thẳng `Windows\ConTroChuot.exe`.

Trong cửa sổ Con Trỏ Chuột, chọn con vật nào thì con đó ra ngoài chạy theo chuột, các con còn lại ngồi nhà. Ở dưới là kích thước và ba công tắc:

- **Để lại dấu chân khi chạy**
- **Đổi con trỏ thành chấm đen**: mũi tên và bàn tay thành một chấm như trong video, điểm bấm ở giữa chấm. Tắt đi là con trỏ cũ trở lại.
- **Tự chạy khi mở máy**: khởi động cùng Windows, không bật cửa sổ.

Đóng cửa sổ thì con vật vẫn chạy. Mở lại bằng cách nhấp biểu tượng mèo cạnh đồng hồ (có thể nằm trong mũi tên ^). Muốn tắt, chọn Thoát hẳn.

| Bạn làm | Con vật làm |
|---|---|
| Di chuột | Đi hoặc chạy, xoay người theo hướng chuột |
| Dừng 0,5 giây | Ngồi xuống, chớp mắt, động đuôi |
| Bấm / giữ nút chính | Vỗ một nhịp / vỗ liên tục, nhanh dần |
| Kéo | Chạy theo |
| Cuộn xuống / lên | Lộn tới / lộn lùi |
| Vào ô nhập chữ | Mờ đi, hiện lại khi rời ô |

Khi đi và chạy, bàn chân chạm đất để lại dấu mờ dần trong khoảng 1 giây. Khi chọn con khác, con cũ cuộn tròn, xoay một vòng rồi biến thành con mới.

Riêng chó vẫy đuôi khi đi và khi ngồi; thỏ di chuyển bằng cách nhảy, thỉnh thoảng giật tai.

![Năm con vật ở các tư thế](so-sanh/cac-con-vat.png)

![Dấu chân và hiệu ứng đổi con](so-sanh/hieu-ung.png)

## Khôi phục con trỏ

Con trỏ gốc tự trở lại khi tạm dừng, thoát, hoặc ứng dụng bị tắt đột ngột (có một tiến trình `ConTroChuot.exe` thứ hai chỉ để canh việc này). Nếu cả hai tiến trình cùng bị tắt và chấm đen còn lại, chạy:

    Windows\ConTroChuot.exe --restore

Đăng xuất rồi đăng nhập lại cũng đưa con trỏ về như cũ. Ứng dụng không sửa bộ con trỏ trong Registry; nó chỉ ghi mục tự chạy (nếu bạn bật) và mục gỡ cài đặt.

## Gỡ bỏ

Vào Settings, Apps, Installed apps, tìm Con Trỏ Chuột rồi chọn Uninstall. Nếu chỉ chạy thẳng không cài: tắt Tự chạy khi mở máy, chọn Thoát hẳn, rồi xóa tệp và `%APPDATA%\MeoConTro`.

## Build

Windows: cần Visual Studio 2022 và bộ tham chiếu .NET Framework 4.8. Trong PowerShell, tại thư mục `ma-nguon`:

    $msbuild = "C:\Program Files\Microsoft Visual Studio\2022\Community\MSBuild\Current\Bin\MSBuild.exe"
    & $msbuild ConTroChuot.csproj /p:Configuration=Release /p:Platform=x64
    & $msbuild setup\CaiDat.csproj /p:Configuration=Release /p:Platform=x64

MacBook: cần .NET 10 SDK và Python có Pillow, build được ngay trên Windows, tại thư mục `ma-nguon\mac`:

    dotnet publish -c Release -r osx-arm64 -o pub\osx-arm64
    dotnet publish -c Release -r osx-x64 -o pub\osx-x64
    python dong-goi.py pub ConTroChuot-MacBook.zip icon.png

## Lệnh phụ (Windows)

    ConTroChuot.exe --preview              cửa sổ thử, không đổi con trỏ hệ thống
    ConTroChuot.exe --sheet anh.png [toi] [den|cam|tam-the|cho|tho]
                                         xuất bảng 25 tư thế, thêm "toi" để có nền tối
    ConTroChuot.exe --selftest kq.txt      tự kiểm tra (khoảng 2 phút), ghi kết quả ra tệp

Thông số cảm giác (kích thước, tốc độ, nhịp vỗ, vòng lăn, chiều lăn, thời gian dấu chân, thời gian đổi con) nằm trong `ma-nguon\src\Config.cs`. Màu lông và hoa văn nằm trong `Skins.cs`, dáng từng loài trong `Rig.cs`. Hai bản dùng chung các tệp này. Giao diện nằm trong `ControlWindow.xaml` và `Theme.xaml`. Phông chữ Be Vietnam Pro dùng theo giấy phép OFL, xem `ma-nguon\fonts\OFL.txt`.

## Giới hạn (Windows)

- Con vật không hiện trên màn hình UAC, màn hình khóa, trò chơi toàn màn hình độc quyền. Menu Start có thể nằm trên con vật.
- Chỉ mũi tên và bàn tay thành chấm. Con trỏ đổi cỡ, chờ và con trỏ riêng của ứng dụng được giữ nguyên.
- Chưa kiểm tra: nhiều màn hình, DPI 100%/150% thật, cuộn bằng touchpad, chuột đã đảo nút.
