//! Ẩn con trỏ hệ thống để thay bằng chấm. macOS không có hàm công khai cho ứng dụng nền, nên phải bật một thuộc tính
//! riêng của WindowServer. Không ghi gì vào hệ thống: ứng dụng thoát hay bị tắt thì WindowServer tự hiện lại con trỏ.

use super::objc::*;
use std::cell::Cell;
use std::ffi::{c_char, c_void};

extern "C" {
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
}
const ANY_LIBRARY: *mut c_void = -2isize as *mut c_void; // RTLD_DEFAULT

pub struct HiddenCursor {
    ready: Cell<Option<bool>>,
    hidden: Cell<bool>,
    hides: Cell<u32>,
    wait: Cell<u32>,
    is_visible: Cell<Option<extern "C" fn() -> i32>>,
}

impl HiddenCursor {
    pub const fn new() -> HiddenCursor {
        HiddenCursor { ready: Cell::new(None), hidden: Cell::new(false), hides: Cell::new(0), wait: Cell::new(0), is_visible: Cell::new(None) }
    }

    fn prepare(&self) -> bool {
        if let Some(ready) = self.ready.get() {
            return ready;
        }
        let find = |name: &std::ffi::CStr| unsafe { dlsym(ANY_LIBRARY, name.as_ptr()) };
        let (mut connection, set, yes) = (find(c"_CGSDefaultConnection"), find(c"CGSSetConnectionProperty"), find(c"kCFBooleanTrue"));
        if connection.is_null() {
            connection = find(c"CGSMainConnectionID");
        }
        let ok = !connection.is_null() && !set.is_null() && !yes.is_null() && unsafe {
            let visible = find(c"CGCursorIsVisible");
            if !visible.is_null() {
                self.is_visible.set(Some(std::mem::transmute::<*mut c_void, extern "C" fn() -> i32>(visible)));
            }
            let connection: extern "C" fn() -> i32 = std::mem::transmute(connection);
            let set: extern "C" fn(i32, i32, Id, Id) -> i32 = std::mem::transmute(set);
            let id = connection();
            set(id, id, string("SetsCursorInBackground"), *(yes as *const Id)) == 0
        };
        self.ready.set(Some(ok));
        ok
    }

    /// Gọi ở mỗi khung hình. macOS có thể hiện lại con trỏ khi người dùng chuyển ứng dụng (đo trên máy M1 và Intel),
    /// nên cứ 1/4 giây kiểm tra một lần và ẩn lại. false nếu bản macOS này không cho ẩn; khi đó con trỏ gốc vẫn hiện bình thường.
    pub fn hide(&self) -> bool {
        if self.hidden.get() {
            self.wait.set(self.wait.get() + 1);
            if self.wait.get() < 15 || self.is_visible.get().is_none_or(|f| f() == 0) {
                return true;
            }
        }
        self.wait.set(0);
        if self.hides.get() > 2000 {
            return true; // chuột nằm lâu trên Dock: không ẩn được thì thôi, đừng đếm mãi
        }
        if !self.prepare() || unsafe { CGDisplayHideCursor(CGMainDisplayID()) } != 0 {
            return self.hidden.get();
        }
        self.hides.set(self.hides.get() + 1);
        self.hidden.set(true);
        true
    }

    pub fn show(&self) {
        for _ in 0..self.hides.take() {
            unsafe { CGDisplayShowCursor(CGMainDisplayID()) }; // số lần hiện phải bằng số lần ẩn
        }
        self.hidden.set(false);
        self.wait.set(0);
    }
}
