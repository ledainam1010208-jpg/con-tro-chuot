"""Đóng gói bản macOS từ hai tệp đã publish. Dùng: python dong-goi.py <thư mục publish> <tệp zip> <icon 1024.png>"""
import io, os, plistlib, sys, time, zipfile
from PIL import Image

pub, out, icon = sys.argv[1:4]
here = os.path.dirname(os.path.abspath(__file__))
plist = plistlib.dumps({
    "CFBundleName": "Con Trỏ Chuột", "CFBundleDisplayName": "Con Trỏ Chuột", "CFBundleIdentifier": "vn.nam.controchuot",
    "CFBundleExecutable": "ConTroChuot", "CFBundleIconFile": "AppIcon", "CFBundlePackageType": "APPL", "CFBundleInfoDictionaryVersion": "6.0",
    "CFBundleShortVersionString": "2.2", "CFBundleVersion": "2.2", "ATSApplicationFontsPath": "fonts", "LSMinimumSystemVersion": "12.0",
    "LSUIElement": True, "NSHighResolutionCapable": True, "NSPrincipalClass": "NSApplication"})
icns = io.BytesIO(); Image.open(icon).convert("RGBA").resize((1024, 1024), 3).save(icns, "ICNS")

with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    def add(name, data, mode):
        i = zipfile.ZipInfo("ConTroChuot-MacBook/" + name, time.localtime()[:6])
        i.create_system = 3                      # Unix, để macOS giữ quyền chạy
        i.external_attr = (0o100000 | mode) << 16; i.compress_type = zipfile.ZIP_DEFLATED
        z.writestr(i, data)
    add("cai-dat.sh", open(os.path.join(here, "cai-dat.sh"), "rb").read().replace(b"\r\n", b"\n"), 0o755)
    add("HUONG-DAN.txt", open(os.path.join(here, "HUONG-DAN.txt"), "rb").read(), 0o644)
    for rid, chip in (("osx-arm64", "chip-M"), ("osx-x64", "chip-Intel")):
        base = chip + "/ConTroChuot.app/Contents/"
        add(base + "Info.plist", plist, 0o644)
        add(base + "PkgInfo", b"APPL????", 0o644)
        add(base + "MacOS/ConTroChuot", open(os.path.join(pub, rid, "ConTroChuot"), "rb").read(), 0o755)
        add(base + "Resources/AppIcon.icns", icns.getvalue(), 0o644)
        add(base + "Resources/nen-nha.png", open(os.path.join(here, "nen-nha.png"), "rb").read(), 0o644)
        for f in ("BeVietnamPro-Regular.ttf", "BeVietnamPro-SemiBold.ttf", "OFL.txt"):
            add(base + "Resources/fonts/" + f, open(os.path.join(here, "..", "fonts", f), "rb").read(), 0o644)
print(out, round(os.path.getsize(out) / 1e6, 1), "MB")
