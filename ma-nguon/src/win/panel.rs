//! Bảng điều khiển. Mọi thay đổi có tác dụng ngay và đi qua App::choose, nơi giữ trạng thái thật.
//! Đóng cửa sổ là bỏ hẳn nó để trả bộ nhớ; con vật vẫn chạy.

use super::app::{app, tag, NAME};
use super::draw::*;
use super::form::{item, Face, Form, Item, Owner, Plan};
use super::installer;
use crate::choices::SIZES;
use crate::skins::ALL;
use std::cell::Cell;

const HEADLINE: u16 = 2001;
const SIZE_NAME: u16 = 2002;
const SIZE_TEXT: u16 = 2003;
const SLIDER: u16 = 2004;
const NOTICE: u16 = 2005;
const FOOT: u16 = 2006;

const W: f64 = 844.0;
const RIGHT: f64 = 392.0;
const WIDE: f64 = W - 36.0 - RIGHT;
const SEAT_W: f64 = (W - 48.0) / ALL.len() as f64;

#[derive(Default)]
pub struct Panel {
    form: Cell<Option<&'static Form>>,
}

fn items() -> Vec<Item> {
    let text = |size, bold, rgb, align| Face::Text(look(size, bold, rgb, align));
    let mut all = vec![
        item(HEADLINE, text(26.0, true, INK, Align::Left), [36.0, 28.0, 588.0, 66.0], ""),
        item(tag::PAUSE, Face::Main, [W - 36.0 - 124.0, 26.0, 124.0, 39.0], "Tạm dừng"),
    ];
    all.extend(ALL.iter().enumerate().map(|(i, s)| item(tag::SKIN + i as u16, Face::Seat(i), [24.0 + i as f64 * SEAT_W, 100.0, SEAT_W, 246.0], s.name)));
    all.extend([
        item(SIZE_NAME, text(15.0, false, INK, Align::Left), [36.0, 372.0, 200.0, 20.0], "Kích thước").spoken("Kích thước con vật"),
        item(SLIDER, Face::Slider(&SIZES), [36.0, 403.0, 300.0, 34.0], ""),
        item(SIZE_TEXT, text(15.0, true, INK, Align::Right), [236.0, 372.0, 100.0, 20.0], ""),
        item(NOTICE, text(13.0, false, AMBER, Align::Left), [36.0, 455.0, 300.0, 66.0], ""),
        item(tag::PRINTS, Face::Switch(&[]), [RIGHT, 372.0, WIDE, 26.0], "Để lại dấu chân khi chạy"),
        item(tag::SOUND, Face::Switch(&[]), [RIGHT, 414.0, WIDE, 26.0], "Kêu khi bấm chuột"),
        item(tag::DOT, Face::Switch(&["Mũi tên và bàn tay thành một chấm nhỏ như trong video.", "Tắt đi là con trỏ cũ trở lại."]), [RIGHT, 456.0, WIDE, 54.0], "Đổi con trỏ thành chấm đen"),
        item(tag::STARTUP, Face::Switch(&[]), [RIGHT, 526.0, WIDE, 26.0], "Tự chạy khi mở máy"),
        item(FOOT, text(13.0, false, INK_SOFT, Align::Left), [36.0, 583.0, 640.0, 18.0], "Đóng cửa sổ này thì con vật vẫn chạy. Mở lại từ biểu tượng mèo cạnh đồng hồ."),
        item(tag::QUIT, Face::Quiet, [W - 36.0 - 70.0, 577.0, 70.0, 30.0], "Thoát hẳn"),
    ]);
    all
}

impl Panel {
    pub fn show(&'static self) {
        if self.form.get().is_none() {
            let plan = Plan { title: NAME, w: W, h: 626.0, house_h: 292.0, house_rise: 0.0, feet: 238.0, seat_from: 24.0, seed: |i| i as i32 * 7 + 3, items: items() };
            self.form.set(Some(Form::open(plan, self)));
            self.sync();
        }
        if let Some(f) = self.form.get() {
            f.show();
        }
    }

    pub fn window(&self) -> Option<windows_sys::Win32::Foundation::HWND> {
        self.form.get().map(|f| f.window)
    }

    /// Đưa trạng thái thật lên cửa sổ.
    pub fn sync(&self) {
        let Some(f) = self.form.get() else { return };
        let a = app();
        let skin = a.skin.get();
        f.set_text(HEADLINE, &if a.paused.get() { "Cả nhà đang nghỉ".into() } else { format!("{} đang chạy theo con trỏ của bạn", skin.name) });
        f.set_text(tag::PAUSE, if a.paused.get() { "Tiếp tục" } else { "Tạm dừng" });
        f.set_text(SIZE_TEXT, &format!("{}%", a.size.get()));
        f.set_text(NOTICE, a.problem.get().unwrap_or(""));
        f.set_value(SLIDER, a.size.get());
        ALL.iter().enumerate().for_each(|(i, s)| f.set_on(tag::SKIN + i as u16, *s == *skin));
        for (id, on) in [(tag::PRINTS, a.prints.get()), (tag::SOUND, a.sound.get()), (tag::DOT, a.dot.get()), (tag::STARTUP, installer::startup())] {
            f.set_on(id, on);
        }
        f.update();
    }
}

impl Owner for Panel {
    fn pressed(&self, _form: &Form, id: u16) {
        app().choose(id);
    }
    fn slid(&self, value: i32) {
        if value != app().size.get() {
            app().choose(tag::SIZE + value as u16);
        }
    }
    fn outside(&self, i: usize) -> bool {
        !app().paused.get() && ALL[i] == *app().skin.get()
    }
    fn closed(&self) {
        self.form.set(None);
    }
}
