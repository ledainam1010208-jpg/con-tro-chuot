//! Trung tâm ứng dụng trên Windows: giữ lựa chọn, điều khiển con vật, biểu tượng cạnh đồng hồ và cửa sổ điều khiển.

use super::cursors::{self, Cursors};
use super::overlay::Overlay;
use super::panel::Panel;
use super::{installer, setup, wide, ICON};
use crate::choices::{Choices, SIZES};
use crate::skins::{self, Who};
use std::cell::Cell;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicPtr, Ordering::Relaxed};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Controls::{LoadIconMetric, LIM_SMALL};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const NAME: &str = "Con Trỏ Chuột";
const MUTEX: &str = "MeoConTro.SingleInstance";

/// DPI hoặc bộ con trỏ hệ thống vừa đổi, cần tạo lại chấm.
pub const WM_CURSOR_STALE: u32 = WM_APP + 2;
const WM_TRAY: u32 = WM_APP + 3;
const WM_OPEN: u32 = WM_APP + 4;
const WM_LEAVE: u32 = WM_APP + 5;
const GUARD_TIMER: usize = 1;
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;

/// Nhãn số của từng lựa chọn trong menu và cửa sổ điều khiển.
pub mod tag {
    pub const PAUSE: u16 = 101;
    pub const DOT: u16 = 102;
    pub const PRINTS: u16 = 103;
    pub const QUIT: u16 = 104;
    pub const STARTUP: u16 = 105;
    pub const OPEN: u16 = 106;
    pub const SOUND: u16 = 107;
    pub const SKIN: u16 = 200;
    pub const SIZE: u16 = 1000;
}

pub struct App {
    window: HWND, // ẩn, nhận thông báo chung của ứng dụng
    pub overlay: Overlay,
    panel: Panel,
    cursors: Cursors,
    restore_message: u32,
    taskbar_message: u32,

    pub skin: Cell<Who>,
    pub size: Cell<i32>,
    pub prints: Cell<bool>,
    pub sound: Cell<bool>,
    pub dot: Cell<bool>,
    pub paused: Cell<bool>,
    /// Lời giải thích khi một lựa chọn không áp dụng được; None khi mọi thứ ổn.
    pub problem: Cell<Option<&'static str>>,
}

static APP: AtomicPtr<App> = AtomicPtr::new(null_mut());

/// Chỉ gọi từ luồng chính, sau khi start() đã dựng xong.
pub fn app() -> &'static App {
    unsafe { &*APP.load(Relaxed) }
}

fn message(name: &str) -> u32 {
    unsafe { RegisterWindowMessageW(wide(name).as_ptr()) }
}

fn ask(text: &str, buttons: u32) -> i32 {
    unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide(NAME).as_ptr(), buttons) }
}

pub fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["--guard", pid, ready] => return pid.parse().map_or(1, |pid| cursors::guard(pid, ready)),
        ["--restore"] => {
            // Báo bản đang chạy chuyển sang giữ con trỏ gốc, rồi nạp lại bộ con trỏ của người dùng.
            unsafe { PostMessageW(HWND_BROADCAST, message("MeoConTro.Restore"), 0, 0) };
            return !cursors::reload() as i32;
        }
        ["--go", ref rest @ ..] => {
            let quiet = rest.contains(&"--im");
            if !quiet && ask("Gỡ Con Trỏ Chuột khỏi máy này?\n\nCon trỏ của bạn trở lại như cũ, các lựa chọn đã lưu cũng bị xóa.", MB_OKCANCEL) != IDOK {
                return 1;
            }
            return match installer::uninstall() {
                Ok(()) => 0,
                Err(e) => {
                    if !quiet {
                        ask(&format!("Chưa gỡ được: {e}"), MB_ICONWARNING);
                    }
                    1
                }
            };
        }
        _ => {}
    }
    if let Some(app) = installer::payload() {
        return setup::run(app);
    }
    unsafe {
        let one = CreateMutexW(null(), 0, wide(MUTEX).as_ptr());
        let taken = WaitForSingleObject(one, 0);
        if taken != WAIT_OBJECT_0 && taken != WAIT_ABANDONED {
            return !installer::signal(installer::OPEN_SIGNAL) as i32; // đang chạy rồi: mở cửa sổ của nó
        }
        std::panic::set_hook(Box::new(|e| {
            cursors::reload(); // hỏng giữa chừng thì con trỏ vẫn phải trở lại
            let _ = std::fs::write(installer::settings_file().with_file_name("loi.txt"), format!("{e}\n"));
        }));
        start(!args.contains(&"--an"));
        ReleaseMutex(one);
    }
    0
}

/// Vòng thông báo. dialog: cửa sổ cần đi phím Tab; after: việc làm sau mỗi thông báo.
pub fn messages(dialog: impl Fn() -> Option<HWND>, after: impl Fn()) {
    unsafe {
        let mut m = MSG::default();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            if dialog().is_none_or(|w| IsDialogMessageW(w, &m) == 0) {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            after();
        }
    }
}

fn start(show: bool) {
    unsafe {
        let (class, instance) = (wide("ConTroChuotChinh"), GetModuleHandleW(null()));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedure), hInstance: instance, lpszClassName: class.as_ptr(), ..Default::default() });
        let window = CreateWindowExW(0, class.as_ptr(), wide(NAME).as_ptr(), WS_OVERLAPPED, 0, 0, 0, 0, null_mut(), null_mut(), instance, null());

        let c = std::fs::read_to_string(installer::settings_file()).map_or_else(|_| Choices::default(), |t| Choices::parse(&t));
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_millis() as i32);
        let a: &'static App = Box::leak(Box::new(App {
            window, overlay: Overlay::new(seed, c.skin, c.size as f64 / 100.0), panel: Panel::default(), cursors: Cursors::default(), restore_message: message("MeoConTro.Restore"), taskbar_message: message("TaskbarCreated"),
            skin: Cell::new(c.skin), size: Cell::new(c.size), prints: Cell::new(c.prints), sound: Cell::new(c.sound), dot: Cell::new(c.dot), paused: Cell::new(false), problem: Cell::new(None),
        }));
        APP.store(a as *const App as *mut App, Relaxed);

        a.tray(NIM_ADD);
        a.overlay.start();
        listen(window);
        a.apply_cursor();
        SetTimer(window, GUARD_TIMER, 3000, None);
        if installer::startup() {
            if let Ok(exe) = std::env::current_exe() {
                let _ = installer::set_startup(true, &exe); // ứng dụng có thể đã được dời chỗ
            }
        }
        if show {
            a.panel.show();
        }
        messages(|| a.panel.window(), || {});
        a.tray(NIM_DELETE);
        if a.cursors.replaced() {
            a.cursors.restore();
        }
    }
}

/// Chờ tín hiệu từ lần mở sau (mở cửa sổ) và từ bộ cài (thoát).
fn listen(window: HWND) {
    let events = [installer::OPEN_SIGNAL, installer::QUIT_SIGNAL].map(|name| unsafe { CreateEventW(null(), 0, 0, wide(name).as_ptr()) } as usize);
    let window = window as usize;
    let _ = std::thread::Builder::new().name("Chờ tín hiệu".into()).stack_size(64 * 1024).spawn(move || unsafe {
        let events = events.map(|e| e as HANDLE);
        loop {
            let which = WaitForMultipleObjects(2, events.as_ptr(), 0, INFINITE);
            if which > WAIT_OBJECT_0 + 1 {
                return;
            }
            PostMessageW(window as HWND, if which == WAIT_OBJECT_0 { WM_OPEN } else { WM_LEAVE }, 0, 0);
        }
    });
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if APP.load(Relaxed).is_null() {
        return DefWindowProcW(window, message, w, l);
    }
    let a = app();
    match message {
        WM_TRAY => match (l & 0xFFFF) as u32 {
            NIN_SELECT | NIN_KEYSELECT => a.choose(tag::OPEN),
            WM_CONTEXTMENU => a.menu((w & 0xFFFF) as i16 as i32, (w >> 16 & 0xFFFF) as i16 as i32),
            _ => {}
        },
        WM_OPEN => a.choose(tag::OPEN),
        WM_LEAVE => PostQuitMessage(0),
        WM_CURSOR_STALE => a.refresh_cursor(),
        WM_SETTINGCHANGE if w as u32 == SPI_SETCURSORS => a.refresh_cursor(),
        // Tiến trình canh bị tắt thì dựng lại hoặc trả con trỏ
        WM_TIMER if a.cursors.replaced() && !a.cursors.guard_alive() => {
            a.apply_cursor();
            a.panel.sync();
        }
        WM_ENDSESSION if w != 0 => {
            a.cursors.restore();
        }
        _ if message == a.restore_message && message != 0 => {
            a.dot.set(false);
            a.apply_cursor();
            a.store();
        }
        _ if message == a.taskbar_message && message != 0 => a.tray(NIM_ADD), // thanh tác vụ vừa khởi động lại
        _ => return DefWindowProcW(window, message, w, l),
    }
    0
}

impl App {
    pub fn post(&self, message: u32) {
        unsafe { PostMessageW(self.window, message, 0, 0) };
    }

    // ---------- Biểu tượng cạnh đồng hồ ----------

    fn tray(&self, what: NOTIFY_ICON_MESSAGE) {
        unsafe {
            let mut n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.window, uID: 1, uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP, uCallbackMessage: WM_TRAY, ..Default::default() };
            LoadIconMetric(GetModuleHandleW(null()), ICON, LIM_SMALL, &mut n.hIcon);
            for (to, c) in n.szTip.iter_mut().zip(NAME.encode_utf16()) {
                *to = c;
            }
            Shell_NotifyIconW(what, &n);
            if what == NIM_ADD {
                n.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                Shell_NotifyIconW(NIM_SETVERSION, &n);
            }
            DestroyIcon(n.hIcon);
        }
    }

    fn menu(&'static self, x: i32, y: i32) {
        unsafe {
            let (menu, animals, sizes) = (CreatePopupMenu(), CreatePopupMenu(), CreatePopupMenu());
            let add = |m: HMENU, id: u16, text: &str, on: bool| {
                AppendMenuW(m, MF_STRING | if on { MF_CHECKED } else { 0 }, id as usize, wide(text).as_ptr());
            };
            let line = || AppendMenuW(menu, MF_SEPARATOR, 0, null());
            for (i, s) in skins::ALL.iter().enumerate() {
                add(animals, tag::SKIN + i as u16, s.name, *s == *self.skin.get());
            }
            for s in SIZES {
                add(sizes, tag::SIZE + s as u16, &format!("{s}%"), s == self.size.get());
            }
            add(menu, tag::OPEN, "Mở bảng điều khiển", false);
            SetMenuDefaultItem(menu, tag::OPEN as u32, 0);
            line();
            AppendMenuW(menu, MF_POPUP, animals as usize, wide("Con vật").as_ptr());
            AppendMenuW(menu, MF_POPUP, sizes as usize, wide("Kích thước").as_ptr());
            add(menu, tag::PRINTS, "Để lại dấu chân", self.prints.get());
            add(menu, tag::SOUND, "Kêu khi bấm chuột", self.sound.get());
            add(menu, tag::DOT, "Đổi con trỏ thành chấm đen", self.dot.get());
            line();
            add(menu, tag::PAUSE, if self.paused.get() { "Tiếp tục" } else { "Tạm dừng" }, false);
            add(menu, tag::QUIT, "Thoát hẳn", false);
            SetForegroundWindow(self.window); // không có dòng này thì bấm ra ngoài menu không tự đóng
            let picked = TrackPopupMenuEx(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, x, y, self.window, null());
            PostMessageW(self.window, WM_NULL, 0, 0);
            DestroyMenu(menu);
            if picked != 0 {
                self.choose(picked as u16);
            }
        }
    }

    // ---------- Lựa chọn ----------

    /// Mọi lựa chọn từ menu và cửa sổ điều khiển đều qua đây, có tác dụng ngay.
    pub fn choose(&'static self, t: u16) {
        let flip = |c: &Cell<bool>| c.set(!c.get());
        match t {
            tag::OPEN => return self.panel.show(),
            tag::QUIT => return unsafe { PostQuitMessage(0) },
            tag::PAUSE => {
                flip(&self.paused);
                self.overlay.set_paused(self.paused.get());
                self.apply_cursor();
                return self.panel.sync();
            }
            tag::STARTUP => {
                let done = std::env::current_exe().and_then(|exe| installer::set_startup(!installer::startup(), &exe));
                self.problem.set(done.err().map(|_| "Windows không cho đổi mục tự chạy khi mở máy."));
                return self.panel.sync();
            }
            tag::DOT => flip(&self.dot),
            tag::PRINTS => flip(&self.prints),
            tag::SOUND => flip(&self.sound),
            _ if t >= tag::SIZE => {
                self.size.set((t - tag::SIZE) as i32);
                self.overlay.set_size(self.size.get() as f64 / 100.0);
            }
            _ => {
                if let Some(s) = skins::ALL.get((t as usize).wrapping_sub(tag::SKIN as usize)) {
                    self.skin.set(s);
                    self.overlay.set_skin(s);
                }
            }
        }
        if t == tag::DOT || t >= tag::SIZE {
            self.apply_cursor();
        }
        self.store();
    }

    fn store(&self) {
        let text = Choices { dot: self.dot.get(), prints: self.prints.get(), sound: self.sound.get(), size: self.size.get(), skin: self.skin.get() }.text();
        let file = installer::settings_file();
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&file, text)); // không lưu được thì lần sau dùng lựa chọn cũ
        }
        self.panel.sync();
    }

    fn refresh_cursor(&self) {
        if self.dot.get() && !self.paused.get() {
            self.apply_cursor();
            self.panel.sync();
        }
    }

    fn apply_cursor(&self) {
        self.problem.set(None);
        if self.dot.get() && !self.paused.get() {
            if let Err(why) = self.cursors.use_dot(self.overlay.height()) {
                self.dot.set(false);
                self.problem.set(Some(why));
                self.cursors.restore();
            }
        } else if self.cursors.replaced() && !self.cursors.restore() {
            self.problem.set(Some("Chưa trả được con trỏ cũ. Đăng xuất rồi đăng nhập lại Windows là được."));
        }
    }
}
