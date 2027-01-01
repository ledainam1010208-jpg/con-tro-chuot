//! Thay tạm mũi tên và bàn tay bằng chấm đen, và bảo đảm luôn trả lại được.
//! Không ghi Registry: bộ con trỏ của người dùng vẫn nằm nguyên ở đó để nạp lại.

use super::wide;
use crate::config::DOT_DIAMETER;
use crate::dot;
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const IDS: [u32; 2] = [OCR_NORMAL, OCR_HAND];

#[derive(Default)]
pub struct Cursors {
    saved: Cell<Option<[HCURSOR; 2]>>,
    guard: RefCell<Option<Child>>,
    replaced: Cell<bool>,
}

/// Nạp lại bộ con trỏ người dùng từ Registry.
pub fn reload() -> bool {
    unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0) != 0 }
}

/// Con trỏ trong suốt có một chấm đen viền sáng, điểm bấm đúng tâm chấm.
fn make_dot(hpx: f64) -> HCURSOR {
    let d = hpx * DOT_DIAMETER;
    let side = ((d + 6.0).ceil() as usize).max(32) | 1;
    let info = bitmap_info(side as i32, side as i32);
    unsafe {
        let mut bits = null_mut();
        let color = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if color.is_null() {
            return null_mut();
        }
        let out = std::slice::from_raw_parts_mut(bits as *mut u32, side * side);
        for (o, p) in out.iter_mut().zip(dot::pixels(side, d)) {
            // Hình con trỏ dùng alpha thường, không nhân sẵn: chấm màu đen, viền màu trắng
            let (a, white) = (p >> 24, p & 255);
            let v = (white * 255).checked_div(a).unwrap_or(0);
            *o = a << 24 | v << 16 | v << 8 | v;
        }
        let mask = CreateBitmap(side as i32, side as i32, 1, 1, vec![0u8; (side.div_ceil(16) * 2) * side].as_ptr() as *const c_void);
        let hot = (side / 2) as u32;
        let cursor = CreateIconIndirect(&ICONINFO { fIcon: 0, xHotspot: hot, yHotspot: hot, hbmMask: mask, hbmColor: color });
        DeleteObject(mask);
        DeleteObject(color);
        cursor
    }
}

/// Khung ảnh 32 bit, hàng trên cùng đứng trước.
pub fn bitmap_info(w: i32, h: i32) -> BITMAPINFO {
    BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() }
}

impl Cursors {
    pub fn replaced(&self) -> bool {
        self.replaced.get()
    }

    /// Nạp lại bộ con trỏ của người dùng; nếu không được thì dùng bản sao đã lưu.
    pub fn restore(&self) -> bool {
        let ok = reload() || self.saved.get().is_some_and(|saved| saved.iter().zip(IDS).all(|(&c, id)| unsafe { SetSystemCursor(CopyIcon(c), id) != 0 }));
        if ok {
            self.replaced.set(false);
        }
        ok
    }

    /// Đổi sang chấm. Khi lỗi thì con trỏ gốc được giữ nguyên, và trả về lý do.
    pub fn use_dot(&self, hpx: f64) -> Result<(), &'static str> {
        if !self.ensure_guard() {
            return Err("Không khởi động được tiến trình canh phục hồi con trỏ.");
        }
        if self.saved.get().is_none() {
            let copy = IDS.map(|id| unsafe { CopyIcon(LoadCursorW(null_mut(), id as usize as *const u16)) });
            if copy.iter().any(|c| c.is_null()) {
                return Err("Không sao lưu được con trỏ gốc.");
            }
            self.saved.set(Some(copy));
        }
        for id in IDS {
            let dot = make_dot(hpx);
            if !dot.is_null() && unsafe { SetSystemCursor(dot, id) } != 0 {
                self.replaced.set(true);
                continue;
            }
            if !dot.is_null() {
                unsafe { DestroyCursor(dot) };
            }
            self.restore(); // thay dở thì hoàn tác ngay
            return Err("Windows không cho thay con trỏ.");
        }
        Ok(())
    }

    // ---------- Tiến trình canh: chờ ứng dụng kết thúc bằng bất kỳ cách nào rồi trả con trỏ ----------

    pub fn guard_alive(&self) -> bool {
        self.guard.borrow_mut().as_mut().is_some_and(|g| matches!(g.try_wait(), Ok(None)))
    }

    fn ensure_guard(&self) -> bool {
        if self.guard_alive() {
            return true;
        }
        let me = std::process::id();
        let name = format!("MeoConTro.Guard.{me}.{:?}", std::time::Instant::now()).replace(['\\', ' ', '{', '}', ':'], "");
        unsafe {
            let ready = CreateEventW(null(), 1, 0, wide(&name).as_ptr());
            let started = std::env::current_exe().and_then(|exe| Command::new(exe).args(["--guard", &me.to_string(), &name]).spawn());
            let ok = match started {
                Ok(child) => {
                    *self.guard.borrow_mut() = Some(child);
                    WaitForSingleObject(ready, 5000) == 0
                }
                Err(_) => false,
            };
            CloseHandle(ready);
            ok && self.guard_alive()
        }
    }
}

/// Chạy trong tiến trình canh.
pub fn guard(pid: u32, ready_name: &str) -> i32 {
    unsafe {
        let app = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid); // giữ handle để PID không bị dùng lại
        if !app.is_null() {
            let ready = OpenEventW(EVENT_MODIFY_STATE, 0, wide(ready_name).as_ptr());
            if !ready.is_null() {
                SetEvent(ready);
                CloseHandle(ready);
            }
            WaitForSingleObject(app, INFINITE);
        }
    }
    if reload() { 0 } else { 1 }
}
