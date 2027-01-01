//! Con vật ngoài màn hình: một cửa sổ trong suốt nhỏ, luôn nổi, bấm xuyên, không nhận tiêu điểm, không hiện ở Alt+Tab.
//! Mỗi dấu chân cũng là một cửa sổ như vậy, tí hon; khi mờ dần chỉ đổi độ trong suốt.

use super::app::{app, WM_CURSOR_STALE};
use super::cursors::bitmap_info;
use super::speaker::Speaker;
use super::touchpad::Touchpad;
use super::wide;
use crate::brain::{Brain, Input};
use crate::config::HEIGHT_DIP;
use crate::renderer::Renderer;
use crate::rig;
use crate::skins::Who;
use crate::trail::{Trail, COUNT, LEVELS};
use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::DwmFlush;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent, WaitForSingleObject};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows_sys::Win32::UI::Input::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WM_TICK: u32 = WM_APP + 1;
const CLICK_THROUGH: u32 = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
const STAY: u32 = SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE;

/// Phần dùng chung với luồng giữ nhịp khung hình.
struct Pace {
    wake: usize,
    window: usize,
    active: AtomicBool,
    paused: AtomicBool,
    pending: AtomicBool,
}

impl Pace {
    fn wake(&self) {
        unsafe { SetEvent(self.wake as HANDLE) };
    }

    /// Nhịp theo màn hình khi có chuyển động, chậm lại còn 10 lần/giây khi con vật ngồi yên.
    fn run(&self) {
        let mut frame = Instant::now();
        loop {
            let paused = self.paused.load(Relaxed);
            if self.active.load(Relaxed) && !paused {
                let start = Instant::now();
                if unsafe { DwmFlush() } != 0 || start.elapsed() < Duration::from_millis(2) {
                    std::thread::sleep(Duration::from_millis(8)); // màn hình tắt thì DwmFlush trả về ngay
                }
                if frame.elapsed() < Duration::from_micros(9500) {
                    continue; // màn hình trên 100 Hz: vẽ cách nhịp cho nhẹ máy
                }
                frame = Instant::now();
            } else {
                unsafe { WaitForSingleObject(self.wake as HANDLE, if paused { 1000 } else { 100 }) };
            }
            if !self.paused.load(Relaxed) && !self.pending.swap(true, Relaxed) {
                unsafe { PostMessageW(self.window as HWND, WM_TICK, 0, 0) };
            }
        }
    }
}

/// Vùng nhớ ảnh dùng để đưa điểm ảnh alpha nhân sẵn lên cửa sổ trong suốt.
struct Surface {
    dc: HDC,
    dib: HBITMAP,
    bits: *mut u32,
    size: usize,
}

const PREMULTIPLIED: BLENDFUNCTION = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };

impl Surface {
    fn new() -> Surface {
        Surface { dc: unsafe { CreateCompatibleDC(null_mut()) }, dib: null_mut(), bits: null_mut(), size: 0 }
    }

    fn put(&mut self, window: HWND, pixels: &[u32], side: usize, x: f64, y: f64, alpha: u8) {
        unsafe {
            if self.size != side {
                let (info, mut bits) = (bitmap_info(side as i32, side as i32), null_mut());
                let dib = CreateDIBSection(self.dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                if dib.is_null() {
                    return;
                }
                SelectObject(self.dc, dib);
                if !self.dib.is_null() {
                    DeleteObject(self.dib);
                }
                (self.dib, self.bits, self.size) = (dib, bits as *mut u32, side);
            }
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), self.bits, side * side);
            let half = side as f64 / 2.0;
            let (at, zero) = (POINT { x: (x - half).round_ties_even() as i32, y: (y - half).round_ties_even() as i32 }, POINT::default());
            let blend = BLENDFUNCTION { SourceConstantAlpha: alpha, ..PREMULTIPLIED };
            UpdateLayeredWindow(window, null_mut(), &at, &SIZE { cx: side as i32, cy: side as i32 }, self.dc, &zero, 0, &blend, ULW_ALPHA);
        }
    }
}

/// Chỉ đổi độ trong suốt, giữ nguyên hình và vị trí.
fn fade(window: HWND, alpha: u8) {
    let blend = BLENDFUNCTION { SourceConstantAlpha: alpha, ..PREMULTIPLIED };
    unsafe { UpdateLayeredWindow(window, null_mut(), null(), null(), null_mut(), null(), 0, &blend, ULW_ALPHA) };
}

fn hide(window: HWND) {
    unsafe { SetWindowPos(window, null_mut(), 0, 0, 0, 0, STAY | SWP_NOZORDER | SWP_HIDEWINDOW) };
}

pub struct Overlay {
    window: HWND,
    pace: Arc<Pace>,
    state: RefCell<State>,
}

struct State {
    brain: Brain,
    renderer: Renderer,
    trail: Trail,
    touchpad: Touchpad,
    speaker: Speaker,
    surface: Surface,
    print_surface: Surface,
    prints: Vec<(HWND, i32)>, // cửa sổ và độ đậm đang hiện
    clock: Instant,
    last: f64,
    last_top: f64,
    shown: bool,
    down: bool,
    woken: bool,
    redraw: bool,
    clicks: i32,
    wheel: i32,
    dpi: u32,
    monitor: HMONITOR,
    size: f64,
}

/// Người thuận tay trái đổi nút chuột trong Windows.
fn swapped() -> bool {
    unsafe { GetSystemMetrics(SM_SWAPBUTTON) != 0 }
}

fn cursor() -> Option<CURSORINFO> {
    let mut c = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    (unsafe { GetCursorInfo(&mut c) } != 0).then_some(c)
}

fn dpi_of(monitor: HMONITOR) -> Option<u32> {
    let (mut x, mut y) = (0, 0);
    (unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) } == 0).then_some(x)
}

/// Tạo lớp cửa sổ và cửa sổ không viền, không nhận chuột.
fn make(class: &str, procedure: WNDPROC) -> HWND {
    unsafe {
        let (name, instance) = (wide(class), GetModuleHandleW(null()));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: procedure, hInstance: instance, lpszClassName: name.as_ptr(), ..Default::default() });
        CreateWindowExW(CLICK_THROUGH, name.as_ptr(), wide("Con vật theo con trỏ").as_ptr(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), instance, null())
    }
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_INPUT => app().overlay.raw(l as HRAWINPUT), // vẫn chuyển cho DefWindowProc để hệ thống dọn dữ liệu
        WM_TICK => {
            app().overlay.tick();
            return 0;
        }
        WM_NCHITTEST => return HTTRANSPARENT as LRESULT,
        WM_DISPLAYCHANGE => {
            app().overlay.state.borrow_mut().monitor = null_mut();
            app().post(WM_CURSOR_STALE);
        }
        _ => {}
    }
    DefWindowProcW(window, message, w, l)
}

impl Overlay {
    pub fn new(seed: i32, skin: Who, size: f64) -> Overlay {
        let window = make("ConTroChuotConVat", Some(procedure));
        let prints = (0..COUNT).map(|_| (make("ConTroChuotDauChan", Some(DefWindowProcW)), 0)).collect();
        let wake = unsafe { CreateEventW(null(), 0, 0, null()) } as usize;
        let pace = Arc::new(Pace { wake, window: window as usize, active: AtomicBool::new(true), paused: AtomicBool::new(false), pending: AtomicBool::new(false) });
        let monitor = unsafe { MonitorFromPoint(cursor().map_or(POINT::default(), |c| c.ptScreenPos), MONITOR_DEFAULTTONEAREST) };
        let state = State {
            brain: Brain::new(seed, skin), renderer: Renderer::new(), trail: Trail::new(), touchpad: Touchpad::default(), speaker: Speaker::new(seed), surface: Surface::new(), print_surface: Surface::new(), prints,
            clock: Instant::now(), last: 0.0, last_top: 0.0, shown: false, down: false, woken: false, redraw: false, clicks: 0, wheel: 0, dpi: dpi_of(monitor).unwrap_or(96), monitor, size,
        };
        Overlay { window, pace, state: RefCell::new(state) }
    }

    /// Bắt đầu nghe chuột và vẽ. Gọi sau khi app() đã sẵn sàng.
    pub fn start(&self) {
        // Chỉ lắng nghe chuột và touchpad, kể cả khi ứng dụng khác đang dùng; không chặn hay sửa sự kiện gốc.
        let listen = |page, usage| RAWINPUTDEVICE { usUsagePage: page, usUsage: usage, dwFlags: RIDEV_INPUTSINK, hwndTarget: self.window };
        let devices = [listen(1, 2), listen(0x0D, 5)];
        let ok = unsafe { RegisterRawInputDevices(devices.as_ptr(), 2, size_of::<RAWINPUTDEVICE>() as u32) };
        assert!(ok != 0, "không đăng ký được Raw Input: {}", std::io::Error::last_os_error());
        let pace = self.pace.clone();
        std::thread::Builder::new().name("Nhịp khung hình".into()).stack_size(64 * 1024).spawn(move || pace.run()).expect("không tạo được luồng giữ nhịp");
    }

    /// Chiều cao con vật, pixel thật.
    pub fn height(&self) -> f64 {
        let s = self.state.borrow();
        HEIGHT_DIP * s.size * s.dpi as f64 / 96.0
    }

    pub fn set_skin(&self, skin: Who) {
        self.state.borrow_mut().brain.set_skin(skin);
        self.redraw();
    }
    pub fn set_size(&self, size: f64) {
        self.state.borrow_mut().size = size;
        self.redraw();
    }
    /// Vẽ lại ngay cả khi con vật đang ngồi yên (vừa đổi con hoặc đổi cỡ).
    fn redraw(&self) {
        self.state.borrow_mut().redraw = true;
        self.pace.wake();
    }

    pub fn set_paused(&self, paused: bool) {
        self.pace.paused.store(paused, Relaxed);
        let s = &mut *self.state.borrow_mut();
        if paused {
            s.hide_pet(self.window);
            s.trail.clear();
            s.show_prints(self.window);
        } else {
            s.last = s.clock.elapsed().as_secs_f64();
            (s.clicks, s.wheel) = (0, 0);
            self.pace.active.store(true, Relaxed);
            self.pace.wake();
        }
    }

    fn raw(&self, handle: HRAWINPUT) {
        let mut buffer = [0u64; 128];
        let mut size = size_of_val(&buffer) as u32;
        let header = size_of::<RAWINPUTHEADER>() as u32;
        let n = unsafe { GetRawInputData(handle, RID_INPUT, buffer.as_mut_ptr() as *mut c_void, &mut size, header) };
        if n == u32::MAX || n < header {
            return;
        }
        let s = &mut *self.state.borrow_mut();
        let raw = unsafe { &*(buffer.as_ptr() as *const RAWINPUT) };
        if raw.header.dwType == RIM_TYPEHID {
            let ticks = s.touchpad.read(unsafe { std::slice::from_raw_parts(buffer.as_ptr() as *const u8, n as usize) });
            if ticks == 0 {
                return;
            }
            s.wheel += ticks;
        } else if raw.header.dwType == RIM_TYPEMOUSE {
            let b = unsafe { raw.data.mouse.Anonymous.Anonymous };
            let flags = b.usButtonFlags as u32;
            let (press, release) = if swapped() { (RI_MOUSE_RIGHT_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_UP) } else { (RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_LEFT_BUTTON_UP) };
            if flags & press != 0 {
                s.down = true;
                s.clicks += 1;
                if app().sound.get() && !app().paused.get() {
                    s.speaker.cry(app().skin.get().wav);
                }
            }
            if flags & release != 0 {
                s.down = false;
            }
            if flags & RI_MOUSE_WHEEL != 0 {
                s.wheel += b.usButtonData as i16 as i32;
            }
        } else {
            return;
        }
        if !self.pace.active.swap(true, Relaxed) {
            s.woken = true;
            self.pace.wake();
        }
    }

    fn tick(&self) {
        self.pace.pending.store(false, Relaxed);
        if app().paused.get() {
            return;
        }
        let s = &mut *self.state.borrow_mut();
        let now = s.clock.elapsed().as_secs_f64();
        let dt = if s.woken { 0.016 } else { now - s.last }; // vừa bị chuột đánh thức: quãng nghỉ trước đó không phải là chuyển động
        s.last = now;
        s.woken = false;

        // Màn hình bảo mật (UAC, khóa máy): không đọc được con trỏ thì ẩn con vật.
        let found = cursor();
        let c = found.unwrap_or_default();
        let visible = found.is_some() && c.flags == CURSOR_SHOWING;
        let at = c.ptScreenPos;

        let monitor = unsafe { MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST) };
        if monitor != s.monitor {
            s.monitor = monitor;
            if let Some(dpi) = dpi_of(monitor).filter(|&d| d != s.dpi) {
                s.dpi = dpi;
                app().post(WM_CURSOR_STALE);
            }
        }
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
            s.monitor = null_mut();
            return;
        }

        // Lỡ sự kiện nhả nút (ví dụ khi màn hình UAC hiện lên) thì không vỗ mãi.
        if s.down && s.clicks == 0 && unsafe { GetAsyncKeyState(if swapped() { VK_RBUTTON } else { VK_LBUTTON } as i32) } >= 0 {
            s.down = false;
        }

        let h = HEIGHT_DIP * s.size * s.dpi as f64 / 96.0;
        let (edge, shared) = (info.rcMonitor, |id| unsafe { LoadCursorW(null_mut(), id) });
        let m = Input {
            x: at.x as f64 + 0.5, y: at.y as f64 + 0.5, h, dip: s.dpi as f64 / 96.0 * s.size, drag_px: unsafe { GetSystemMetrics(SM_CXDRAG) }.max(2) as f64,
            l: edge.left as f64, t: edge.top as f64, r: edge.right as f64, b: edge.bottom as f64,
            down: s.down, clicks: s.clicks, wheel: s.wheel.signum(), hide: !visible || c.hCursor == shared(IDC_IBEAM) || c.hCursor == shared(IDC_CROSS),
        };
        (s.clicks, s.wheel) = (0, 0);
        let was = s.brain.active;
        s.brain.step(dt, &m);

        let draw = s.brain.alpha > 0.0 && (s.brain.active || was || !s.shown || s.redraw); // đứng yên hẳn: hình cũ vẫn đúng
        if draw {
            s.redraw = false;
            rig::draw(&mut s.renderer, &s.brain.pose, h);
            s.surface.put(self.window, &s.renderer.pixels, s.renderer.size, s.brain.center_x, s.brain.center_y, (s.brain.alpha * 255.0) as u8);
            if !s.shown || now - s.last_top > 0.5 {
                s.last_top = now;
                s.shown = true; // giữ trên cùng, không lấy tiêu điểm
                unsafe { SetWindowPos(self.window, HWND_TOPMOST, 0, 0, 0, 0, STAY | SWP_SHOWWINDOW) };
            }
        } else if s.brain.alpha <= 0.0 {
            s.hide_pet(self.window);
        }

        s.trail.step(dt, &s.brain, &s.renderer, h, draw && app().prints.get());
        s.show_prints(self.window);
        self.pace.active.store(s.brain.active || s.trail.any(), Relaxed);
    }
}

impl State {
    fn hide_pet(&mut self, window: HWND) {
        if std::mem::take(&mut self.shown) {
            hide(window);
        }
    }

    fn show_prints(&mut self, under: HWND) {
        for (p, (window, level)) in self.trail.prints.iter_mut().zip(&mut self.prints) {
            let alpha = (255 * p.level / LEVELS) as u8;
            if std::mem::take(&mut p.fresh) {
                self.print_surface.put(*window, &p.pixels, p.size, p.x, p.y, alpha);
                unsafe { SetWindowPos(*window, under, 0, 0, 0, 0, STAY | SWP_SHOWWINDOW) };
            } else if p.level == *level {
                continue;
            } else if p.level == 0 {
                hide(*window);
            } else {
                fade(*window, alpha);
            }
            *level = p.level;
        }
    }
}
