//! Cửa sổ cài đặt.

use super::app::messages;
use super::draw::*;
use super::form::{item, Face, Form, Owner, Plan};
use super::installer;
use crate::skins::ALL;
use std::cell::Cell;
use std::process::Command;
use std::sync::mpsc::{channel, Receiver};
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyWindow, PostQuitMessage, SetTimer};

const HEADLINE: u16 = 2001;
const DETAIL: u16 = 2002;
const DESKTOP: u16 = 101;
const BOOT: u16 = 102;
const GO: u16 = 103;

struct Setup {
    app: &'static [u8],
    result: Cell<Option<Receiver<Result<(), String>>>>,
    form: Cell<Option<&'static Form>>,
}

/// Mở cửa sổ cài; app là nội dung ứng dụng sẽ được chép vào máy.
pub fn run(app: Vec<u8>) -> i32 {
    let s: &'static Setup = Box::leak(Box::new(Setup { app: app.leak(), result: Cell::new(None), form: Cell::new(None) }));
    let text = |size, bold, rgb| Face::Text(look(size, bold, rgb, Align::Left));
    let detail = if installer::others() > 0 {
        "Bản đang chạy sẽ được đóng rồi mở lại bằng bản mới. Các lựa chọn của bạn được giữ nguyên."
    } else {
        "Chỉ cài cho tài khoản của bạn, không cần quyền quản trị. Muốn gỡ thì vào Settings, mục Apps."
    };
    let items = vec![
        item(HEADLINE, text(22.0, true, INK), [36.0, 224.0, 432.0, 28.0], "Cài Con Trỏ Chuột vào máy này"),
        item(DETAIL, text(13.5, false, INK_SOFT), [36.0, 258.0, 432.0, 52.0], detail),
        item(DESKTOP, Face::Switch(&[]), [36.0, 316.0, 432.0, 26.0], "Tạo lối tắt ngoài Desktop"),
        item(BOOT, Face::Switch(&[]), [36.0, 356.0, 432.0, 26.0], "Tự chạy khi mở máy"),
        item(GO, Face::Main, [36.0, 408.0, 140.0, 39.0], "Cài đặt"),
    ];
    let plan = Plan { title: "Cài Con Trỏ Chuột", w: 504.0, h: 475.0, house_h: 200.0, house_rise: 60.0, feet: 168.0, seat_from: 20.0, seed: |i| ALL[i].name.chars().count() as i32 * 5, items };
    let f = Form::open(plan, s);
    s.form.set(Some(f));
    f.set_on(DESKTOP, true);
    f.set_on(BOOT, installer::startup());
    f.update();
    f.show();
    messages(|| s.form.get().map(|f| f.window), || s.check());
    0
}

impl Setup {
    fn start(&'static self, f: &Form) {
        let on = |id| f.find(id).is_some_and(|i| i.on.get());
        let (desktop, boot) = (on(DESKTOP), on(BOOT));
        f.enable(GO, false);
        f.set_text(HEADLINE, "Đang cài…");
        f.update();
        let (done, result) = channel();
        self.result.set(Some(result));
        let app = self.app;
        std::thread::spawn(move || {
            let r = if installer::close_running() {
                installer::install(app, desktop, boot).and_then(|_| Command::new(installer::exe()).spawn().map(|_| ())).map_err(|e| e.to_string())
            } else {
                Err("Bản đang chạy chưa đóng được. Hãy chọn Thoát hẳn ở biểu tượng mèo cạnh đồng hồ rồi thử lại.".into())
            };
            let _ = done.send(r);
        });
        unsafe { SetTimer(f.window, 1, 31, None) }; // vòng thông báo thức đều để xem đã cài xong chưa
    }

    /// Gọi sau mỗi thông báo: cài xong thì đóng, lỗi thì cho thử lại.
    fn check(&self) {
        let (Some(result), Some(f)) = (self.result.take(), self.form.get()) else { return };
        match result.try_recv() {
            Ok(Ok(())) => unsafe {
                DestroyWindow(f.window);
            },
            Ok(Err(why)) => {
                f.set_text(HEADLINE, "Chưa cài được");
                f.set_text(DETAIL, &why);
                f.set_text(GO, "Thử lại");
                f.enable(GO, true);
                f.update();
            }
            Err(_) => self.result.set(Some(result)),
        }
    }
}

impl Owner for Setup {
    fn pressed(&self, f: &Form, id: u16) {
        if id == GO {
            // Setup sống suốt chương trình (Box::leak ở run), nên lấy lại tham chiếu tĩnh là an toàn.
            unsafe { &*(self as *const Setup) }.start(f);
        } else if let Some(i) = f.find(id) {
            i.on.set(!i.on.get());
        }
    }
    fn closed(&self) {
        self.form.set(None);
        unsafe { PostQuitMessage(0) };
    }
}
