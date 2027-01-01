//! Gọi thẳng Objective-C và CoreGraphics, không cần thư viện ngoài.

use std::ffi::{c_char, c_void, CString};

pub type Id = *mut c_void;
pub type Sel = *mut c_void;
pub const NIL: Id = std::ptr::null_mut();

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub const fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

#[link(name = "objc")]
extern "C" {
    pub fn objc_msgSend();
    fn objc_getClass(name: *const c_char) -> Id;
    pub fn sel_registerName(name: *const c_char) -> Sel;
    fn objc_autoreleasePoolPush() -> Id;
    fn objc_autoreleasePoolPop(pool: Id);
    fn objc_allocateClassPair(superclass: Id, name: *const c_char, extra: usize) -> Id;
    fn objc_registerClassPair(class: Id);
    fn class_addMethod(class: Id, sel: Sel, imp: *const c_void, types: *const c_char) -> bool;
}

#[link(name = "AppKit", kind = "framework")]
extern "C" {}
#[link(name = "QuartzCore", kind = "framework")]
extern "C" {}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    pub fn CGEventCreate(source: Id) -> Id;
    pub fn CGEventGetLocation(e: Id) -> Point;
    pub fn CGEventSourceCounterForEventType(state: i32, kind: u32) -> u32;
    pub fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
    pub fn CGGetDisplaysWithPoint(p: Point, max: u32, displays: *mut u32, count: *mut u32) -> i32;
    pub fn CGMainDisplayID() -> u32;
    pub fn CGDisplayBounds(display: u32) -> Rect;
    pub fn CGDisplayHideCursor(display: u32) -> i32;
    pub fn CGDisplayShowCursor(display: u32) -> i32;
    fn CGColorSpaceCreateDeviceRGB() -> Id;
    fn CGColorSpaceRelease(space: Id);
    fn CGDataProviderCreateWithCFData(data: Id) -> Id;
    fn CGDataProviderRelease(p: Id);
    #[allow(clippy::too_many_arguments)]
    fn CGImageCreate(w: usize, h: usize, bpc: usize, bpp: usize, stride: usize, space: Id, info: u32, provider: Id, decode: Id, interpolate: bool, intent: i32) -> Id;
    fn CGImageRelease(image: Id);
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFDataCreate(allocator: Id, bytes: *const u8, length: isize) -> Id;
    pub fn CFRelease(o: Id);
}

/// Kiểu được phép truyền qua objc_msgSend. Số nguyên phải ghi rõ isize, usize hoặc u64, vì số 32 bit để lại rác ở nửa trên thanh ghi.
pub trait Arg {}
impl Arg for Id {}
impl Arg for isize {}
impl Arg for usize {}
impl Arg for u64 {}
impl Arg for f64 {}
impl Arg for f32 {}
impl Arg for bool {}
impl Arg for Point {}
impl Arg for Rect {}
pub fn arg<T: Arg>(v: T) -> T {
    v
}

/// get!(Kiểu trả về, đối tượng, "tên:hàm:", đối số...)
macro_rules! get {
    (@any $a:expr) => { _ };
    ($ret:ty, $o:expr, $s:literal $(, $a:expr)* $(,)?) => {{
        #[allow(unused_unsafe)]
        unsafe {
            let f: unsafe extern "C" fn($crate::mac::objc::Id, $crate::mac::objc::Sel $(, get!(@any $a))*) -> $ret = std::mem::transmute($crate::mac::objc::objc_msgSend as *const ());
            f($o, sel!($s) $(, $crate::mac::objc::arg($a))*)
        }
    }};
}

/// Như get! cho hàm trả về đối tượng, hoặc không trả về gì (khi đó bỏ qua kết quả).
macro_rules! send {
    ($o:expr, $s:literal $(, $a:expr)* $(,)?) => { get!($crate::mac::objc::Id, $o, $s $(, $a)*) };
}

/// Tên hàm Objective-C, tra một lần rồi nhớ.
macro_rules! sel {
    ($s:literal) => {{
        use std::sync::atomic::{AtomicPtr, Ordering};
        static KEPT: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());
        let mut s = KEPT.load(Ordering::Relaxed);
        if s.is_null() {
            #[allow(unused_unsafe)]
            {
                s = unsafe { $crate::mac::objc::sel_registerName(concat!($s, "\0").as_ptr() as *const _) };
            }
            KEPT.store(s, Ordering::Relaxed);
        }
        s
    }};
}

pub fn class(name: &str) -> Id {
    let c = unsafe { objc_getClass(c_string(name).as_ptr()) };
    assert!(!c.is_null(), "không có lớp {name}");
    c
}

/// Đối tượng mới, người gọi giữ và phải tự release.
pub fn new(name: &str) -> Id {
    send!(send!(class(name), "alloc"), "init")
}

/// Như new nhưng tự giải phóng khi hết vùng pool, nếu không ai khác giữ.
pub fn temp(name: &str) -> Id {
    send!(new(name), "autorelease")
}

fn c_string(s: &str) -> CString {
    CString::new(s).unwrap_or_default()
}

/// NSString được giữ lại; người gọi chịu trách nhiệm release nếu không dùng lâu dài.
pub fn string(s: &str) -> Id {
    const UTF8: usize = 4;
    send!(send!(class("NSString"), "alloc"), "initWithBytes:length:encoding:", s.as_ptr() as Id, s.len(), UTF8)
}

/// Chạy f trong một vùng tự giải phóng đối tượng tạm.
pub fn pool<T>(f: impl FnOnce() -> T) -> T {
    struct Pool(Id);
    impl Drop for Pool {
        fn drop(&mut self) {
            unsafe { objc_autoreleasePoolPop(self.0) }
        }
    }
    let _pool = Pool(unsafe { objc_autoreleasePoolPush() });
    f()
}

/// Lớp Objective-C mới, mỗi hàm là (tên, con trỏ hàm, kiểu).
pub fn define(superclass: &str, name: &str, methods: &[(&str, *const c_void, &str)]) -> Id {
    unsafe {
        let c = objc_allocateClassPair(class(superclass), c_string(name).as_ptr(), 0);
        for (s, imp, types) in methods {
            class_addMethod(c, sel_registerName(c_string(s).as_ptr()), *imp, c_string(types).as_ptr());
        }
        objc_registerClassPair(c);
        c
    }
}

/// Đặt hình vuông side điểm, BGRA alpha nhân sẵn, làm nội dung của lớp hình. Dữ liệu được sao chép nên bộ đệm dùng lại được ngay.
pub fn set_image(layer: Id, pixels: &[u32], side: usize) {
    const PREMULTIPLIED_FIRST: u32 = 2;
    const LITTLE_32: u32 = 2 << 12;
    unsafe {
        let data = CFDataCreate(NIL, pixels.as_ptr() as *const u8, (side * side * 4) as isize);
        let provider = CGDataProviderCreateWithCFData(data);
        let space = CGColorSpaceCreateDeviceRGB();
        let image = CGImageCreate(side, side, 8, 32, side * 4, space, PREMULTIPLIED_FIRST | LITTLE_32, provider, NIL, false, 0);
        send!(layer, "setContents:", image);
        CGImageRelease(image);
        CGColorSpaceRelease(space);
        CGDataProviderRelease(provider);
        CFRelease(data);
    }
}

// ---------- Khối lệnh (block) toàn cục một tham số, dùng cho bộ theo dõi sự kiện ----------

#[repr(C)]
struct Descriptor {
    reserved: usize,
    size: usize,
}
#[repr(C)]
struct Block {
    isa: *const c_void,
    flags: i32,
    reserved: i32,
    invoke: extern "C" fn(Id, Id),
    descriptor: *const Descriptor,
}
#[link(name = "System")]
extern "C" {
    static _NSConcreteGlobalBlock: [*const c_void; 32];
}

pub fn global_block(invoke: extern "C" fn(Id, Id)) -> Id {
    const IS_GLOBAL: i32 = 1 << 28; // không bao giờ bị giải phóng
    let descriptor = Box::leak(Box::new(Descriptor { reserved: 0, size: std::mem::size_of::<Block>() }));
    Box::leak(Box::new(Block { isa: unsafe { _NSConcreteGlobalBlock.as_ptr() as *const c_void }, flags: IS_GLOBAL, reserved: 0, invoke, descriptor })) as *mut Block as Id
}
