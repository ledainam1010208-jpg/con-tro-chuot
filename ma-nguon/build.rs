//! Chỉ dùng cho bản Windows: gắn biểu tượng, thông tin phiên bản và app.manifest vào tệp chạy bằng rc.exe của Windows SDK.
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=win");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let path = |name: &str| root.join("win").join(name).display().to_string().replace('\\', "\\\\");
    let script = format!(r#"#pragma code_page(65001)
1 ICON "{}"
1 24 "{}"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILEFLAGS 0
FILEOS 0x40004
FILETYPE 1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "042A04B0"
    BEGIN
      VALUE "CompanyName", "Nam"
      VALUE "FileDescription", "Con Trỏ Chuột"
      VALUE "FileVersion", "{version}"
      VALUE "ProductName", "Con Trỏ Chuột"
      VALUE "ProductVersion", "{version}"
      VALUE "OriginalFilename", "ConTroChuot.exe"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x042A, 1200
  END
END
"#, path("meo.ico"), path("app.manifest"), numbers = version.replace('.', ","));
    let (rc, res) = (out.join("app.rc"), out.join("app.res"));
    fs::write(&rc, script).unwrap();

    let kits = PathBuf::from(env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into())).join(r"Windows Kits\10\bin");
    let mut tools: Vec<PathBuf> = fs::read_dir(&kits).into_iter().flatten().flatten().map(|d| d.path().join(r"x64\rc.exe")).filter(|p| p.exists()).collect();
    tools.sort();
    let tool = tools.pop().unwrap_or_else(|| panic!("không thấy rc.exe trong {}; hãy cài Windows SDK", kits.display()));
    let done = Command::new(tool).arg("/nologo").arg("/fo").arg(&res).arg(&rc).status().unwrap();
    assert!(done.success(), "rc.exe báo lỗi");
    println!("cargo:rustc-link-arg-bins={}", res.display());
}
