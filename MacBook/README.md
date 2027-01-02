# Cài Con Trỏ Chuột trên MacBook

Bốn bước là con vật chạy theo con trỏ trên mọi cửa sổ. Chưa dùng Terminal bao giờ cũng làm được.

**[Tải bản cho MacBook](https://github.com/ledainam1010208-jpg/con-tro-chuot/raw/main/MacBook/ConTroChuot-MacBook.zip)** (bản 3.1.0, nặng 1,8 MB)

Cần macOS 12 trở lên, chạy được cả chip Apple lẫn chip Intel. Muốn xem máy đang dùng bản nào, bấm quả táo ở góc trái trên rồi chọn **About This Mac** (Giới thiệu về máy Mac này).

[Cài đặt](#cài-đặt) | [Cửa sổ](#cửa-sổ-con-trỏ-chuột) | [Mở lại](#đóng-cửa-sổ-thì-con-vật-vẫn-chạy) | [Bấm và cuộn](#bấm-cuộn-để-yên-thì-sao) | [Cập nhật, gỡ bỏ](#cập-nhật-và-gỡ-bỏ) | [Trục trặc](#khi-gặp-trục-trặc) | [Lệnh làm gì](#lệnh-cài-làm-những-gì)

## Cài đặt

### Bước 1: Tải tệp về

<img src="../so-sanh/mac-buoc-1.png" width="400" alt="Tệp zip rơi từ trình duyệt xuống thư mục Downloads">

Bấm dòng **Tải bản cho MacBook** ở trên. Nếu Safari hỏi có cho tải từ github.com không, chọn **Allow** (Cho phép). Tệp nằm trong mục **Downloads** (Tải về).

### Bước 2: Giải nén

<img src="../so-sanh/mac-buoc-2.png" width="400" alt="Nhấp đúp tệp zip để có thư mục ConTroChuot-MacBook">

Mở Finder, vào Downloads. Safari thường tự giải nén sẵn: nếu đã thấy thư mục **ConTroChuot-MacBook** thì sang bước 3. Nếu chỉ thấy tệp **.zip**, nhấp đúp vào nó để có thư mục đó.

Đừng mở ứng dụng nằm bên trong thư mục. macOS sẽ báo nó bị hỏng như hình dưới, dù tệp không hỏng: ứng dụng chưa đăng ký với Apple nên phải cài bằng lệnh ở bước 4. Lỡ mở thì chọn **Cancel** (Hủy).

<img src="../so-sanh/mac-bao-hong.png" width="262" alt="Hộp thoại của macOS ghi “ConTroChuot” is damaged and can’t be opened, với hai nút Move to Trash và Cancel">

### Bước 3: Mở Terminal

<img src="../so-sanh/mac-buoc-3.png" width="400" alt="Nhấn Command và dấu cách, gõ Terminal vào ô tìm kiếm">

Nhấn phím **Command** và **dấu cách** cùng lúc, gõ **Terminal** rồi nhấn **Return**. Cửa sổ chữ vừa hiện ra là nơi dán lệnh.

### Bước 4: Dán lệnh cài vào Terminal

Chép dòng này bằng nút ở góc phải khung:

    bash ~/Downloads/ConTroChuot-MacBook/cai-dat.sh

Bấm vào cửa sổ Terminal, nhấn **Command V** rồi nhấn **Return**. Vài giây sau Terminal báo **Xong** và cửa sổ Con Trỏ Chuột tự mở. Lệnh tự chọn đúng bản cho chip của máy, nên bạn không phải chọn gì.

**Nếu máy chặn lúc dán**, với dòng *Possible malware, Paste blocked* (Có thể là phần mềm độc hại, đã chặn tác vụ dán): chọn **Paste Anyway** (Vẫn dán). Từ macOS 26.4, máy cảnh báo như vậy khi người ít dùng Terminal dán lệnh, để chống lừa đảo ([Apple giải thích](https://support.apple.com/vi-vn/127377)). Lệnh ở đây chỉ chạy tệp cài bạn vừa tải từ GitHub. Gặp lệnh lạ ở nơi khác thì đừng làm vậy. Còn nếu máy ghi *Malware Detected* (Đã phát hiện phần mềm độc hại) thì dừng lại, đừng dán, và báo ở [mục Issues](https://github.com/ledainam1010208-jpg/con-tro-chuot/issues).

**Nếu Terminal xin vào mục Downloads**: chọn **Allow** (Cho phép). Tệp cài nằm trong đó, không cho phép thì Terminal không đọc được.

## Cửa sổ Con Trỏ Chuột

Cửa sổ này dùng để chọn con vật và chỉnh mọi thứ. Đổi là có tác dụng ngay, không cần lưu.

![Cửa sổ Con Trỏ Chuột trên MacBook: hàng năm con vật và khẩu súng, bên dưới là thanh kích thước và bốn công tắc](../so-sanh/giao-dien-mac.png)

| Mục | Để làm gì |
|---|---|
| Hàng con vật | Bấm con nào thì con đó ra ngoài chạy theo chuột, các con còn lại ngồi nhà. Ô cuối là Khẩu súng |
| Kích thước | Kéo từ 75% đến 200% |
| Để lại dấu chân khi chạy | Con vật để lại dấu chân, khẩu súng để lại lỗ đạn |
| Kêu khi bấm chuột | Mỗi lần bấm là một tiếng kêu hoặc tiếng nổ. Cần yên lặng thì tắt |
| Đổi con trỏ thành chấm đen | Còn thử nghiệm trên Mac: chấm có thể trễ một chút, mũi tên có thể vẫn hiện khi chuột nằm trên Dock |
| Tự chạy khi mở máy | Bật máy là có con vật. macOS có thể báo Background Items Added, đó chính là ứng dụng này |
| Tạm dừng, Thoát hẳn | Tạm dừng thì con vật nghỉ, bấm Tiếp tục là ra lại. Thoát hẳn là tắt ứng dụng |

## Đóng cửa sổ thì con vật vẫn chạy

Nút đỏ hoặc Command W chỉ đóng cửa sổ. Ứng dụng không nằm ở Dock mà nằm trên thanh menu, góc phải trên màn hình, với hình con vật bạn đang chọn.

<img src="../so-sanh/mac-menu.png" width="384" alt="Menu của Con Trỏ Chuột trên thanh menu macOS, đang chọn Con vật rồi Khẩu súng">

Bấm vào hình đó rồi chọn **Mở bảng điều khiển** để mở lại cửa sổ. Đổi con vật hay kích thước ngay trong menu cũng được.

Không thấy hình con vật? Máy có tai thỏ có thể che mất khi thanh menu đông biểu tượng. Mở **ConTroChuot** trong Applications (Ứng dụng) là cửa sổ hiện lại.

## Bấm, cuộn, để yên thì sao

| Bạn làm | Con vật | Khẩu súng |
|---|---|---|
| Di chuột | Đi hoặc chạy theo, xoay người theo hướng chuột | Bay theo, nòng luôn chĩa vào con trỏ |
| Bấm | Kêu một tiếng và vỗ một cái | Bắn một phát |
| Giữ nút | Vỗ liên tục, nhanh dần | Chỉ bắn một phát |
| Cuộn | Cuộn tròn người và lăn | Xoay vòng |
| Để yên nửa giây | Ngồi xuống, chớp mắt, động đuôi | Nghỉ, nòng hơi ngẩng lên |
| Để yên thêm 5 giây | Đùa với con trỏ hoặc chơi cuộn len, bóng tennis, cà rốt | Tự múa súng |
| Vào ô gõ chữ | Mờ đi, ra khỏi ô thì hiện lại | Cũng mờ đi |

## Cập nhật và gỡ bỏ

**Lên bản mới**

1. Trong Downloads, bỏ thư mục **ConTroChuot-MacBook** cũ vào Thùng rác.
2. Làm lại bốn bước ở trên.

Nhớ bỏ thư mục cũ trước. Nếu không, thư mục mới sẽ tên là ConTroChuot-MacBook 2 và lệnh lại cài bản cũ. Con vật, kích thước và các công tắc bạn đã chọn được giữ nguyên.

**Gỡ khỏi máy**

1. Tắt công tắc **Tự chạy khi mở máy**.
2. Bấm **Thoát hẳn**.
3. Mở Applications, kéo **ConTroChuot** vào Thùng rác.

Muốn xóa cả lựa chọn đã lưu: trong Finder nhấn Command Shift G, dán `~/Library/Application Support`, rồi bỏ thư mục ConTroChuot vào Thùng rác.

## Khi gặp trục trặc

| Bạn thấy | Làm thế này |
|---|---|
| Bấm tải mà chỉ ra dòng chữ **The service is temporarily unable to handle this request** | GitHub đang bận. Quay lại trang này, đợi một phút rồi bấm tải lần nữa |
| Terminal báo **No such file or directory** | Thư mục không nằm trong Downloads, hoặc mang tên khác như ConTroChuot-MacBook 2. Gõ `bash` và một dấu cách, kéo tệp **cai-dat.sh** từ Finder thả vào cửa sổ Terminal, rồi nhấn Return |
| Terminal báo **Operation not permitted** | Terminal chưa được vào Downloads. Mở System Settings (Cài đặt hệ thống), vào Privacy & Security (Quyền riêng tư & Bảo mật), Files & Folders (Tệp & Thư mục), bật Downloads cho Terminal rồi chạy lại lệnh |
| macOS báo ứng dụng **is damaged** (bị hỏng) | Bạn đang mở bản nằm trong thư mục tải về. Chọn Cancel (Hủy), cài bằng lệnh ở bước 4, rồi mở ConTroChuot trong Applications |
| Terminal báo **Cần macOS 12 trở lên** | Máy đang dùng macOS cũ hơn. Cập nhật macOS rồi cài lại |
| Terminal báo **Thiếu tệp** | Giải nén chưa đủ. Bỏ thư mục đó vào Thùng rác rồi nhấp đúp lại tệp .zip |
| Con vật biến mất | Khi chuột ở trong ô gõ chữ, con vật mờ đi. Đưa chuột ra ngoài mà vẫn không thấy thì mở cửa sổ; nếu nút ở góc phải ghi Tiếp tục, bấm vào đó |
| Không nghe tiếng | Xem công tắc Kêu khi bấm chuột và âm lượng của máy |
| Vẫn chưa được | Trong Finder nhấn Command Shift G, dán `~/Library/Logs/ConTroChuot.log`, rồi gửi tệp đó kèm mô tả lỗi ở [mục Issues](https://github.com/ledainam1010208-jpg/con-tro-chuot/issues). Mục này ai cũng xem được |

## Lệnh cài làm những gì

**cai-dat.sh** là tệp chữ, mở bằng TextEdit là đọc được. Nó làm năm việc:

1. Kiểm tra macOS và chọn bản đúng với chip của máy.
2. Tắt ConTroChuot nếu đang chạy.
3. Chép ứng dụng vào Applications, thay bản cũ nếu có. Tài khoản không được ghi vào đó thì chép vào thư mục Applications của riêng bạn.
4. Bỏ dấu “tải từ Internet” của riêng ứng dụng này và ký lại ngay trên máy bạn, vì ứng dụng chưa đăng ký với Apple.
5. Mở ứng dụng lên.

**Ứng dụng biết gì về bạn.** Nó chỉ xem vị trí và hình dạng con trỏ, lần bấm và lần cuộn. Nó không đọc bàn phím, không dùng mạng và không cần bạn cấp quyền gì.

**Đã thử trên máy nào.** Bản 3.1.0 đã chạy thử trên máy Mac chip Apple với macOS 15, 26 và 27, và máy chip Intel với macOS 15. Bốn bước cài ở trên cũng đã được làm thử đúng theo trang này trên cả ba bản macOS đó. Chưa thử với macOS 12 đến 14, cuộn bằng trackpad thật và nhiều màn hình.

Mã nguồn và bản Windows ở [trang chính](../README.md).
