//! Dấu chân: đặt đúng lúc và đúng chỗ bàn chân chạm đất, rồi mờ dần. Khẩu súng thì để lại lỗ đạn ở chỗ bắn.

use crate::brain::Brain;
use crate::config::*;
use crate::renderer::Renderer;
use crate::skins::{Kind, Skin};

pub const LEVELS: i32 = 16;
pub const COUNT: usize = 32;

/// Một dấu chân nằm yên trên màn hình.
#[derive(Clone, Default)]
pub struct Print {
    pub x: f64, // tâm dấu, pixel thật
    pub y: f64,
    pub age: f64,
    pub pixels: Vec<u32>, // BGRA alpha nhân sẵn
    pub size: usize,
    pub level: i32,  // độ đậm 0..LEVELS
    pub fresh: bool, // vừa đặt, chưa đưa lên màn hình
}

pub struct Trail {
    pub prints: Vec<Print>,
    was: [bool; 4],
    next: usize,
    shots: usize,
}

// Hình dấu chân: các elip (tới trước, sang phải, bán kính dọc, bán kính ngang), đơn vị là cỡ bàn chân.
type Oval = [f64; 4];
const CAT_PAW: &[Oval] = &[[-0.36, 0.0, 0.40, 0.52], [0.24, -0.76, 0.24, 0.19], [0.68, -0.29, 0.26, 0.20], [0.68, 0.29, 0.26, 0.20], [0.24, 0.76, 0.24, 0.19]];
const DOG_PAW: &[Oval] = &[[-0.40, 0.0, 0.40, 0.54], [0.20, -0.74, 0.30, 0.20], [0.66, -0.29, 0.31, 0.20], [0.66, 0.29, 0.31, 0.20], [0.20, 0.74, 0.30, 0.20], [1.12, -0.32, 0.11, 0.08], [1.12, 0.32, 0.11, 0.08]];
const RABBIT_FRONT: &[Oval] = &[[0.0, 0.0, 0.46, 0.29]];
const RABBIT_HIND: &[Oval] = &[[0.0, 0.0, 1.15, 0.46]];
const BULLET_STAY: f64 = 0.9; // lỗ đạn ở lại lâu hơn dấu chân

impl Trail {
    pub fn new() -> Trail {
        Trail { prints: vec![Print::default(); COUNT], was: [true; 4], next: 0, shots: 0 }
    }

    /// Còn dấu nào đang hiện không.
    pub fn any(&self) -> bool {
        self.prints.iter().any(|p| p.level > 0)
    }

    pub fn clear(&mut self) {
        for p in &mut self.prints {
            p.level = 0;
            p.fresh = false;
        }
    }

    /// drawn: khung hình này có vẽ con vật, tức là vị trí bàn chân trong r là mới.
    pub fn step(&mut self, dt: f64, b: &Brain, r: &Renderer, h: f64, drawn: bool) {
        for p in self.prints.iter_mut().filter(|p| p.level > 0) {
            p.age += dt;
            p.level = ((LEVELS as f64 * f64::min(1.0, (PRINT_LIFE - p.age) / (PRINT_LIFE - PRINT_HOLD))).ceil() as i32).max(0);
        }
        let fired = std::mem::replace(&mut self.shots, b.shots) != b.shots;
        if !drawn {
            return;
        }
        if fired && b.alpha > 0.6 {
            let q = self.put(b.hit_x, b.hit_y);
            q.age = -BULLET_STAY;
            stamp(q, b.pose.shown(), 0, b.shots as f64 * 2.4, h);
        }
        let walking = b.pose.walk > 0.3 && b.pose.curl < 0.1 && b.alpha > 0.6;
        for i in 0..4 {
            let landed = r.planted[i] && !self.was[i];
            self.was[i] = r.planted[i];
            if !landed || !walking {
                continue;
            }
            let (x, y, gap) = (b.center_x + r.foot[i].x * h, b.center_y + r.foot[i].y * h, PRINT_GAP * h);
            // Đi chậm thì chân sau giẫm lên dấu chân trước: không chồng dấu. Hai chân chạm đất cùng lúc (thỏ) thì giữ cả hai.
            if self.prints.iter().any(|p| p.level > 0 && p.age > 0.0 && p.age < 0.5 && (p.x - x) * (p.x - x) + (p.y - y) * (p.y - y) < gap * gap) {
                continue;
            }
            stamp(self.put(x, y), b.pose.shown(), i, b.yaw() + if i % 2 == 0 { -0.12 } else { 0.12 }, h);
        }
    }
}

impl Trail {
    fn put(&mut self, x: f64, y: f64) -> &mut Print {
        let q = &mut self.prints[self.next];
        self.next = (self.next + 1) % COUNT;
        (q.x, q.y, q.age, q.level, q.fresh) = (x, y, 0.0, LEVELS, true);
        q
    }
}

pub fn stamp(p: &mut Print, skin: &Skin, foot: usize, angle: f64, h: f64) {
    const S: usize = 5;
    const N: f64 = (S * S) as f64;
    let shape = match skin.kind {
        Kind::Dog => DOG_PAW,
        Kind::Cat => CAT_PAW,
        Kind::Rabbit => if foot < 2 { RABBIT_FRONT } else { RABBIT_HIND },
        Kind::Gun => return bullet_hole(p, angle, h),
    };
    let unit = h * if skin.kind == Kind::Cat { 0.094 } else { 0.104 };
    let (ca, sa) = (angle.cos(), angle.sin());
    let size = (unit * 2.7).ceil() as usize + 2;
    let color = skin.print_color(foot);
    p.size = size;
    p.pixels.resize(size * size, 0);
    let half = size as f64 / 2.0;
    for y in 0..size {
        for x in 0..size {
            let (mut ink, mut halo) = (0, 0);
            for k in 0..S * S {
                let dx = (x as f64 + ((k % S) as f64 + 0.5) / S as f64 - half) / unit;
                let dy = (y as f64 + ((k / S) as f64 + 0.5) / S as f64 - half) / unit / 0.82; // mặt đất nhìn chếch nên dẹt nhẹ
                let (u, w) = (dx * ca + dy * sa, dy * ca - dx * sa);
                let inside = |grow: f64| shape.iter().any(|e| {
                    let (a, c, ra, rc) = (u - e[0], w - e[1], e[2] + grow, e[3] + grow);
                    a * a / (ra * ra) + c * c / (rc * rc) < 1.0
                });
                if inside(0.0) {
                    ink += 1;
                } else if inside(0.10) {
                    halo += 1;
                }
            }
            // Quầng sáng rất nhạt quanh dấu để vẫn thấy trên nền tối.
            let (ai, ah) = (0.70 * ink as f64 / N, 0.16 * halo as f64 / N);
            let a = (255.0 * (ai + ah)) as u32;
            let of = |c: u32| a.min(((c & 255) as f64 * ai + 255.0 * ah) as u32);
            p.pixels[y * size + x] = a << 24 | of(color >> 16) << 16 | of(color >> 8) << 8 | of(color);
        }
    }
}

/// Lỗ đạn: lỗ tối mép sần, vành lõm bắt sáng ở phía dưới, năm vết nứt ngắn. turn đổi theo từng phát cho khỏi giống nhau.
fn bullet_hole(p: &mut Print, turn: f64, h: f64) {
    const S: usize = 3;
    let unit = h * 0.060; // bán kính lỗ
    let size = (unit * 5.2).ceil() as usize + 2;
    let half = size as f64 / 2.0;
    p.size = size;
    p.pixels.clear();
    p.pixels.extend((0..size * size).map(|i| {
        let (mut alpha, mut light) = (0.0, 0.0);
        for k in 0..S * S {
            let x = ((i % size) as f64 + ((k % S) as f64 + 0.5) / S as f64 - half) / unit;
            let y = ((i / size) as f64 + ((k / S) as f64 + 0.5) / S as f64 - half) / unit;
            let (far, a) = (x.hypot(y), y.atan2(x));
            let rough = 1.0 + 0.09 * (3.0 * a + turn).sin() + 0.06 * (7.0 * a - 2.0 * turn).sin();
            let (shade, cover) = if far < 0.78 * rough {
                (16.0, 0.94)
            } else if far < 1.30 * rough {
                (150.0 + 80.0 * (a - 1.1).cos(), 0.85)
            } else {
                // Cách vết nứt gần nhất bao xa, tính theo bề ngang; vết nứt nhọn dần ra ngoài
                let gap = (0..5).map(|n| {
                    let (n, long) = (n as f64, 2.05 + 0.45 * (n as f64 * 2.3 + turn).sin());
                    let (s, c) = (a - turn - n * 1.2566 - 0.25 * (n * 4.1).sin()).sin_cos();
                    if c < 0.0 || far > long { 9.0 } else { far * s.abs() - 0.13 * (long - far) / (long - 1.0) }
                }).fold(9.0, f64::min);
                if gap < 0.0 { (30.0, 0.75) } else if gap < 0.10 { (235.0, 0.35) } else { (0.0, 0.0) }
            };
            alpha += cover;
            light += shade * cover;
        }
        let n = (S * S) as f64;
        let v = (light / n) as u32;
        ((255.0 * alpha / n) as u32) << 24 | v << 16 | v << 8 | v
    }));
}
