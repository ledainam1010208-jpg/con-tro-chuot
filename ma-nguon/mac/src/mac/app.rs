//! Ứng dụng macOS: một cửa sổ trong suốt bấm xuyên phủ màn hình đang có con trỏ, mỗi hình là một CALayer.
//! Chỉ hỏi vị trí chuột và bộ đếm sự kiện nên không cần quyền Trợ năng.
//! Mọi thứ ở đây chạy trên luồng chính; chỉ phần phát tiếng và phần vẽ các con vật trong cửa sổ có luồng riêng.

use super::hidden_cursor::HiddenCursor;
use super::objc::*;
use super::panel::Panel;
use super::startup;
use super::voice::Voice;
use crate::brain::{Brain, Input};
use crate::config::{DOT_DIAMETER, HEIGHT_DIP};
use crate::renderer::Renderer;
use crate::rig;
use crate::skins::{self, Kind, Who};
use crate::trail::{Trail, COUNT, LEVELS};
use std::cell::{Cell, RefCell};
use std::ffi::{c_char, c_void, CStr};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicPtr, AtomicU32, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const FAST: f64 = 1.0 / 60.0;
const SLOW: f64 = 1.0 / 20.0;
/// Luôn vẽ gấp đôi điểm ảnh (Retina). Màn ngoài 1x được macOS thu nhỏ, nhờ vậy tọa độ không nhảy khi qua màn hình khác.
const PX: f64 = 2.0;
pub const SIZES: [i32; 6] = [75, 100, 125, 150, 175, 200];

const LEFT_DOWN: u32 = 1;
const SCROLL: u32 = 22;

/// Nhãn số của từng lựa chọn trong menu và cửa sổ điều khiển.
pub mod tag {
    pub const PAUSE: isize = 1;
    pub const DOT: isize = 2;
    pub const PRINTS: isize = 3;
    pub const QUIT: isize = 4;
    pub const STARTUP: isize = 5;
    pub const OPEN: isize = 6;
    pub const SOUND: isize = 7;
    pub const SKIN: isize = 100;
    pub const SIZE: isize = 1000;
}

pub struct App {
    pub handler: Id,
    window: Id,
    cat_layer: Id,
    dot_layer: Id,
    print_layers: Vec<Id>,
    menu: Menu,
    pub panel: Panel,
    cursor: HiddenCursor,
    clock: Instant,
    show_panel: bool,

    pub skin: Cell<Who>,
    pub size: Cell<i32>,
    pub prints: Cell<bool>,
    pub sound: Cell<bool>,
    pub dot: Cell<bool>,
    pub paused: Cell<bool>,
    /// Lời giải thích khi một lựa chọn không áp dụng được; None khi mọi thứ ổn.
    pub problem: Cell<Option<&'static str>>,

    core: RefCell<Core>,
    rate: Cell<f64>,
    timer: Cell<Id>,
    scroll_sign: Cell<i32>, // chiều cuộn gần nhất; nếu macOS không cho theo dõi thì coi như cuộn xuống
}

/// Con vật ngoài màn hình và trạng thái của vòng vẽ.
struct Core {
    brain: Brain,
    renderer: Renderer,
    trail: Trail,
    voice: Voice,
    print_level: [i32; COUNT],
    display: Option<u32>,
    screen: Rect,
    frame: u32,
    last: f64,
    clicks: u32,
    wheels: u32,
    seen: Point,
    text: bool,
    cat_shown: bool,
    redraw: bool,
    dot_size: f64,
}

static APP: AtomicPtr<App> = AtomicPtr::new(std::ptr::null_mut());

/// Chỉ gọi từ luồng chính, sau khi run() đã dựng xong.
pub fn app() -> &'static App {
    unsafe { &*APP.load(Ordering::Relaxed) }
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map_or_else(|| "/tmp".into(), PathBuf::from)
}

pub fn log(what: &str) {
    extern "C" {
        fn time(t: *mut i64) -> i64;
        fn localtime(t: *const i64) -> *const c_void;
        fn strftime(out: *mut c_char, max: usize, format: *const c_char, tm: *const c_void) -> usize;
    }
    let mut now = [0u8; 32];
    unsafe {
        let t = time(std::ptr::null_mut());
        strftime(now.as_mut_ptr() as *mut c_char, now.len(), c"%Y-%m-%dT%H:%M:%S".as_ptr(), localtime(&t));
    }
    let now = CStr::from_bytes_until_nul(&now).unwrap_or_default().to_string_lossy();
    let dir = home().join("Library/Logs");
    let _ = std::fs::create_dir_all(&dir); // không ghi được nhật ký thì thôi, con vật vẫn phải chạy
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("ConTroChuot.log")) {
        let _ = writeln!(f, "{now} {what}");
    }
}

/// Lỗi không được lọt ra ngoài Objective-C. Hỏng liên tục thì trả con trỏ và dừng hẳn.
pub fn guard(f: impl FnOnce()) {
    static FAILURES: AtomicU32 = AtomicU32::new(0);
    let done = pool(|| std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)));
    if done.is_err() && FAILURES.fetch_add(1, Ordering::Relaxed) >= 20 {
        app().cursor.show();
        std::process::exit(1);
    }
}

/// show: mở cửa sổ điều khiển ngay; false khi macOS tự chạy ứng dụng lúc đăng nhập.
pub fn run(show: bool) {
    std::panic::set_hook(Box::new(|e| log(&format!("lỗi: {e}"))));
    let ns_app = pool(|| {
        let ns_app = send!(class("NSApplication"), "sharedApplication");
        send!(ns_app, "setActivationPolicy:", 1isize); // chỉ có biểu tượng trên thanh menu, không có ở Dock
        define("NSObject", "ConTroChuotHandler", &[
            ("tick:", on_tick as *const c_void, "v@:@"),
            ("menu:", on_menu as *const c_void, "v@:@"),
            ("size:", on_size as *const c_void, "v@:@"),
            ("panel:", on_panel as *const c_void, "v@:@"),
            ("applicationDidFinishLaunching:", on_launched as *const c_void, "v@:@"),
            ("applicationShouldHandleReopen:hasVisibleWindows:", on_reopen as *const c_void, "B@:@B"),
        ]);
        let handler = new("ConTroChuotHandler");
        let a = Box::leak(Box::new(App::build(handler, show)));
        APP.store(a, Ordering::Relaxed);
        a.start(ns_app);
        ns_app
    });
    send!(ns_app, "run");
}

extern "C" fn on_tick(_: Id, _: Sel, _: Id) {
    guard(|| app().tick());
}
extern "C" fn on_menu(_: Id, _: Sel, item: Id) {
    guard(|| app().choose(get!(isize, item, "tag")));
}
extern "C" fn on_size(_: Id, _: Sel, slider: Id) {
    guard(|| {
        let v = get!(f64, slider, "doubleValue").round() as i32;
        if v != app().size.get() {
            app().choose(tag::SIZE + v as isize);
        }
    });
}
extern "C" fn on_panel(_: Id, _: Sel, _: Id) {
    guard(|| app().panel.tick());
}
extern "C" fn on_launched(_: Id, _: Sel, _: Id) {
    if app().show_panel {
        guard(|| app().panel.show());
    }
}
extern "C" fn on_reopen(_: Id, _: Sel, _: Id, _visible: bool) -> bool {
    guard(|| app().panel.show());
    false
}
extern "C" fn on_scroll(_block: Id, e: Id) {
    read_scroll(e);
}
/// macOS không báo cho bộ theo dõi khi cuộn ngay trên cửa sổ của mình, nên cửa sổ điều khiển tự báo.
pub extern "C" fn on_own_scroll(_: Id, _: Sel, e: Id) {
    read_scroll(e);
}
fn read_scroll(e: Id) {
    let dy = get!(f64, e, "scrollingDeltaY");
    if dy.abs() > 0.1 {
        app().scroll_sign.set(if dy > 0.0 { 1 } else { -1 });
    }
}

// ---------- Lớp hình ----------

/// CoreGraphics tính Y từ trên xuống, Cocoa tính từ dưới lên theo màn hình chính.
fn cocoa(r: Rect) -> Rect {
    let main = unsafe { CGDisplayBounds(CGMainDisplayID()) };
    rect(r.x, main.h - r.y - r.h, r.w, r.h)
}

pub fn add_layer(root: Id) -> Id {
    let l = temp("CALayer"); // lớp cha giữ
    send!(l, "setHidden:", true);
    send!(root, "addSublayer:", l);
    l
}

pub fn hide(layer: Id, hidden: bool) {
    send!(layer, "setHidden:", hidden);
}

/// Đổi lớp hình trong một lượt, không để macOS tự thêm hiệu ứng chuyển.
pub fn without_animation(f: impl FnOnce()) {
    let t = class("CATransaction");
    send!(t, "begin");
    send!(t, "setDisableActions:", true);
    f();
    send!(t, "commit");
}

/// Hẹn giờ lặp lại, chạy cả khi menu đang mở hoặc đang kéo thanh trượt.
pub fn every(seconds: f64, handler: Id, action: Sel) -> Id {
    let t = send!(class("NSTimer"), "timerWithTimeInterval:target:selector:userInfo:repeats:", seconds, handler, action, NIL, true);
    let common = send!(string("kCFRunLoopCommonModes"), "autorelease");
    send!(send!(class("NSRunLoop"), "mainRunLoop"), "addTimer:forMode:", t, common);
    t
}

/// Chấm đen viền sáng mảnh.
fn dot_pixels(side: usize, d: f64) -> Vec<u32> {
    const S: usize = 8;
    const N: u32 = (S * S) as u32;
    let (r, mid) = (d / 2.0, side as f64 / 2.0);
    let rim = r + f64::max(0.8, d * 0.10);
    (0..side * side).map(|i| {
        let (mut ink, mut halo) = (0, 0);
        for k in 0..S * S {
            let x = (i % side) as f64 + ((k % S) as f64 + 0.5) / S as f64 - mid;
            let y = (i / side) as f64 + ((k / S) as f64 + 0.5) / S as f64 - mid;
            let q = x * x + y * y;
            if q < r * r { ink += 1 } else if q < rim * rim { halo += 1 }
        }
        let white = 150 * halo / N;
        (255 * ink / N + white).min(255) << 24 | white << 16 | white << 8 | white
    }).collect()
}

/// Con trỏ hệ thống có đang là chữ I không. So theo tỉ lệ với mẫu của macOS để đúng cả khi người dùng phóng to con trỏ.
/// Apple báo hàm này có thể trả về rỗng trong tương lai: khi đó con vật chỉ đơn giản là không mờ đi.
fn cursor_is_text() -> bool {
    /// Điểm bấm theo tỉ lệ của hình con trỏ, gộp luôn tỉ lệ rộng/cao. Chữ I có điểm bấm ở giữa và hình hẹp.
    fn shape(cursor: Id) -> Option<Point> {
        if cursor.is_null() {
            return None;
        }
        let image = send!(cursor, "image");
        if image.is_null() {
            return None;
        }
        let (s, p) = (get!(Point, image, "size"), get!(Point, cursor, "hotSpot"));
        (s.x > 0.0 && s.y > 0.0).then(|| Point { x: p.x / s.x + 4.0 * f64::min(1.0, s.x / s.y), y: p.y / s.y })
    }
    let c = class("NSCursor");
    if !get!(bool, c, "respondsToSelector:", sel!("currentSystemCursor")) {
        return false;
    }
    match (shape(send!(c, "currentSystemCursor")), shape(send!(c, "IBeamCursor"))) {
        (Some(a), Some(b)) => (a.x - b.x).abs() < 0.10 && (a.y - b.y).abs() < 0.12,
        _ => false,
    }
}

impl App {
    fn build(handler: Id, show_panel: bool) -> App {
        let screen = unsafe { CGDisplayBounds(CGMainDisplayID()) };
        const BUFFERED: usize = 2;
        let window = send!(send!(class("NSWindow"), "alloc"), "initWithContentRect:styleMask:backing:defer:", cocoa(screen), 0usize, BUFFERED, false);
        send!(window, "setReleasedWhenClosed:", false);
        send!(window, "setOpaque:", false);
        send!(window, "setBackgroundColor:", send!(class("NSColor"), "clearColor"));
        send!(window, "setHasShadow:", false);
        send!(window, "setIgnoresMouseEvents:", true); // bấm xuyên hoàn toàn
        send!(window, "setCanHide:", false);
        send!(window, "setLevel:", 102isize); // trên thanh menu, Dock và menu bật lên
        send!(window, "setCollectionBehavior:", 1usize | 16 | 64 | 256); // mọi Space, đứng yên, không vào vòng Cmd-`, hiện cả khi toàn màn hình
        let (view, root) = (send!(window, "contentView"), temp("CALayer"));
        send!(view, "setLayer:", root);
        send!(view, "setWantsLayer:", true);
        let print_layers = (0..COUNT).map(|_| add_layer(root)).collect();
        let (cat_layer, dot_layer) = (add_layer(root), add_layer(root)); // thêm sau thì nằm trên
        send!(window, "orderFrontRegardless");

        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_millis() as i32);
        let first = &skins::ALL[0];
        App {
            handler, window, cat_layer, dot_layer, print_layers, menu: Menu::build(handler), panel: Panel::default(), cursor: HiddenCursor::new(), clock: Instant::now(), show_panel,
            skin: Cell::new(first), size: Cell::new(100), prints: Cell::new(true), sound: Cell::new(true), dot: Cell::new(false), paused: Cell::new(false), problem: Cell::new(None),
            core: RefCell::new(Core {
                brain: Brain::new(seed, first), renderer: Renderer::new(), trail: Trail::new(), voice: Voice::new(seed), print_level: [0; COUNT], display: None, screen, frame: 0, last: 0.0,
                clicks: counter(LEFT_DOWN), wheels: counter(SCROLL), seen: Point::default(), text: false, cat_shown: false, redraw: true, dot_size: 0.0,
            }),
            rate: Cell::new(0.0), timer: Cell::new(NIL), scroll_sign: Cell::new(-1),
        }
    }

    fn start(&self, ns_app: Id) {
        send!(ns_app, "setDelegate:", self.handler);
        self.load_settings();
        self.mark_menu();
        build_shortcuts(ns_app, self.handler);
        if startup::enabled() {
            startup::set(true); // ứng dụng có thể đã được dời chỗ
        }
        // Không để macOS cho ứng dụng "ngủ gật" làm con vật giật. Máy vẫn được ngủ bình thường.
        let info = send!(class("NSProcessInfo"), "processInfo");
        send!(send!(info, "beginActivityWithOptions:reason:", 0x00EFFFFFu64, string("Vẽ con vật theo con trỏ")), "retain");
        let monitor = send!(class("NSEvent"), "addGlobalMonitorForEventsMatchingMask:handler:", 1u64 << SCROLL, global_block(on_scroll));
        if monitor.is_null() {
            log("không theo dõi được chiều cuộn, sẽ luôn lăn tới");
        } else {
            send!(monitor, "retain");
        }
        self.set_rate(FAST);
        let version = get!(*const c_char, send!(info, "operatingSystemVersionString"), "UTF8String");
        let version = if version.is_null() { "?".into() } else { unsafe { CStr::from_ptr(version) }.to_string_lossy() };
        log(&format!("đã chạy, bản {}, macOS {version}, {}", env!("CARGO_PKG_VERSION"), std::env::consts::ARCH));
    }

    pub fn seconds(&self) -> f64 {
        self.clock.elapsed().as_secs_f64()
    }

    fn set_rate(&self, every_seconds: f64) {
        if self.rate.replace(every_seconds) == every_seconds {
            return;
        }
        let old = self.timer.replace(every(every_seconds, self.handler, sel!("tick:")));
        if !old.is_null() {
            send!(old, "invalidate");
        }
    }

    // ---------- Mỗi khung hình ----------

    fn tick(&self) {
        if self.paused.get() {
            return;
        }
        let mut dot_refused = false;
        {
            let c = &mut *self.core.borrow_mut();
            c.frame = c.frame.wrapping_add(1);
            let now = self.seconds();
            let dt = if self.rate.get() == SLOW { (now - c.last).min(SLOW) } else { now - c.last };
            c.last = now;

            let p = unsafe {
                let e = CGEventCreate(NIL);
                let p = CGEventGetLocation(e);
                CFRelease(e);
                p
            };
            self.follow_display(c, p);
            let (clicks, wheels, down) = (counter(LEFT_DOWN), counter(SCROLL), unsafe { CGEventSourceButtonState(0, 0) });
            let touched = p != c.seen || clicks != c.clicks || wheels != c.wheels || down;
            c.seen = p;
            if touched || c.frame % 6 == 0 {
                c.text = cursor_is_text();
            }

            let size = self.size.get() as f64 / 100.0;
            let (h, s) = (HEIGHT_DIP * size * PX, c.screen);
            let m = Input {
                x: p.x * PX, y: p.y * PX, h, dip: PX * size, drag_px: 4.0 * PX,
                l: s.x * PX, t: s.y * PX, r: (s.x + s.w) * PX, b: (s.y + s.h) * PX,
                down, clicks: clicks.wrapping_sub(c.clicks).min(2) as i32, wheel: if wheels != c.wheels { self.scroll_sign.get() } else { 0 }, hide: c.text,
            };
            c.clicks = clicks;
            c.wheels = wheels;
            if m.clicks > 0 && self.sound.get() {
                c.voice.cry(self.skin.get().wav);
            }

            let was = c.brain.active;
            c.brain.step(dt, &m);
            without_animation(|| {
                let draw = c.brain.alpha > 0.0 && (c.brain.active || was || !c.cat_shown || c.redraw);
                if draw {
                    c.redraw = false;
                    rig::draw(&mut c.renderer, &c.brain.pose, h);
                    set_image(self.cat_layer, &c.renderer.pixels, c.renderer.size);
                    place(self.cat_layer, &c.screen, c.renderer.size, c.brain.center_x, c.brain.center_y);
                    send!(self.cat_layer, "setOpacity:", c.brain.alpha as f32);
                }
                if c.cat_shown != (c.brain.alpha > 0.0) {
                    c.cat_shown = !c.cat_shown;
                    hide(self.cat_layer, !c.cat_shown);
                }
                c.trail.step(dt, &c.brain, &c.renderer, h, draw && self.prints.get());
                self.show_prints(c);
                dot_refused = !self.show_dot(c, m.x, m.y, h);
            });
            // Chế độ chấm luôn chạy nhanh để chấm bám sát tay; còn lại nghỉ thì giảm nhịp cho đỡ tốn pin.
            self.set_rate(if self.dot.get() || touched || c.brain.active || c.trail.any() { FAST } else { SLOW });
        }
        if dot_refused {
            log("macOS không cho ẩn con trỏ, giữ con trỏ gốc");
            self.dot.set(false);
            self.problem.set(Some("macOS không cho đổi con trỏ. Con trỏ cũ được giữ nguyên."));
            self.changed();
            self.save_settings();
        }
    }

    fn follow_display(&self, c: &mut Core, p: Point) {
        let (mut id, mut n) = (0, 0);
        if unsafe { CGGetDisplaysWithPoint(p, 1, &mut id, &mut n) } != 0 || n == 0 {
            return;
        }
        if c.display == Some(id) && c.frame % 60 != 0 {
            return; // độ phân giải có thể đổi: xem lại mỗi giây
        }
        let r = unsafe { CGDisplayBounds(id) };
        if c.display == Some(id) && r == c.screen {
            return;
        }
        c.display = Some(id);
        c.screen = r;
        c.trail.clear();
        send!(self.window, "setFrame:display:", cocoa(r), true);
    }

    fn show_prints(&self, c: &mut Core) {
        for ((q, &layer), level) in c.trail.prints.iter_mut().zip(&self.print_layers).zip(&mut c.print_level) {
            if q.fresh {
                q.fresh = false;
                set_image(layer, &q.pixels, q.size);
                place(layer, &c.screen, q.size, q.x, q.y);
            } else if q.level == *level {
                continue;
            }
            *level = q.level;
            hide(layer, q.level == 0);
            send!(layer, "setOpacity:", q.level as f32 / LEVELS as f32);
        }
    }

    /// false khi macOS không cho ẩn con trỏ gốc.
    fn show_dot(&self, c: &mut Core, x: f64, y: f64, h: f64) -> bool {
        let want = self.dot.get() && !c.text;
        let can = !want || self.cursor.hide();
        if !want || !can {
            self.cursor.show();
            hide(self.dot_layer, true);
            return can;
        }
        hide(self.dot_layer, false);
        let d = h * DOT_DIAMETER;
        let side = (d.ceil() as usize + 6).next_multiple_of(2);
        if c.dot_size != d {
            c.dot_size = d;
            set_image(self.dot_layer, &dot_pixels(side, d), side);
        }
        place(self.dot_layer, &c.screen, side, x, y);
        true
    }

    // ---------- Lựa chọn ----------

    fn changed(&self) {
        self.mark_menu();
        self.panel.sync();
    }

    /// Mọi lựa chọn từ menu và cửa sổ điều khiển đều qua đây, có tác dụng ngay.
    pub fn choose(&self, t: isize) {
        if t == tag::OPEN {
            return self.panel.show();
        }
        self.problem.set(None);
        let flip = |c: &Cell<bool>| c.set(!c.get());
        match t {
            tag::QUIT => {
                self.cursor.show();
                std::process::exit(0);
            }
            tag::PAUSE => {
                flip(&self.paused);
                let c = &mut *self.core.borrow_mut();
                if self.paused.get() {
                    self.cursor.show();
                    c.trail.clear();
                    send!(self.window, "orderOut:", NIL);
                } else {
                    c.clicks = counter(LEFT_DOWN);
                    c.last = self.seconds();
                    c.redraw = true;
                    send!(self.window, "orderFrontRegardless");
                }
            }
            tag::DOT => flip(&self.dot),
            tag::PRINTS => flip(&self.prints),
            tag::SOUND => flip(&self.sound),
            tag::STARTUP => self.problem.set(startup::set(!startup::enabled())),
            _ if t >= tag::SIZE => {
                self.size.set((t - tag::SIZE) as i32);
                self.core.borrow_mut().redraw = true;
            }
            _ => {
                if let Some(s) = skins::ALL.get((t - tag::SKIN) as usize) {
                    self.skin.set(s);
                    let c = &mut *self.core.borrow_mut();
                    c.brain.set_skin(s);
                    c.redraw = true;
                }
            }
        }
        self.changed();
        if t != tag::PAUSE {
            self.save_settings();
        }
    }

    // ---------- Cài đặt ----------

    fn load_settings(&self) {
        let Ok(text) = std::fs::read_to_string(settings_file()) else { return }; // lần đầu chưa có tệp
        for (key, value) in text.lines().filter_map(|l| l.trim_end().split_once('=')) {
            match key {
                "che-do" => self.dot.set(value == "cham"),
                "dau-chan" => self.prints.set(value != "tat"),
                "tieng-keu" => self.sound.set(value != "tat"),
                "con-vat" => {
                    if let Some(s) = skins::find(value) {
                        self.skin.set(s);
                        self.core.borrow_mut().brain.set_skin(s);
                    }
                }
                "kich-thuoc" => {
                    if let Some(v) = value.parse().ok().filter(|v| SIZES.contains(v)) {
                        self.size.set(v);
                    }
                }
                _ => {}
            }
        }
    }

    fn save_settings(&self) {
        let on = |c: &Cell<bool>| if c.get() { "bat" } else { "tat" };
        let text = format!("che-do={}\nkich-thuoc={}\ncon-vat={}\ndau-chan={}\ntieng-keu={}\n", if self.dot.get() { "cham" } else { "meo" }, self.size.get(), self.skin.get().id, on(&self.prints), on(&self.sound));
        let file = settings_file();
        let done = std::fs::create_dir_all(file.parent().unwrap_or(&file)).and_then(|_| std::fs::write(&file, text));
        if let Err(e) = done {
            log(&format!("không lưu được cài đặt: {e}"));
        }
    }

    fn mark_menu(&self) {
        let m = &self.menu;
        let mark = |item: Id, on: bool| send!(item, "setState:", on as isize);
        for (&item, s) in m.skins.iter().zip(&skins::ALL) {
            mark(item, s == self.skin.get());
        }
        for (&item, s) in m.sizes.iter().zip(SIZES) {
            mark(item, s == self.size.get());
        }
        mark(m.dot, self.dot.get());
        mark(m.prints, self.prints.get());
        mark(m.sound, self.sound.get());
        set_title(m.pause, if self.paused.get() { "Tiếp tục" } else { "Tạm dừng" });
        set_title(send!(m.status, "button"), match self.skin.get().kind {
            Kind::Cat => "🐱",
            Kind::Dog => "🐶",
            Kind::Rabbit => "🐰",
        });
    }
}

fn settings_file() -> PathBuf {
    home().join("Library/Application Support/ConTroChuot/cai-dat.txt")
}

fn counter(kind: u32) -> u32 {
    unsafe { CGEventSourceCounterForEventType(0, kind) }
}

/// Đặt hình vuông side pixel có tâm tại (x, y) pixel; canh đúng ô pixel để không nhòe.
fn place(layer: Id, screen: &Rect, side: usize, x: f64, y: f64) {
    let side = side as f64;
    let (left, top, s) = ((x - side / 2.0).round_ties_even() / PX - screen.x, (y - side / 2.0).round_ties_even() / PX - screen.y, side / PX);
    send!(layer, "setFrame:", rect(left, screen.h - top - s, s, s));
}

// ---------- Menu ----------

struct Menu {
    status: Id,
    skins: Vec<Id>,
    sizes: Vec<Id>,
    pause: Id,
    dot: Id,
    prints: Id,
    sound: Id,
}

pub fn set_title(o: Id, s: &str) {
    send!(o, "setTitle:", send!(string(s), "autorelease"));
}

fn item(menu: Id, handler: Id, title: &str, t: isize) -> Id {
    let i = send!(send!(class("NSMenuItem"), "alloc"), "initWithTitle:action:keyEquivalent:", string(title), sel!("menu:"), string(""));
    send!(i, "setTarget:", handler);
    send!(i, "setTag:", t);
    send!(menu, "addItem:", i);
    i
}

fn submenu(menu: Id, title: &str) -> Id {
    let (i, sub) = (item(menu, NIL, title, 0), new("NSMenu"));
    send!(i, "setSubmenu:", sub);
    send!(i, "setAction:", NIL);
    sub
}

fn separator(menu: Id) {
    send!(menu, "addItem:", send!(class("NSMenuItem"), "separatorItem"));
}

impl Menu {
    fn build(handler: Id) -> Menu {
        let status = send!(send!(send!(class("NSStatusBar"), "systemStatusBar"), "statusItemWithLength:", -1.0f64), "retain");
        let menu = new("NSMenu");
        item(menu, handler, "Mở bảng điều khiển", tag::OPEN);
        separator(menu);
        let (animals, scale) = (submenu(menu, "Con vật"), submenu(menu, "Kích thước"));
        let skins = skins::ALL.iter().zip(tag::SKIN..).map(|(s, t)| item(animals, handler, s.name, t)).collect();
        let sizes = SIZES.iter().map(|&s| item(scale, handler, &format!("{s}%"), tag::SIZE + s as isize)).collect();
        let prints = item(menu, handler, "Để lại dấu chân", tag::PRINTS);
        let sound = item(menu, handler, "Kêu khi bấm chuột", tag::SOUND);
        let dot = item(menu, handler, "Đổi con trỏ thành chấm đen", tag::DOT);
        separator(menu);
        let pause = item(menu, handler, "Tạm dừng", tag::PAUSE);
        item(menu, handler, "Thoát hẳn", tag::QUIT);
        send!(status, "setMenu:", menu);
        Menu { status, skins, sizes, pause, dot, prints, sound }
    }
}

/// Phím tắt quen thuộc khi cửa sổ điều khiển đang mở: Command W, M, Q.
fn build_shortcuts(ns_app: Id, handler: Id) {
    let bar = new("NSMenu");
    let menu = submenu(bar, "Con Trỏ Chuột");
    let (close, small, quit) = (item(menu, NIL, "Đóng cửa sổ", 0), item(menu, NIL, "Thu nhỏ", 0), item(menu, handler, "Thoát hẳn", tag::QUIT));
    send!(close, "setAction:", sel!("performClose:"));
    send!(small, "setAction:", sel!("performMiniaturize:"));
    for (i, key) in [(close, "w"), (small, "m"), (quit, "q")] {
        send!(i, "setKeyEquivalent:", string(key));
    }
    send!(ns_app, "setMainMenu:", bar);
}
