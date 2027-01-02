//! Dáng một con vật ngồi trong nhà: nhìn theo con trỏ, đứng dậy khi được rê chuột tới, cuộn tròn biến đi khi được gọi ra ngoài.

use crate::brain::lid;
use crate::math::{ease, Random, PI};
use crate::rig::Pose;
use crate::skins::{Kind, Skin, Who};
use crate::trail::{stamp, Print};

pub const HEIGHT: f64 = 96.0; // chiều cao con vật, đơn vị của giao diện
pub const TRACK_COUNT: usize = 6;
const LEAVE: f64 = 0.55;

pub struct Sitter {
    turn: f64,
    rnd: Random,
    pub pose: Pose,
    drawn: Option<Pose>,
    look: f64,
    nod: f64,
    stand: f64,
    away: f64,
    now: f64,
    blink_at: f64,
    flick_at: f64,
    first: bool,
}

impl Sitter {
    pub fn new(skin: Who, seed: i32) -> Sitter {
        let mut rnd = Random::new(seed);
        let turn = (rnd.double() - 0.5) * 0.5; // mỗi con ngồi hơi lệch một kiểu
        let pose = Pose { sit: 1.0, yaw: PI / 2.0 + turn, ..Pose::new(skin) };
        let (blink_at, flick_at) = (1.0 + rnd.double() * 4.0, 2.0 + rnd.double() * 5.0);
        Sitter { turn, rnd, pose, drawn: None, look: 0.0, nod: 0.0, stand: 0.0, away: 0.0, now: 0.0, blink_at, flick_at, first: true }
    }

    pub fn opacity(&self) -> f64 {
        1.0 - ease((self.away - 0.55) / 0.35)
    }
    pub fn gone(&self) -> bool {
        self.away >= 1.0
    }

    /// dx, dy: con trỏ so với đầu con vật. outside: đang ở ngoài chạy theo chuột. still: người dùng tắt hiệu ứng chuyển động.
    pub fn advance(&mut self, dt: f64, dx: f64, dy: f64, hover: bool, outside: bool, still: bool) {
        self.now += dt;
        self.away = if self.first || still { if outside { 1.0 } else { 0.0 } } else { (self.away + if outside { dt } else { -dt } / LEAVE).clamp(0.0, 1.0) };

        // Đầu quay về phía con trỏ, coi như con trỏ nằm trên mặt kính cách một quãng
        let a = if self.first { 1.0 } else { 1.0 - (-dt / 0.09).exp() };
        self.look += ((dx.atan2(230.0) + self.turn).clamp(-0.95, 0.95) - self.look) * a;
        self.nod += (dy.atan2(330.0).clamp(-0.30, 0.38) - self.nod) * a;
        self.stand = (self.stand + if hover { dt } else { -dt } / 0.16).clamp(0.0, 1.0);

        let dog = self.pose.skin.kind == Kind::Dog;
        let (b, mut f, span) = (self.now - self.blink_at, self.now - self.flick_at, if dog { 1.2 } else { 0.9 });
        self.pose.lid = if still { 1.0 } else { lid(b) };
        if b > 0.18 {
            self.blink_at = self.now + 2.0 + self.rnd.double() * 4.0;
        }
        if hover && f < 0.0 {
            self.flick_at = self.now; // được để ý thì vẫy đuôi
            f = 0.0;
        }
        self.pose.tail_flick = if still || f < 0.0 || f > span { 0.0 } else { (f / span * PI * 2.0 * if dog { 5.0 } else { 1.0 }).sin() * (f / span * PI).sin() };
        if f > span {
            self.flick_at = self.now + if hover { 0.2 } else { 4.0 + self.rnd.double() * 6.0 };
        }

        let p = &mut self.pose;
        // Khẩu súng nằm nghiêng trong nhà, nòng hơi ngó theo con trỏ và nhấc lên khi được rê tới
        (p.gun.aim, p.gun.depth, p.gun.low) = (-0.10 + 0.5 * self.nod - 0.22 * ease(self.stand), 0.50 - 0.20 * self.look, 0.10 * (1.0 - ease(self.stand)));
        p.head_yaw = self.look;
        p.head_pitch = self.nod;
        p.sit = 1.0 - ease(self.stand);
        p.curl = ease(self.away / 0.35);
        p.roll = ease(self.away) * PI * 2.0 * p.curl;
        p.spark = if self.away <= 0.45 || self.away >= 1.0 { 0.0 } else { (self.away - 0.45) / 0.55 };
        self.first = false;
    }

    /// Hình đang hiện không còn dùng được (cửa sổ đổi độ phân giải): lần tới phải vẽ lại.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn forget(&mut self) {
        self.drawn = None;
    }

    /// Dáng cần vẽ lại, nếu đã khác hình đang hiện.
    pub fn take(&mut self) -> Option<Pose> {
        let p = self.pose;
        let moved = self.drawn.is_none_or(|d| {
            (p.head_yaw - d.head_yaw).abs() + (p.head_pitch - d.head_pitch).abs() > 0.012 || p.lid != d.lid || p.tail_flick != d.tail_flick || p.sit != d.sit || p.curl != d.curl || p.roll != d.roll || p.spark != d.spark
        });
        if !moved || self.gone() {
            return None;
        }
        self.drawn = Some(p);
        Some(p)
    }
}

/// Dấu thứ i trong hàng dấu chân con vật để lại ở chỗ ngồi khi ra ngoài: hình, tâm dấu so với chỗ ngồi, độ rõ.
pub fn track(skin: &Skin, i: usize, dpi: f64) -> (Print, f64, f64, f64) {
    let mut p = Print::default();
    let n = i as f64;
    if skin.kind == Kind::Gun {
        stamp(&mut p, skin, 0, n * 2.4, HEIGHT * 0.85 * dpi); // vài lỗ đạn rải rác
        return (p, -42.0 + n * 17.0, -6.0 + if i % 2 == 0 { -11.0 } else { 11.0 }, 0.95);
    }
    stamp(&mut p, skin, i % 4, 0.42, HEIGHT * 1.25 * dpi);
    (p, -34.0 + n * 15.0, -12.0 + n * 6.0 + if i % 2 == 0 { -7.0 } else { 7.0 }, 0.95 - n * 0.12)
}
