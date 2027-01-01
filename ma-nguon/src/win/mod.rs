//! Phần chỉ có trên Windows.

use std::ffi::c_void;
use windows_sys::core::GUID;

/// com!(đối tượng, số thứ tự hàm trong bảng, (kiểu đối số...), đối số...) gọi một hàm COM, trả về mã HRESULT.
macro_rules! com {
    ($o:expr, $slot:literal, ($($t:ty),*) $(, $a:expr)*) => {{
        #[allow(unused_unsafe)]
        unsafe {
            let o: *mut std::ffi::c_void = $o;
            let f: unsafe extern "system" fn(*mut std::ffi::c_void $(, $t)*) -> i32 = std::mem::transmute(*(*(o as *const *const *const std::ffi::c_void)).add($slot));
            f(o $(, $a)*)
        }
    }};
}

pub mod app;
mod cursors;
mod draw;
mod form;
mod installer;
mod overlay;
mod panel;
mod reg;
mod setup;
mod speaker;
mod touchpad;

/// Chuỗi UTF-16 kết thúc bằng 0 để đưa cho hàm Windows.
/// Biểu tượng của ứng dụng: mục số 1 mà build.rs gắn vào tệp chạy.
pub const ICON: *const u16 = std::ptr::without_provenance(1);

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Đối tượng COM, tự giải phóng khi không dùng nữa.
pub struct Com(pub *mut c_void);

impl Drop for Com {
    fn drop(&mut self) {
        com!(self.0, 2, ());
    }
}

impl Com {
    pub fn create(class: &GUID, interface: &GUID) -> Result<Com, i32> {
        use windows_sys::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
        let mut o = std::ptr::null_mut();
        check(unsafe { CoCreateInstance(class, std::ptr::null_mut(), CLSCTX_ALL, interface, &mut o) })?;
        Ok(Com(o))
    }
    pub fn query(&self, interface: &GUID) -> Result<Com, i32> {
        let mut o = std::ptr::null_mut();
        check(com!(self.0, 0, (*const GUID, *mut *mut c_void), interface, &mut o))?;
        Ok(Com(o))
    }
}

pub fn check(code: i32) -> Result<(), i32> {
    if code < 0 { Err(code) } else { Ok(()) }
}

pub const fn guid(a: u32, b: u16, c: u16, d: [u8; 8]) -> GUID {
    GUID { data1: a, data2: b, data3: c, data4: d }
}
