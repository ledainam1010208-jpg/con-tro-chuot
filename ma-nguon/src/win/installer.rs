//! Cài và gỡ cho riêng tài khoản này, không cần quyền quản trị. Bộ cài chính là ứng dụng có gắn thêm một dấu ở cuối tệp.

use super::app::NAME;
use super::{check, guid, reg, wide, Com};
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::{env, fs, io};
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::Win32::System::Threading::{OpenEventW, SetEvent, CREATE_NO_WINDOW, EVENT_MODIFY_STATE};
use windows_sys::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs, SHGetKnownFolderPath};
use windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\ConTroChuot";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "ConTroChuot";

/// Dấu ở cuối tệp cho biết đây là bộ cài, do win/dong-goi.py gắn vào.
const MARK: &[u8; 16] = b"<CTC-BO-CAI-3.0>";

pub const OPEN_SIGNAL: &str = "ConTroChuot.Open";
pub const QUIT_SIGNAL: &str = "ConTroChuot.Quit";

// ---------- Thư mục ----------

fn variable(name: &str) -> PathBuf {
    env::var_os(name).map_or_else(env::temp_dir, PathBuf::from)
}
pub fn folder() -> PathBuf {
    variable("LOCALAPPDATA").join(r"Programs\ConTroChuot")
}
pub fn exe() -> PathBuf {
    folder().join("ConTroChuot.exe")
}
/// Lựa chọn của người dùng (giữ tên cũ để không mất cài đặt đã có).
pub fn settings_file() -> PathBuf {
    variable("APPDATA").join(r"MeoConTro\cai-dat.txt")
}

fn link(place: &GUID) -> io::Result<PathBuf> {
    let mut p: *mut u16 = null_mut();
    unsafe {
        let code = SHGetKnownFolderPath(place, 0, null_mut(), &mut p);
        if code < 0 {
            return Err(io::Error::from_raw_os_error(code));
        }
        let n = (0..).take_while(|&i| *p.add(i) != 0).count();
        let path = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
        CoTaskMemFree(p as *const c_void);
        Ok(Path::new(&path).join(format!("{NAME}.lnk")))
    }
}

// ---------- Báo hiệu giữa các tiến trình ----------

/// false nếu không có bản nào đang chạy.
pub fn signal(name: &str) -> bool {
    unsafe {
        let e = OpenEventW(EVENT_MODIFY_STATE, 0, wide(name).as_ptr());
        if e.is_null() {
            return false;
        }
        AllowSetForegroundWindow(u32::MAX); // để bản đang chạy đưa được cửa sổ của nó lên trước
        let ok = SetEvent(e) != 0;
        CloseHandle(e);
        ok
    }
}

/// Số tiến trình ConTroChuot.exe khác đang chạy, kể cả tiến trình canh con trỏ.
pub fn others() -> usize {
    unsafe {
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if all == INVALID_HANDLE_VALUE {
            return 0;
        }
        let mut p = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let (mut more, mut count) = (Process32FirstW(all, &mut p), 0);
        while more != 0 {
            let name: Vec<u16> = p.szExeFile.iter().copied().take_while(|&c| c != 0).collect();
            count += (p.th32ProcessID != std::process::id() && String::from_utf16_lossy(&name).eq_ignore_ascii_case("ConTroChuot.exe")) as usize;
            more = Process32NextW(all, &mut p);
        }
        CloseHandle(all);
        count
    }
}

/// Đóng bản đang chạy. Tiến trình canh tự trả con trỏ rồi tự thoát.
pub fn close_running() -> bool {
    signal(QUIT_SIGNAL);
    for _ in 0..60 {
        if others() == 0 {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    false
}

// ---------- Tự chạy khi mở máy: hiện và tắt được trong Task Manager ----------

pub fn startup() -> bool {
    reg::exists(RUN, RUN_NAME)
}
pub fn set_startup(on: bool, exe: &Path) -> io::Result<()> {
    if on { reg::set_text(RUN, RUN_NAME, &format!("\"{}\" --an", exe.display())) } else { reg::remove(RUN, RUN_NAME) }
}

// ---------- Cài và gỡ ----------

/// Nội dung ứng dụng nếu tệp đang chạy là bộ cài.
pub fn payload() -> Option<Vec<u8>> {
    let mut all = fs::read(env::current_exe().ok()?).ok()?;
    let at = all.len().checked_sub(MARK.len())?;
    if &all[at..] != MARK {
        return None;
    }
    all.truncate(at);
    Some(all)
}

pub fn install(app: &[u8], desktop: bool, start: bool) -> io::Result<()> {
    fs::create_dir_all(folder())?;
    fs::write(exe(), app)?;
    shortcut(&link(&FOLDERID_Programs)?)?;
    let on_desktop = link(&FOLDERID_Desktop)?;
    if desktop { shortcut(&on_desktop)? } else { missing_ok(fs::remove_file(on_desktop))? }
    set_startup(start, &exe())?;
    let path = exe().display().to_string();
    for (name, value) in [
        ("DisplayName", NAME), ("DisplayVersion", env!("CARGO_PKG_VERSION")), ("Publisher", "Nam"), ("DisplayIcon", &path), ("InstallLocation", &folder().display().to_string()),
        ("UninstallString", &format!("\"{path}\" --go")), ("QuietUninstallString", &format!("\"{path}\" --go --im")),
    ] {
        reg::set_text(UNINSTALL, name, value)?;
    }
    for (name, value) in [("NoModify", 1), ("NoRepair", 1), ("EstimatedSize", (app.len() / 1024) as u32)] {
        reg::set_dword(UNINSTALL, name, value)?;
    }
    Ok(())
}

fn missing_ok(r: io::Result<()>) -> io::Result<()> {
    match r {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

pub fn uninstall() -> io::Result<()> {
    close_running();
    set_startup(false, &exe())?;
    for place in [&FOLDERID_Programs, &FOLDERID_Desktop] {
        missing_ok(fs::remove_file(link(place)?))?;
    }
    reg::remove_key(UNINSTALL)?;
    missing_ok(fs::remove_file(settings_file()))?;
    if let Some(dir) = settings_file().parent() {
        let _ = fs::remove_dir(dir); // chỉ xóa được khi đã trống
    }
    // Tệp exe đang chạy không tự xóa được: nhờ cmd xóa đúng tệp này và thư mục (chỉ khi đã trống) sau khi thoát.
    let script = format!("/c ping -n 3 127.0.0.1 >nul & del /q \"{}\" & rmdir \"{}\"", exe().display(), folder().display());
    Command::new("cmd.exe").raw_arg(script).creation_flags(CREATE_NO_WINDOW).current_dir(env::temp_dir()).spawn()?;
    Ok(())
}

/// Lối tắt tới ứng dụng đã cài.
fn shortcut(file: &Path) -> io::Result<()> {
    const SHELL_LINK: GUID = guid(0x00021401, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
    const ISHELL_LINK: GUID = guid(0x000214F9, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
    const IPERSIST_FILE: GUID = guid(0x0000010B, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
    let text = |p: &Path| wide(&p.display().to_string());
    let make = || -> Result<(), i32> {
        unsafe { CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) };
        let l = Com::create(&SHELL_LINK, &ISHELL_LINK)?;
        check(com!(l.0, 20, (*const u16), text(&exe()).as_ptr()))?;
        check(com!(l.0, 9, (*const u16), text(&folder()).as_ptr()))?;
        check(com!(l.0, 7, (*const u16), wide("Con vật chạy theo con trỏ chuột").as_ptr()))?;
        check(com!(l.query(&IPERSIST_FILE)?.0, 6, (*const u16, i32), text(file).as_ptr(), 1))
    };
    make().map_err(io::Error::from_raw_os_error)
}
