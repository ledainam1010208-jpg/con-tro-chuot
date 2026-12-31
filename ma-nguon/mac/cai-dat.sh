#!/bin/bash
# Cài Con Trỏ Chuột vào máy Mac này. Chạy bằng Terminal:  bash cai-dat.sh
set -e
here="$(cd "$(dirname "$0")" && pwd)"

if [ "$(sw_vers -productVersion | cut -d. -f1)" -lt 12 ]; then echo "Cần macOS 12 trở lên."; exit 1; fi
# Hỏi phần cứng thay vì uname, vì Terminal có thể đang chạy qua Rosetta.
if [ "$(sysctl -in hw.optional.arm64 2>/dev/null)" = "1" ]; then chip="chip-M"; else chip="chip-Intel"; fi
if [ ! -f "$here/$chip/ConTroChuot.app/Contents/MacOS/ConTroChuot" ]; then echo "Thiếu tệp trong $here/$chip. Hãy giải nén lại tệp zip."; exit 1; fi

dest="/Applications"
if [ ! -w "$dest" ]; then dest="$HOME/Applications"; mkdir -p "$dest"; fi
app="$dest/ConTroChuot.app"

pkill -x ConTroChuot 2>/dev/null && sleep 1 || true
rm -rf "$app"
cp -R "$here/$chip/ConTroChuot.app" "$app"
chmod +x "$app/Contents/MacOS/ConTroChuot"
# Ứng dụng tự làm, không có chứng thực của Apple: bỏ dấu "tải từ Internet" rồi ký lại ngay trên máy này.
xattr -cr "$app"
codesign --force --deep --sign - "$app"
open "$app"
echo "Xong. Đã cài vào $app ($chip). Cửa sổ Con Trỏ Chuột đang mở; đóng đi thì tìm lại ở biểu tượng con vật trên thanh menu, góc phải trên màn hình."
