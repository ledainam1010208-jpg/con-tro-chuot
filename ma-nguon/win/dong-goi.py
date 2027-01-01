"""Đóng gói bản Windows sau khi build: ứng dụng để chạy thẳng, và bộ cài (chính ứng dụng đó, thêm một dấu ở cuối tệp).
Dùng: python dong-goi.py <tệp con-tro-chuot.exe> <thư mục ra>"""
import os, sys

app, out = sys.argv[1:3]
data = open(app, "rb").read()
for name, tail in (("ConTroChuot.exe", b""), ("Cai-dat-Con-Tro-Chuot.exe", b"<CTC-BO-CAI-3.0>")):  # dấu khớp với MARK trong src/win/installer.rs
    with open(os.path.join(out, name), "wb") as f:
        f.write(data + tail)
    print(name, round((len(data) + len(tail)) / 1e6, 2), "MB")
