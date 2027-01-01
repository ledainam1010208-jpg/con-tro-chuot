//! Lựa chọn của người dùng và cách ghi chúng ra tệp cai-dat.txt, giống nhau ở cả hai hệ điều hành.

use crate::skins::{self, Who};

pub const SIZES: [i32; 6] = [75, 100, 125, 150, 175, 200];

#[derive(Clone, Copy, PartialEq)]
pub struct Choices {
    pub dot: bool,
    pub prints: bool,
    pub sound: bool,
    pub size: i32,
    pub skin: Who,
}

impl Default for Choices {
    fn default() -> Choices {
        Choices { dot: false, prints: true, sound: true, size: 100, skin: &skins::ALL[0] }
    }
}

impl Choices {
    /// Dòng lạ hoặc giá trị hỏng thì bỏ qua, giữ mặc định.
    pub fn parse(text: &str) -> Choices {
        let mut c = Choices::default();
        for (key, value) in text.lines().filter_map(|l| l.trim_end().split_once('=')) {
            match key {
                "che-do" => c.dot = value == "cham",
                "dau-chan" => c.prints = value != "tat",
                "tieng-keu" => c.sound = value != "tat",
                "con-vat" => c.skin = skins::find(value).unwrap_or(c.skin),
                "kich-thuoc" => c.size = value.parse().ok().filter(|v| SIZES.contains(v)).unwrap_or(c.size),
                _ => {}
            }
        }
        c
    }

    pub fn text(&self) -> String {
        let on = |b: bool| if b { "bat" } else { "tat" };
        format!("che-do={}\nkich-thuoc={}\ncon-vat={}\ndau-chan={}\ntieng-keu={}\n", if self.dot { "cham" } else { "meo" }, self.size, self.skin.id, on(self.prints), on(self.sound))
    }
}
