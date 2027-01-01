//! Cửa sổ có căn nhà và các con vật, dùng cho bảng điều khiển và bộ cài. Nút, công tắc và thanh trượt là loại gốc của Windows,
//! chỉ vẽ lại hình: chúng lo bàn phím, tiêu điểm và trình đọc màn hình, còn hình thì chép từ khung vẽ chung của cửa sổ.

use super::draw::*;
use super::{wide, ICON};
use crate::painter::{Job, Painter};
use crate::sitter::{track, Sitter, HEIGHT, TRACK_COUNT};
use crate::skins::ALL;
use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};
use std::time::Instant;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetFocus, IsWindowEnabled};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Hình dáng của một món trong cửa sổ.
pub enum Face {
    Text(Look),
    /// Nút chính, tròn hai đầu.
    Main,
    /// Nút phụ, chữ gạch chân.
    Quiet,
    /// Công tắc: cả dòng bấm được. Kèm các dòng giải thích.
    Switch(&'static [&'static str]),
    /// Chỗ ngồi của con vật thứ mấy.
    Seat(usize),
    /// Thanh trượt: các nấc.
    Slider(&'static [i32]),
}

pub struct Item {
    pub id: u16,
    pub face: Face,
    /// trái, trên, rộng, cao
    pub at: [f64; 4],
    /// Chữ hiện ra; cũng là tên cho trình đọc màn hình, trừ khi có spoken.
    pub text: RefCell<String>,
    spoken: Option<&'static str>,
    pub on: Cell<bool>,
    knob: Cell<f64>,
    window: Cell<HWND>,
}

pub fn item(id: u16, face: Face, at: [f64; 4], text: &str) -> Item {
    Item { id, face, at, text: RefCell::new(text.into()), spoken: None, on: Cell::new(false), knob: Cell::new(0.0), window: Cell::new(null_mut()) }
}

impl Item {
    /// Tên đọc lên khác với chữ hiện ra.
    pub fn spoken(self, name: &'static str) -> Item {
        Item { spoken: Some(name), ..self }
    }
}

/// Bố cục cửa sổ.
pub struct Plan {
    pub title: &'static str,
    pub w: f64,
    pub h: f64,
    pub house_h: f64,
    pub house_rise: f64,
    pub feet: f64,
    pub seat_from: f64,
    pub seed: fn(usize) -> i32,
    pub items: Vec<Item>,
}

/// Nơi nhận thao tác của người dùng.
pub trait Owner {
    /// Một nút vừa được bấm.
    fn pressed(&self, form: &Form, id: u16);
    fn slid(&self, _value: i32) {}
    /// Con vật thứ i đang ở ngoài chạy theo chuột.
    fn outside(&self, _i: usize) -> bool {
        false
    }
    /// Cửa sổ vừa đóng, form sắp bị bỏ.
    fn closed(&self);
}

struct Pet {
    sitter: Sitter,
    pixels: Vec<u32>,
    spare: Vec<u32>, // bộ đệm luân phiên: hình cũ vẫn hiện trong lúc chờ hình mới
    size: usize,
    waiting: bool,
    shown: f64,
}

/// Một dấu chân dưới chỗ ngồi: hình, cạnh, lệch ngang, lệch dọc, độ đậm.
type Mark = (Vec<u32>, usize, f64, f64, f64);

/// Các khung vẽ theo đúng độ phân giải hiện tại.
struct Layers {
    base: Canvas,  // mọi thứ trừ con vật
    front: Canvas, // base có thêm con vật, chép thẳng ra màn hình
    tracks: Vec<Vec<Mark>>,
}

pub struct Form {
    pub window: HWND,
    plan: Plan,
    owner: &'static dyn Owner,
    layers: RefCell<Layers>, // bỏ trước gdi
    gdi: Gdi,
    pets: RefCell<Vec<Pet>>,
    painter: Painter,
    scale: Cell<f64>,
    hovered: Cell<HWND>,
    clock: Instant,
    last: Cell<f64>,
}

const TIMER: usize = 1;
const TBM_GETPOS: u32 = WM_USER;
const WM_RESTYLE: u32 = WM_APP + 20;

fn layers(plan: &Plan, scale: f64) -> Layers {
    let canvas = || Canvas::new(plan.w, plan.h, scale);
    let tracks = ALL.iter().map(|s| (0..TRACK_COUNT).map(|k| {
        let (p, x, y, opacity) = track(s, k, scale);
        (p.pixels, p.size, x, y, opacity)
    }).collect()).collect();
    Layers { base: canvas(), front: canvas(), tracks }
}

fn form(window: HWND) -> Option<&'static Form> {
    unsafe { (GetWindowLongPtrW(window, GWLP_USERDATA) as *const Form).as_ref() }
}

impl Form {
    /// Mở cửa sổ giữa màn hình đang có con trỏ. Form sống tới khi cửa sổ đóng.
    pub fn open(plan: Plan, owner: &'static dyn Owner) -> &'static Form {
        unsafe {
            let instance = GetModuleHandleW(null());
            let class = wide("ConTroChuotCuaSo");
            let icon = |metric| {
                let mut i = null_mut();
                LoadIconMetric(instance, ICON, metric, &mut i);
                i
            };
            InitCommonControlsEx(&INITCOMMONCONTROLSEX { dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: ICC_BAR_CLASSES | ICC_STANDARD_CLASSES });
            static ONCE: std::sync::Once = std::sync::Once::new(); // biểu tượng nạp một lần, dùng mãi
            ONCE.call_once(|| {
                RegisterClassExW(&WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(procedure), hInstance: instance, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(null_mut(), IDC_ARROW), hIcon: icon(LIM_LARGE), hIconSm: icon(LIM_SMALL),
                    ..Default::default()
                });
            });
            let (mut at, mut info) = (POINT::default(), MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() });
            GetCursorPos(&mut at);
            let monitor = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
            GetMonitorInfoW(monitor, &mut info);
            let (mut dpi, mut same) = (96, 96);
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same);
            const STYLE: u32 = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
            let scale = dpi as f64 / 96.0;
            let mut r = RECT { left: 0, top: 0, right: (plan.w * scale).round() as i32, bottom: (plan.h * scale).round() as i32 };
            AdjustWindowRectExForDpi(&mut r, STYLE, 0, 0, dpi);
            let (w, h, area) = (r.right - r.left, r.bottom - r.top, info.rcWork);
            let (x, y) = ((area.left + area.right - w) / 2, ((area.top + area.bottom - h) / 2).max(area.top));
            let window = CreateWindowExW(0, class.as_ptr(), wide(plan.title).as_ptr(), STYLE, x, y, w, h, null_mut(), null_mut(), instance, null());

            let gdi = Gdi::open();
            let pets = (0..ALL.len()).map(|i| Pet { sitter: Sitter::new(&ALL[i], (plan.seed)(i)), pixels: Vec::new(), spare: Vec::new(), size: 0, waiting: false, shown: -1.0 }).collect();
            let f: &'static Form = Box::leak(Box::new(Form {
                window, layers: RefCell::new(layers(&plan, scale)), plan, owner, gdi, pets: RefCell::new(pets), painter: Painter::new(), scale: Cell::new(scale), hovered: Cell::new(null_mut()), clock: Instant::now(), last: Cell::new(0.0),
            }));
            SetWindowLongPtrW(window, GWLP_USERDATA, f as *const Form as isize);
            f.make_controls(instance);
            f.place();
            SetTimer(window, TIMER, 31, None);
            f
        }
    }

    pub fn show(&self) {
        unsafe {
            ShowWindow(self.window, if IsIconic(self.window) != 0 { SW_RESTORE } else { SW_SHOW });
            SetForegroundWindow(self.window);
        }
    }

    pub fn find(&self, id: u16) -> Option<&Item> {
        self.plan.items.iter().find(|i| i.id == id)
    }

    fn of(&self, window: HWND) -> Option<&Item> {
        self.plan.items.iter().find(|i| i.window.get() == window)
    }

    unsafe fn make_controls(&self, instance: HINSTANCE) {
        for i in &self.plan.items {
            let (class, style) = match i.face {
                Face::Text(_) => ("STATIC", 0),
                Face::Main | Face::Quiet => ("BUTTON", BS_PUSHBUTTON as u32 | WS_TABSTOP | WS_GROUP),
                Face::Switch(_) => ("BUTTON", BS_AUTOCHECKBOX as u32 | WS_TABSTOP | WS_GROUP),
                Face::Seat(n) => ("BUTTON", BS_AUTORADIOBUTTON as u32 | if n == 0 { WS_TABSTOP | WS_GROUP } else { 0 }),
                Face::Slider(_) => ("msctls_trackbar32", TBS_HORZ | TBS_FIXEDLENGTH | WS_TABSTOP | WS_GROUP),
            };
            let text = wide(i.spoken.unwrap_or(&i.text.borrow()));
            let w = CreateWindowExW(0, wide(class).as_ptr(), text.as_ptr(), WS_CHILD | WS_VISIBLE | style, 0, 0, 0, 0, self.window, i.id as usize as HMENU, instance, null());
            i.window.set(w);
            SetWindowSubclass(w, Some(control), 1, self as *const Form as usize);
            if let Face::Slider(steps) = i.face {
                let step = (steps[1] - steps[0]) as isize;
                SendMessageW(w, TBM_SETRANGEMIN, 0, steps[0] as isize);
                SendMessageW(w, TBM_SETRANGEMAX, 0, steps[steps.len() - 1] as isize);
                SendMessageW(w, TBM_SETLINESIZE, 0, step);
                SendMessageW(w, TBM_SETPAGESIZE, 0, step);
            }
        }
    }

    fn px(&self, v: f64) -> i32 {
        (v * self.scale.get()).round() as i32
    }

    /// Đặt các nút theo độ phân giải hiện tại.
    fn place(&self) {
        for i in &self.plan.items {
            let [x, y, w, h] = i.at;
            let (l, t) = (self.px(x), self.px(y));
            unsafe { SetWindowPos(i.window.get(), null_mut(), l, t, self.px(x + w) - l, self.px(y + h) - t, SWP_NOZORDER | SWP_NOACTIVATE) };
            if let Face::Slider(_) = i.face {
                unsafe { SendMessageW(i.window.get(), TBM_SETTHUMBLENGTH, self.px(26.0) as usize, 0) };
            }
        }
        self.update();
    }

    // ---------- Đổi nội dung, gọi update() sau khi xong ----------

    pub fn set_text(&self, id: u16, text: &str) {
        let Some(i) = self.find(id) else { return };
        if *i.text.borrow() != text {
            *i.text.borrow_mut() = text.into();
            if i.spoken.is_none() {
                unsafe { SetWindowTextW(i.window.get(), wide(text).as_ptr()) };
            }
        }
    }
    pub fn set_on(&self, id: u16, on: bool) {
        let Some(i) = self.find(id) else { return };
        i.on.set(on);
        unsafe { SendMessageW(i.window.get(), BM_SETCHECK, on as usize, 0) };
        // Phím Tab đi vào nhóm con vật thì dừng ở con đang chọn.
        if let Face::Seat(_) = i.face {
            let style = unsafe { GetWindowLongPtrW(i.window.get(), GWL_STYLE) } & !(WS_TABSTOP as isize);
            unsafe { SetWindowLongPtrW(i.window.get(), GWL_STYLE, style | if on { WS_TABSTOP as isize } else { 0 }) };
        }
    }
    pub fn set_value(&self, id: u16, value: i32) {
        let Some(i) = self.find(id) else { return };
        unsafe { SendMessageW(i.window.get(), TBM_SETPOS, 1, value as isize) };
    }
    pub fn enable(&self, id: u16, on: bool) {
        let Some(i) = self.find(id) else { return };
        unsafe { EnableWindow(i.window.get(), on as i32) };
    }

    // ---------- Vẽ ----------

    /// Vẽ lại mọi thứ và đưa lên màn hình.
    pub fn update(&self) {
        {
            let l = &mut *self.layers.borrow_mut();
            l.base.fill(PAPER, [0.0, 0.0, self.plan.w, self.plan.h], 0.0);
            l.base.house(&self.gdi, self.plan.house_rise, self.plan.house_h);
            self.plan.items.iter().for_each(|i| self.paint(&l.base, i));
            l.front.copy_rows(&l.base, 0, l.base.h);
        }
        self.paint_pets();
        unsafe { RedrawWindow(self.window, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN) };
    }

    fn paint(&self, c: &Canvas, i: &Item) {
        let (g, [x, y, w, h], window) = (&self.gdi, i.at, i.window.get());
        let text = i.text.borrow();
        let hovered = self.hovered.get() == window;
        match i.face {
            Face::Text(look) => c.paragraph(g, &text, &look, x, y, w),
            Face::Main => {
                let pressed = unsafe { SendMessageW(window, BM_GETSTATE, 0, 0) } as u32 & BST_PUSHED != 0;
                let rgb = if unsafe { IsWindowEnabled(window) } == 0 { OFF } else if pressed { 0x0C201D } else if hovered { 0x28504A } else { INK };
                c.fill(rgb, i.at, h / 2.0);
                c.line(g, &text, &look(14.0, true, WHITE, Align::Middle), x, y + 10.0, w);
            }
            Face::Quiet => c.line(g, &text, &Look { underline: true, ..look(13.0, false, if hovered { AMBER } else { INK }, Align::Right) }, x, y + 6.0, w),
            Face::Switch(more) => {
                c.line(g, &text, &look(15.0, false, INK, Align::Left), x, if more.is_empty() { y + (h - 19.0) / 2.0 } else { y }, w - 66.0);
                for (n, line) in more.iter().enumerate() {
                    c.line(g, line, &look(12.5, false, INK_SOFT, Align::Left), x, y + 20.0 + 16.0 * n as f64, w - 66.0);
                }
                let (left, top) = (x + w - 46.0, y + h / 2.0 - 13.0);
                c.fill(if i.on.get() { AMBER } else { OFF }, [left, top, 46.0, 26.0], 13.0);
                c.fill(WHITE, [left + 3.0 + 20.0 * i.knob.get(), top + 3.0, 20.0, 20.0], 10.0);
            }
            Face::Seat(_) => {
                c.line(g, &text, &look(15.0, i.on.get(), INK, Align::Middle), x, y + h - 40.0, w);
                if i.on.get() {
                    c.fill(AMBER, [x + w / 2.0 - 18.0, y + h - 17.0, 36.0, 3.0], 1.5);
                }
            }
            Face::Slider(steps) => {
                let value = unsafe { SendMessageW(window, TBM_GETPOS, 0, 0) } as f64;
                let (from, to, mid) = (x + 11.0, x + w - 11.0, y + 13.0); // tâm núm ở hai đầu
                let (low, high) = (steps[0] as f64, steps[steps.len() - 1] as f64);
                let knob = from + (to - from) * (value - low) / (high - low);
                c.fill(0xC3D0CA, [x, mid - 2.0, w, 4.0], 2.0);
                c.fill(AMBER, [x, mid - 2.0, knob - x, 4.0], 2.0);
                for &s in steps {
                    c.fill(OFF, [from + (to - from) * (s as f64 - low) / (high - low) - 0.5, y + 29.0, 1.0, 5.0], 0.0);
                }
                c.fill(WHITE, [knob - 11.0, mid - 11.0, 22.0, 22.0], 11.0);
                c.fill(AMBER, [knob - 8.0, mid - 8.0, 16.0, 16.0], 8.0);
            }
        }
        const HIDE_FOCUS: isize = 1;
        if unsafe { GetFocus() == window && SendMessageW(window, WM_QUERYUISTATE, 0, 0) & HIDE_FOCUS == 0 } {
            match i.face {
                Face::Seat(_) => c.ring(INK, [x + 8.0, y, w - 16.0, h - 2.0], 10.0),
                _ => c.ring(INK, [x - 6.0, y - 4.0, w + 12.0, h + 8.0], 8.0),
            }
        }
    }

    fn seat_x(&self, i: usize) -> f64 {
        let p = &self.plan;
        p.seat_from + (p.w - 2.0 * p.seat_from) / ALL.len() as f64 * (i as f64 + 0.5)
    }

    /// Chồng các con vật (và dấu chân của con đang ra ngoài) lên nền.
    fn paint_pets(&self) {
        let (l, p) = (&mut *self.layers.borrow_mut(), &self.plan);
        let bottom = (p.house_h * self.scale.get()).round() as i32;
        l.front.copy_rows(&l.base, 0, bottom);
        for (i, tracks) in l.tracks.iter().enumerate().filter(|(i, _)| self.owner.outside(*i)) {
            for (pixels, size, x, y, opacity) in tracks {
                l.front.blend(pixels, *size, self.seat_x(i) + x, p.feet - 4.0 + y, *opacity, p.house_h);
            }
        }
        for (i, pet) in self.pets.borrow().iter().enumerate().filter(|(_, pet)| pet.size > 0 && pet.shown > 0.0) {
            l.front.blend(&pet.pixels, pet.size, self.seat_x(i), p.feet - HEIGHT * 0.5, pet.shown, p.house_h);
        }
    }

    fn tick(&self) {
        unsafe {
            let now = self.clock.elapsed().as_secs_f64();
            let dt = (now - self.last.replace(now)).min(0.1);
            if IsWindowVisible(self.window) == 0 || IsIconic(self.window) != 0 {
                return;
            }
            let mut at = POINT::default();
            GetCursorPos(&mut at);
            let under = WindowFromPoint(at);
            ScreenToClient(self.window, &mut at);
            let (x, y) = (at.x as f64 / self.scale.get(), at.y as f64 / self.scale.get());

            let mut changed = self.hovered.replace(under) != under;
            for i in &self.plan.items {
                let (knob, to) = (i.knob.get(), if i.on.get() { 1.0 } else { 0.0 });
                if knob != to {
                    i.knob.set(if (to - knob).abs() < 0.28 { to } else { knob + 0.28 * (to - knob).signum() });
                    changed |= matches!(i.face, Face::Switch(_));
                }
            }

            let mut motion = 1i32;
            SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut motion as *mut i32 as *mut _, 0);
            let (focus, mut moved) = (GetFocus(), false);
            let pets = &mut *self.pets.borrow_mut();
            for job in self.painter.done.try_iter() {
                let pet = &mut pets[job.who];
                pet.spare = std::mem::replace(&mut pet.pixels, job.pixels);
                (pet.size, pet.waiting, moved) = (job.size, false, true);
            }
            for (i, pet) in pets.iter_mut().enumerate() {
                let seat = self.plan.items.iter().find(|it| matches!(it.face, Face::Seat(n) if n == i)).map_or(null_mut(), |it| it.window.get());
                let noticed = !seat.is_null() && (under == seat || focus == seat);
                pet.sitter.advance(dt, x - self.seat_x(i), y - (self.plan.feet - HEIGHT * 0.65), noticed, self.owner.outside(i), motion == 0);
                let opacity = if pet.sitter.gone() { 0.0 } else { pet.sitter.opacity() };
                moved |= std::mem::replace(&mut pet.shown, opacity) != opacity;
                if !pet.waiting {
                    if let Some(pose) = pet.sitter.take() {
                        pet.waiting = self.painter.jobs.send(Job { who: i, pose, height: HEIGHT * self.scale.get(), pixels: std::mem::take(&mut pet.spare), size: 0 }).is_ok();
                    }
                }
            }
            if changed || moved {
                self.refresh(changed);
            }
        }
    }

    fn refresh(&self, all: bool) {
        unsafe { PostMessageW(self.window, WM_RESTYLE, all as usize, 0) };
    }

    fn rescale(&self, dpi: u32, r: &RECT) {
        let scale = dpi as f64 / 96.0;
        self.scale.set(scale);
        *self.layers.borrow_mut() = layers(&self.plan, scale);
        self.pets.borrow_mut().iter_mut().for_each(|p| p.sitter.forget());
        unsafe { SetWindowPos(self.window, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE) };
        self.place();
    }

    /// Chép phần của cửa sổ con (hoặc cả cửa sổ) từ khung vẽ chung.
    unsafe fn expose(&self, window: HWND, to: HDC) {
        let mut r = RECT::default();
        GetClientRect(window, &mut r);
        let mut at = POINT::default();
        MapWindowPoints(window, self.window, &mut at, 1);
        self.layers.borrow().front.show(to, r.right, r.bottom, at.x, at.y);
    }

    unsafe fn on_paint(&self, window: HWND) {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(window, &mut ps);
        self.expose(window, dc);
        EndPaint(window, &ps);
    }
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let Some(f) = form(window) else { return DefWindowProcW(window, message, w, l) };
    match message {
        WM_PAINT => f.on_paint(window),
        WM_ERASEBKGND => return 1,
        WM_TIMER => f.tick(),
        WM_RESTYLE => {
            if w != 0 {
                f.update();
            } else {
                f.paint_pets();
                let r = RECT { left: 0, top: 0, right: f.px(f.plan.w), bottom: f.px(f.plan.house_h) };
                RedrawWindow(window, &r, null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
            }
        }
        WM_COMMAND if l != 0 && (w >> 16) as u32 == BN_CLICKED => f.owner.pressed(f, w as u16),
        WM_HSCROLL if l != 0 => {
            let bar = l as HWND;
            if let Some(Face::Slider(steps)) = f.of(bar).map(|i| &i.face) {
                let at = SendMessageW(bar, TBM_GETPOS, 0, 0) as i32;
                let near = steps.iter().copied().min_by_key(|s| (s - at).abs()).unwrap_or(at);
                SendMessageW(bar, TBM_SETPOS, 1, near as isize);
                f.owner.slid(near);
                f.update();
            }
        }
        WM_DPICHANGED => f.rescale((w & 0xFFFF) as u32, &*(l as *const RECT)),
        WM_NCDESTROY => {
            SetWindowLongPtrW(window, GWLP_USERDATA, 0);
            f.owner.closed();
            drop(Box::from_raw(f as *const Form as *mut Form));
            return DefWindowProcW(window, message, w, l);
        }
        _ => return DefWindowProcW(window, message, w, l),
    }
    0
}

/// Thủ tục chen vào các nút gốc: giữ hành vi, thay cách vẽ.
unsafe extern "system" fn control(window: HWND, message: u32, w: WPARAM, l: LPARAM, _id: usize, _data: usize) -> LRESULT {
    let Some(f) = form(GetParent(window)) else { return DefSubclassProc(window, message, w, l) };
    match message {
        WM_PAINT => f.on_paint(window),
        WM_PRINTCLIENT => f.expose(window, w as HDC),
        WM_ERASEBKGND => return 1,
        WM_SETCURSOR => {
            SetCursor(LoadCursorW(null_mut(), IDC_HAND));
            return 1;
        }
        // Những thông báo này làm nút gốc tự vẽ đè lên hình của mình: tạm coi như đang ẩn để nó không vẽ, rồi tự vẽ lại.
        BM_SETSTATE | BM_SETCHECK | BM_SETSTYLE | WM_SETFOCUS | WM_KILLFOCUS | WM_ENABLE | WM_SETTEXT | WM_UPDATEUISTATE | TBM_SETPOS => {
            let style = GetWindowLongPtrW(window, GWL_STYLE);
            SetWindowLongPtrW(window, GWL_STYLE, style & !(WS_VISIBLE as isize));
            let out = DefSubclassProc(window, message, w, l);
            let now = GetWindowLongPtrW(window, GWL_STYLE);
            SetWindowLongPtrW(window, GWL_STYLE, now | (style & WS_VISIBLE as isize));
            f.refresh(true);
            return out;
        }
        _ => return DefSubclassProc(window, message, w, l),
    }
    0
}

