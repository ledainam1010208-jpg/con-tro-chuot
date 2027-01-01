//! Cửa sổ điều khiển, cùng bố cục và màu với ControlWindow.xaml của bản Windows. Nút, công tắc và thanh trượt là loại gốc của macOS,
//! chỉ vẽ lại hình, nên bàn phím và VoiceOver dùng được như thường. Mọi thay đổi đi qua App::choose, nơi giữ trạng thái thật.
//! Đóng cửa sổ là bỏ hết nội dung và luồng vẽ để trả lại bộ nhớ; mở lại thì dựng mới.

use super::app::{self, add_layer, app, every, guard, hide, on_own_scroll, tag, without_animation, SIZES};
use super::objc::*;
use super::startup;
use crate::renderer::Renderer;
use crate::rig::{self, Pose};
use crate::sitter::{track, Sitter, HEIGHT, TRACK_COUNT};
use crate::skins::{Who, ALL};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};

const SCALE: f64 = 2.0; // luôn vẽ cho màn Retina, như con vật ngoài màn hình
const W: f64 = 844.0;
const H: f64 = 626.0;
const HOUSE_H: f64 = 292.0;
const SEAT_TOP: f64 = 100.0;
const SEAT_H: f64 = 246.0;
const SEAT_W: f64 = (W - 48.0) / ALL.len() as f64;
const FEET_Y: f64 = 238.0;
const RIGHT: f64 = 392.0;
const WIDE: f64 = W - 36.0 - RIGHT;

const INK: u32 = 0x16322E;
const INK_SOFT: u32 = 0x4A635E;
const AMBER: u32 = 0xBF720C;
const OFF: u32 = 0x84988F;
const WHITE: u32 = 0xFFFFFF;

const LEFT: isize = 0;
// Hai loại chip đánh số căn giữa và căn phải ngược nhau
const MIDDLE: isize = if cfg!(target_arch = "aarch64") { 1 } else { 2 };
const END: isize = if cfg!(target_arch = "aarch64") { 2 } else { 1 };

const RECT_DRAW: &str = "v@:{CGRect={CGPoint=dd}{CGSize=dd}}";

#[derive(Clone, Copy, PartialEq)]
enum What {
    Pause,
    Seat(usize),
    Switch(usize),
    Quit,
}

struct Switch {
    name: &'static str,
    more: Option<[&'static str; 2]>,
    tag: isize,
    top: f64,
    height: f64,
}

const SWITCHES: [Switch; 4] = [
    Switch { name: "Để lại dấu chân khi chạy", more: None, tag: tag::PRINTS, top: 372.0, height: 26.0 },
    Switch { name: "Kêu khi bấm chuột", more: None, tag: tag::SOUND, top: 414.0, height: 26.0 },
    Switch { name: "Đổi con trỏ thành chấm đen", more: Some(["Con trỏ thành một chấm nhỏ như trong video.", "Đang thử nghiệm trên Mac, tắt đi là con trỏ cũ trở lại."]), tag: tag::DOT, top: 456.0, height: 54.0 },
    Switch { name: "Tự chạy khi mở máy", more: None, tag: tag::STARTUP, top: 526.0, height: 26.0 },
];

struct View {
    id: Id,
    what: What,
    frame: Rect,
    round: f64,
}

/// Kiểu chữ. lift: phần macOS chừa thêm trên đầu chữ so với bản Windows (tùy tệp phông), trừ đi để chữ nằm đúng chỗ.
struct Look {
    attributes: Id,
    lift: f64,
}

struct Looks {
    seat: Look,
    seat_on: Look,
    row: Look,
    more: Look,
    main: Look,
    quiet: Look,
    quiet_hover: Look,
    title: Look,
    small: Look,
    value: Look,
    warning: Look,
}

/// Con vật ngồi trong nhà. Hình được vẽ ở luồng của Painter.
struct Pet {
    layer: Id,
    sitter: Sitter,
    shown: f64,
    waiting: bool,
    buffer: Vec<u32>,
}

struct Job {
    who: usize,
    pose: Pose,
    pixels: Vec<u32>,
    size: usize,
}

/// Một luồng vẽ chung cho cả năm con: con vật ngoài màn hình vẫn mượt, và chỉ tốn một bộ đệm vẽ.
struct Painter {
    jobs: Sender<Job>,
    done: Receiver<Job>,
}

impl Painter {
    fn new() -> Painter {
        let (jobs, todo) = channel::<Job>();
        let (finished, done) = channel();
        let _ = std::thread::Builder::new().name("Vẽ con vật trong nhà".into()).stack_size(1 << 20).spawn(move || {
            let mut r = Renderer::new();
            for mut job in todo {
                rig::draw(&mut r, &job.pose, HEIGHT * SCALE);
                job.size = r.size;
                job.pixels.clear();
                job.pixels.extend_from_slice(&r.pixels);
                if finished.send(job).is_err() {
                    break;
                }
            }
        });
        Painter { jobs, done }
    }
}

/// Nội dung cửa sổ khi đang mở.
struct Content {
    views: Vec<View>,
    seats: Vec<Id>,
    switches: Vec<Id>,
    knobs: [Cell<f64>; 4],
    on: Cell<[bool; 4]>,
    headline: Id,
    size_text: Id,
    notice: Id,
    slider: Id,
    tracks: Vec<Vec<Id>>,
    pets: RefCell<Vec<Pet>>,
    painter: Painter,
}

#[derive(Default)]
pub struct Panel {
    window: OnceCell<Id>,
    looks: OnceCell<Looks>,
    texts: RefCell<HashMap<&'static str, Id>>,
    content: RefCell<Option<Rc<Content>>>,
    timer: Cell<Option<Id>>,
    last: Cell<f64>,
    hovered: Cell<Option<Id>>,
    bar: Cell<Rect>,
}

fn seat_x(i: usize) -> f64 {
    24.0 + SEAT_W * (i as f64 + 0.5)
}
fn inside(r: Rect, p: Point) -> bool {
    p.x >= r.x && p.x < r.x + r.w && p.y >= r.y && p.y < r.y + r.h
}
fn ns_app() -> Id {
    send!(class("NSApplication"), "sharedApplication")
}
fn outside(i: usize) -> bool {
    !app().paused.get() && ALL[i] == *app().skin.get()
}
fn repaint(view: Id) {
    send!(view, "setNeedsDisplay:", true);
}
fn temp_string(s: &str) -> Id {
    send!(string(s), "autorelease")
}

// ---------- Vẽ ----------

fn color(rgb: u32) -> Id {
    let of = |v: u32| (v & 255) as f64 / 255.0;
    send!(class("NSColor"), "colorWithSRGBRed:green:blue:alpha:", of(rgb >> 16), of(rgb >> 8), of(rgb), 1.0f64)
}

fn fill(rgb: u32, r: Rect, round: f64) {
    send!(color(rgb), "set");
    send!(send!(class("NSBezierPath"), "bezierPathWithRoundedRect:xRadius:yRadius:", r, round, round), "fill");
}

/// Be Vietnam Pro nằm trong gói ứng dụng; thiếu thì dùng phông hệ thống.
fn font(bold: bool, size: f64) -> Id {
    let f = send!(class("NSFont"), "fontWithName:size:", temp_string(if bold { "BeVietnamPro-SemiBold" } else { "BeVietnamPro-Regular" }), size);
    if !f.is_null() {
        f
    } else if bold {
        send!(class("NSFont"), "boldSystemFontOfSize:", size)
    } else {
        send!(class("NSFont"), "systemFontOfSize:", size)
    }
}

fn look(bold: bool, size: f64, rgb: u32, align: isize, underline: bool) -> Look {
    let (font, attributes, paragraph) = (font(bold, size), new("NSMutableDictionary"), temp("NSMutableParagraphStyle"));
    send!(paragraph, "setAlignment:", align);
    for (value, key) in [(font, "NSFont"), (color(rgb), "NSColor"), (paragraph, "NSParagraphStyle")] {
        send!(attributes, "setObject:forKey:", value, temp_string(key));
    }
    if underline {
        send!(attributes, "setObject:forKey:", send!(class("NSNumber"), "numberWithInteger:", 1isize), temp_string("NSUnderline"));
    }
    let line = get!(f64, font, "ascender") - get!(f64, font, "descender");
    Look { attributes, lift: get!(Point, temp_string("Con vật"), "sizeWithAttributes:", attributes).y - line }
}

// ---------- Hàm macOS gọi vào ----------

extern "C" fn yes(_: Id, _: Sel) -> bool {
    true
}
extern "C" fn yes_to(_: Id, _: Sel, _: Id) -> bool {
    true
}
extern "C" fn nothing(_: Id, _: Sel) {}
extern "C" fn on_draw(view: Id, _: Sel, _dirty: Rect) {
    guard(|| app().panel.with(view, |c, v| app().panel.paint(c, v)));
}
extern "C" fn on_ring(view: Id, _: Sel) {
    guard(|| app().panel.with(view, |_, v| fill(0, rect(0.0, 0.0, v.frame.w, v.frame.h), v.round)));
}
extern "C" fn ring_bounds(view: Id, _: Sel) -> Rect {
    let mut r = Rect::default();
    app().panel.with(view, |_, v| r = rect(0.0, 0.0, v.frame.w, v.frame.h));
    r
}
// macOS chỉ nhận bấm trên chữ của nút chọn và ô đánh dấu, nên tự nhận bấm để cả dòng, cả chỗ con vật ngồi đều bấm được.
extern "C" fn on_press(view: Id, _: Sel, _: Id) {
    send!(view, "setHighlighted:", true);
    repaint(view);
}
extern "C" fn on_release(view: Id, _: Sel, _: Id) {
    send!(view, "setHighlighted:", false);
    repaint(view);
    guard(|| {
        let p = &app().panel;
        let mut hit = false;
        p.with(view, |_, v| hit = inside(v.frame, p.pointer()));
        if hit {
            app().choose(get!(isize, view, "tag"));
        }
    });
}
extern "C" fn on_bar(_: Id, _: Sel, r: Rect, _flipped: bool) {
    guard(|| {
        app().panel.bar.set(r);
        fill(0xC3D0CA, rect(r.x, r.y + r.h / 2.0 - 2.0, r.w, 4.0), 2.0);
    });
}
/// Vạch chia và phần thanh bên trái núm vẽ cùng núm, vì chỉ lúc đó macOS mới cho biết núm nằm đâu.
extern "C" fn on_knob(_: Id, _: Sel, k: Rect) {
    guard(|| {
        let bar = app().panel.bar.get();
        let (x, y, from, step) = (k.x + k.w / 2.0, bar.y + bar.h / 2.0, bar.x + k.w / 2.0, (bar.w - k.w) / (SIZES.len() - 1) as f64);
        fill(AMBER, rect(bar.x, y - 2.0, x - bar.x, 4.0), 2.0);
        for i in 0..SIZES.len() {
            fill(OFF, rect(from + i as f64 * step - 0.5, y + 16.0, 1.0, 5.0), 0.0);
        }
        fill(WHITE, rect(x - 11.0, y - 11.0, 22.0, 22.0), 11.0);
        fill(AMBER, rect(x - 8.0, y - 8.0, 16.0, 16.0), 8.0);
    });
}

/// Hình vuông side điểm ảnh có tâm (x, y) trong căn nhà; lớp hình tính Y từ dưới lên.
fn put(layer: Id, pixels: &[u32], side: usize, x: f64, y: f64) {
    let s = side as f64 / SCALE;
    let snap = |v: f64| ((v - s / 2.0) * SCALE).round_ties_even() / SCALE;
    set_image(layer, pixels, side);
    send!(layer, "setFrame:", rect(snap(x), HOUSE_H - snap(y) - s, s, s));
}

impl Panel {
    fn content(&self) -> Option<Rc<Content>> {
        self.content.borrow().clone()
    }

    /// Chạy f nếu view là một nút của cửa sổ đang mở.
    fn with(&self, view: Id, f: impl FnOnce(&Content, &View)) {
        if let Some(c) = self.content() {
            if let Some(v) = c.views.iter().find(|v| v.id == view) {
                f(&c, v);
            }
        }
    }

    /// Chuỗi cố định được dùng lại nhiều lần nên giữ luôn, không tạo mới ở mỗi lần vẽ.
    fn text(&self, s: &'static str) -> Id {
        *self.texts.borrow_mut().entry(s).or_insert_with(|| string(s))
    }

    fn looks(&self) -> &Looks {
        self.looks.get_or_init(|| Looks {
            seat: look(false, 15.0, INK, MIDDLE, false),
            seat_on: look(true, 15.0, INK, MIDDLE, false),
            row: look(false, 15.0, INK, LEFT, false),
            more: look(false, 12.5, INK_SOFT, LEFT, false),
            main: look(true, 14.0, WHITE, MIDDLE, false),
            quiet: look(false, 13.0, INK, END, true),
            quiet_hover: look(false, 13.0, AMBER, END, true),
            title: look(true, 26.0, INK, LEFT, false),
            small: look(false, 13.0, INK_SOFT, LEFT, false),
            value: look(true, 15.0, INK, END, false),
            warning: look(false, 13.0, AMBER, LEFT, false),
        })
    }

    // ---------- Dựng cửa sổ ----------

    pub fn show(&self) {
        let window = *self.window.get_or_init(build_window);
        if self.content().is_none() {
            let c = self.build(window);
            *self.content.borrow_mut() = Some(Rc::new(c));
        }
        send!(window, "deminiaturize:", NIL);
        self.sync();
        if self.timer.get().is_none() {
            self.last.set(app().seconds());
            self.timer.set(Some(every(1.0 / 30.0, app().handler, sel!("panel:"))));
        }
        send!(ns_app(), "unhideWithoutActivation");
        send!(ns_app(), "activateIgnoringOtherApps:", true);
        send!(window, "makeKeyAndOrderFront:", NIL);
        send!(window, "orderFrontRegardless");
    }

    fn build(&self, window: Id) -> Content {
        let sheet = send!(send!(send!(class("ConTroChuotSheet"), "alloc"), "initWithFrame:", rect(0.0, 0.0, W, H)), "autorelease");
        let add = |view: Id| {
            send!(sheet, "addSubview:", view);
            send!(view, "release"); // từ đây tờ nền giữ
            view
        };

        // Căn nhà
        let house_view = add(send!(send!(class("NSView"), "alloc"), "initWithFrame:", rect(0.0, 0.0, W, HOUSE_H)));
        let house = temp("CALayer");
        send!(house_view, "setLayer:", house);
        send!(house_view, "setWantsLayer:", true);
        send!(house, "setMasksToBounds:", true);
        send!(house, "setContents:", send!(class("NSImage"), "imageNamed:", self.text("nen-nha"))); // tường và gạch bông, xuất từ Theme.xaml
        let tracks = ALL.iter().enumerate().map(|(i, s)| {
            (0..TRACK_COUNT).map(|k| {
                let (p, x, y, opacity) = track(s, k, SCALE);
                let layer = add_layer(house);
                put(layer, &p.pixels, p.size, seat_x(i) + x, FEET_Y - 4.0 + y);
                send!(layer, "setOpacity:", opacity as f32);
                layer
            }).collect()
        }).collect();
        let pets = ALL.iter().enumerate().map(|(i, s)| Pet { layer: add_layer(house), sitter: Sitter::new(s, i as i32 * 7 + 3), shown: -1.0, waiting: false, buffer: Vec::new() }).collect();

        // Chữ, nút, công tắc
        let label = |frame: Rect| {
            let l = send!(send!(class("NSTextField"), "wrappingLabelWithString:", temp_string("")), "retain");
            send!(l, "setSelectable:", false);
            send!(l, "setFrame:", frame);
            add(l)
        };
        let mut views = Vec::new();
        let mut button = |what: What, title: &'static str, kind: usize, t: isize, frame: Rect, round: f64| {
            let b = send!(send!(class("ConTroChuotButton"), "alloc"), "initWithFrame:", frame);
            send!(b, "setButtonType:", kind);
            send!(b, "setBordered:", false);
            send!(b, "setTitle:", self.text(title));
            send!(b, "setTag:", t);
            send!(b, "setTarget:", app().handler);
            send!(b, "setAction:", sel!("menu:"));
            views.push(View { id: b, what, frame, round });
            add(b)
        };
        const PUSH: usize = 7;
        const SWITCH: usize = 3;
        const RADIO: usize = 4;
        let headline = label(rect(36.0, 28.0, 588.0, 66.0));
        button(What::Pause, "Tạm dừng", PUSH, tag::PAUSE, rect(W - 36.0 - 124.0, 26.0, 124.0, 39.0), 19.5);
        let seats = ALL.iter().enumerate().map(|(i, s)| button(What::Seat(i), s.name, RADIO, tag::SKIN + i as isize, rect(24.0 + i as f64 * SEAT_W, SEAT_TOP, SEAT_W, SEAT_H), 10.0)).collect();

        self.say(label(rect(36.0, 372.0, 200.0, 20.0)), rect(36.0, 372.0, 200.0, 20.0), "Kích thước", &self.looks().row);
        let size_text = label(SIZE_TEXT);
        let slider = add(send!(send!(class("NSSlider"), "alloc"), "initWithFrame:", rect(34.0, 401.0, 304.0, 40.0)));
        send!(slider, "setCell:", temp("ConTroChuotSliderCell"));
        send!(slider, "setMinValue:", SIZES[0] as f64);
        send!(slider, "setMaxValue:", SIZES[SIZES.len() - 1] as f64);
        send!(slider, "setNumberOfTickMarks:", SIZES.len() as isize);
        send!(slider, "setAllowsTickMarkValuesOnly:", true);
        send!(slider, "setContinuous:", true);
        send!(slider, "setTarget:", app().handler);
        send!(slider, "setAction:", sel!("size:"));
        send!(slider, "setAccessibilityLabel:", self.text("Kích thước con vật, phần trăm"));
        let notice = label(NOTICE);

        let switches = SWITCHES.iter().enumerate().map(|(i, s)| {
            let b = button(What::Switch(i), s.name, SWITCH, s.tag, rect(RIGHT, s.top, WIDE, s.height), 8.0);
            if let Some(more) = s.more {
                send!(b, "setAccessibilityHelp:", temp_string(&more.join(" ")));
            }
            b
        }).collect();

        let foot = rect(36.0, 583.0, 640.0, 18.0);
        self.say(label(foot), foot, "Đóng cửa sổ này thì con vật vẫn chạy. Mở lại từ biểu tượng con vật trên thanh menu.", &self.looks().small);
        button(What::Quit, "Thoát hẳn", PUSH, tag::QUIT, rect(W - 36.0 - 70.0, 578.0, 70.0, 28.0), 8.0);
        send!(window, "setContentView:", sheet);
        Content { views, seats, switches, knobs: Default::default(), on: Cell::default(), headline, size_text, notice, slider, tracks, pets: RefCell::new(pets), painter: Painter::new() }
    }

    fn say(&self, label: Id, r: Rect, text: &str, look: &Look) {
        send!(label, "setFrame:", rect(r.x - 2.0, r.y - look.lift, r.w + 4.0, r.h + look.lift)); // NSTextField tự thụt vào 2 điểm mỗi bên
        let s = send!(send!(class("NSAttributedString"), "alloc"), "initWithString:attributes:", temp_string(text), look.attributes);
        send!(label, "setAttributedStringValue:", s);
        send!(s, "release");
    }

    /// Viết một dòng, y là mép trên của dòng như trong WPF.
    fn write(&self, s: &'static str, look: &Look, y: f64, w: f64) {
        send!(self.text(s), "drawInRect:withAttributes:", rect(0.0, y - look.lift, w, 40.0), look.attributes);
    }

    fn paint(&self, c: &Content, v: &View) {
        let (looks, w, h) = (self.looks(), v.frame.w, v.frame.h);
        let hovered = self.hovered.get() == Some(v.id);
        match v.what {
            What::Pause => {
                fill(if get!(bool, v.id, "isHighlighted") { 0x0C201D } else if hovered { 0x28504A } else { INK }, rect(0.0, 0.0, w, h), v.round);
                self.write(if app().paused.get() { "Tiếp tục" } else { "Tạm dừng" }, &looks.main, 10.0, w);
            }
            What::Seat(i) => {
                let mine = ALL[i] == *app().skin.get();
                self.write(ALL[i].name, if mine { &looks.seat_on } else { &looks.seat }, SEAT_H - 40.0, w);
                if mine {
                    fill(AMBER, rect(w / 2.0 - 18.0, SEAT_H - 17.0, 36.0, 3.0), 1.5);
                }
            }
            What::Switch(i) => {
                let s = &SWITCHES[i];
                self.write(s.name, &looks.row, if s.more.is_none() { (h - 20.0) / 2.0 } else { 0.0 }, WIDE - 66.0);
                for (line, y) in s.more.iter().flatten().zip([20.0, 36.0]) {
                    self.write(line, &looks.more, y, WIDE - 66.0);
                }
                let (x, y) = (WIDE - 46.0, h / 2.0 - 13.0);
                fill(if c.on.get()[i] { AMBER } else { OFF }, rect(x, y, 46.0, 26.0), 13.0);
                fill(WHITE, rect(x + 3.0 + 20.0 * c.knobs[i].get(), y + 3.0, 20.0, 20.0), 10.0);
            }
            What::Quit => self.write("Thoát hẳn", if hovered { &looks.quiet_hover } else { &looks.quiet }, 5.0, w),
        }
    }

    // ---------- Cập nhật ----------

    /// Đưa trạng thái thật lên cửa sổ.
    pub fn sync(&self) {
        let Some(c) = self.content() else { return };
        let (a, looks) = (app(), self.looks());
        let skin: Who = a.skin.get();
        let headline = if a.paused.get() { "Cả nhà đang nghỉ".into() } else { format!("{} đang chạy theo con trỏ của bạn", skin.name) };
        self.say(c.headline, rect(36.0, 28.0, 588.0, 66.0), &headline, &looks.title);
        self.say(c.size_text, SIZE_TEXT, &format!("{}%", a.size.get()), &looks.value);
        self.say(c.notice, NOTICE, a.problem.get().unwrap_or(""), &looks.warning);
        send!(c.slider, "setDoubleValue:", a.size.get() as f64);
        c.on.set([a.prints.get(), a.sound.get(), a.dot.get(), startup::enabled()]);
        for (i, &seat) in c.seats.iter().enumerate() {
            send!(seat, "setState:", (ALL[i] == *skin) as isize);
            send!(seat, "setAccessibilityHelp:", self.text(if outside(i) { "Đang chạy theo con trỏ" } else { "Đang ở nhà" }));
            c.tracks[i].iter().for_each(|&t| hide(t, !outside(i)));
        }
        for (&s, on) in c.switches.iter().zip(c.on.get()) {
            send!(s, "setState:", on as isize);
        }
        for v in &c.views {
            if v.what == What::Pause {
                send!(v.id, "setTitle:", self.text(if a.paused.get() { "Tiếp tục" } else { "Tạm dừng" }));
            }
            repaint(v.id);
        }
        repaint(c.slider); // núm nhảy vạch thì phần thanh đã đi qua cũng phải đổi màu
    }

    fn pointer(&self) -> Point {
        let p = self.window.get().map_or(Point { x: -1.0, y: -1.0 }, |&w| get!(Point, w, "mouseLocationOutsideOfEventStream"));
        Point { x: p.x, y: H - p.y }
    }

    fn closed(&self, window: Id) {
        if let Some(t) = self.timer.take() {
            send!(t, "invalidate");
        }
        // Bỏ nội dung để trả bộ nhớ: các nút, lớp hình, và luồng vẽ (tự dừng khi Painter bị bỏ).
        send!(window, "makeFirstResponder:", NIL);
        send!(window, "setContentView:", temp("NSView"));
        self.content.take();
        self.hovered.set(None);
        // Nhường bàn phím lại cho ứng dụng dùng trước đó, như Windows vẫn làm. Con vật không bị ẩn theo vì cửa sổ của nó đặt canHide = NO.
        send!(ns_app(), "hide:", NIL);
    }

    pub fn tick(&self) {
        let (Some(&window), Some(c)) = (self.window.get(), self.content()) else { return };
        if !get!(bool, window, "isVisible") && !get!(bool, window, "isMiniaturized") {
            return self.closed(window);
        }
        let now = app().seconds();
        const VISIBLE: usize = 2;
        if get!(usize, window, "occlusionState") & VISIBLE == 0 {
            self.last.set(now); // bị che hết hoặc đang thu nhỏ: khỏi vẽ
            return;
        }

        for ((knob, on), &view) in c.knobs.iter().zip(c.on.get()).zip(&c.switches) {
            let (at, want) = (knob.get(), if on { 1.0 } else { 0.0 });
            if at != want {
                knob.set(if (want - at).abs() < 0.28 { want } else { at + 0.28 * (want - at).signum() });
                repaint(view);
            }
        }
        let dt = (now - self.last.replace(now)).min(0.1);

        let p = self.pointer();
        let on_top = || get!(isize, class("NSWindow"), "windowNumberAtPoint:belowWindowWithWindowNumber:", get!(Point, class("NSEvent"), "mouseLocation"), 0isize) == get!(isize, window, "windowNumber");
        let hovered = if inside(rect(0.0, 0.0, W, H), p) && on_top() { c.views.iter().find(|v| inside(v.frame, p)).map(|v| v.id) } else { None };
        let was = self.hovered.replace(hovered);
        if was != hovered {
            was.into_iter().chain(hovered).for_each(repaint);
        }
        let focus = send!(window, "firstResponder");
        let still = get!(bool, send!(class("NSWorkspace"), "sharedWorkspace"), "accessibilityDisplayShouldReduceMotion");

        let pets = &mut *c.pets.borrow_mut();
        without_animation(|| {
            for job in c.painter.done.try_iter() {
                let pet = &mut pets[job.who];
                put(pet.layer, &job.pixels, job.size, seat_x(job.who), FEET_Y - HEIGHT * 0.5);
                pet.buffer = job.pixels;
                pet.waiting = false;
            }
            for (i, pet) in pets.iter_mut().enumerate() {
                let hover = hovered == Some(c.seats[i]) || focus == c.seats[i];
                pet.sitter.advance(dt, p.x - seat_x(i), p.y - (FEET_Y - HEIGHT * 0.65), hover, outside(i), still);
                let opacity = pet.sitter.opacity();
                if pet.shown != opacity {
                    pet.shown = opacity; // không đổi thì đừng bắt macOS ghép hình lại
                    send!(pet.layer, "setOpacity:", opacity as f32);
                    hide(pet.layer, pet.sitter.gone());
                }
                if pet.waiting {
                    continue;
                }
                if let Some(pose) = pet.sitter.take() {
                    pet.waiting = c.painter.jobs.send(Job { who: i, pose, pixels: std::mem::take(&mut pet.buffer), size: 0 }).is_ok();
                }
            }
        });
    }
}

const SIZE_TEXT: Rect = rect(236.0, 372.0, 100.0, 20.0);
const NOTICE: Rect = rect(36.0, 452.0, 300.0, 72.0);

/// Cửa sổ và các lớp nút tự vẽ: chỉ tạo một lần, nội dung thì dựng lại mỗi lần mở.
fn build_window() -> Id {
    define("NSView", "ConTroChuotSheet", &[
        ("isFlipped", yes as *const c_void, "B@:"), // tọa độ từ trên xuống như bản Windows
        ("scrollWheel:", on_own_scroll as *const c_void, "v@:@"),
    ]);
    define("NSButton", "ConTroChuotButton", &[
        ("isFlipped", yes as *const c_void, "B@:"),
        ("acceptsFirstMouse:", yes_to as *const c_void, "B@:@"),
        ("mouseDown:", on_press as *const c_void, "v@:@"),
        ("mouseUp:", on_release as *const c_void, "v@:@"),
        ("drawRect:", on_draw as *const c_void, RECT_DRAW),
        ("drawFocusRingMask", on_ring as *const c_void, "v@:"),
        ("focusRingMaskBounds", ring_bounds as *const c_void, "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
    ]);
    define("NSSliderCell", "ConTroChuotSliderCell", &[
        ("drawBarInside:flipped:", on_bar as *const c_void, "v@:{CGRect={CGPoint=dd}{CGSize=dd}}B"),
        ("drawKnob:", on_knob as *const c_void, RECT_DRAW),
        ("drawTickMarks", nothing as *const c_void, "v@:"),
    ]);
    const TITLED_CLOSABLE_MINI: usize = 1 | 2 | 4;
    const BUFFERED: usize = 2;
    let w = send!(send!(class("NSWindow"), "alloc"), "initWithContentRect:styleMask:backing:defer:", rect(0.0, 0.0, W, H), TITLED_CLOSABLE_MINI, BUFFERED, false);
    send!(w, "setReleasedWhenClosed:", false); // đóng chỉ là cất đi
    app::set_title(w, "Con Trỏ Chuột");
    send!(w, "setAppearance:", send!(class("NSAppearance"), "appearanceNamed:", temp_string("NSAppearanceNameAqua")));
    send!(w, "setBackgroundColor:", color(0xF7F9F5));
    send!(w, "center");
    w
}
