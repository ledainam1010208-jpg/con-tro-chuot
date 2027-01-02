//! Vẽ con vật như một vật thể 3D: mỗi bộ phận là chuỗi hình cầu, chiếu song song, có z-buffer nên tự che khuất đúng.
//! Tọa độ vào là không gian nhìn theo H: x sang phải, y xuống dưới, z về phía người xem.

use crate::config::WINDOW_SIZE;
use crate::math::{v3, V3};
use crate::skins::{Part, Who, ALL};

const MAX_BALLS: usize = 2400; // nhiều nhất là khẩu súng lúc lóe lửa
const SPARK_COLORS: [u32; 6] = [0xFFD45C, 0xFFFFFF, 0xFFA0B8, 0x90DAFF, 0xFF8A2A, 0xD4D6DC]; // bốn màu đốm sáng, lửa, khói
const GUN_COLORS: [u32; 5] = [0x9AA4B4, 0x5C6474, 0xA8642E, 0xE2B24E, 0x17171B]; // thép, thép sẫm, gỗ, đồng, lỗ nòng

#[derive(Clone, Copy)]
struct Ball {
    x: f32,
    y: f32,
    z: f32,
    r: f32,
    along: f32,
    part: Part,
}

#[derive(Clone, Copy, Default)]
struct Eye {
    c: V3,
    u: V3,
    v: V3,
    n: V3,
    r: f64,
    lid: f64,
}

#[derive(Clone, Copy, Default)]
struct Frame {
    c: V3,
    x: V3,
    y: V3,
    z: V3,
    inv: f64,
}

/// Bóng trên mặt đất, dưới con vật và dưới đồ chơi.
#[derive(Clone, Copy, Default)]
pub struct Shadow {
    pub x: f64,
    pub y: f64,
    pub long: f64,
    pub wide: f64,
    pub angle: f64,
    pub alpha: f64,
    pub toy: f64,
    pub toy_x: f64,
    pub toy_y: f64,
}

pub struct Renderer {
    pub size: usize,
    /// BGRA alpha nhân sẵn
    pub pixels: Vec<u32>,
    balls: Vec<Ball>,
    hpx: f64,
    scale: f64,
    ss: usize,
    big: usize,
    zbuf: Vec<f32>,
    owner: Vec<i32>,
    cover: Vec<i32>,
    /// Vùng có hình của khung này và khung trước, tính bằng pixel; ngoài vùng đó mọi điểm đều trong suốt nên khỏi quét.
    area: Area,
    painted: Area,
    eyes: [Eye; 2],
    head: Frame,
    body: Frame,
    pub skin: Who,
    pub next: Option<Who>,
    pub wipe: f64,
    /// Bàn chân trên mặt đất (trước trái, trước phải, sau trái, sau phải), theo H so với tâm hình.
    pub foot: [V3; 4],
    pub planted: [bool; 4],
    pub shadow: Shadow,
    pub ground_sin: f64,
    pub sheen: f64,
    pub yarn_color: u32,
    /// Ba trục của đồ chơi, để hoa văn xoay theo khi lăn.
    pub toy_frame: [V3; 3],
    light: V3,
}

/// Hình chữ nhật từ (x0, y0) tới trước (x1, y1).
#[derive(Clone, Copy, Default)]
struct Area {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

impl Area {
    /// Vùng bao quanh các khoảng [x0, x1], [y0, y1], nới thêm margin, cắt theo cạnh hình.
    fn around(x0: f64, y0: f64, x1: f64, y1: f64, margin: f64, size: usize) -> Area {
        let at = |v: f64| v.clamp(0.0, size as f64) as usize;
        Area { x0: at((x0 - margin).floor()), y0: at((y0 - margin).floor()), x1: at((x1 + margin).ceil()), y1: at((y1 + margin).ceil()) }
    }
    fn join(self, b: Area) -> Area {
        Area { x0: self.x0.min(b.x0), y0: self.y0.min(b.y0), x1: self.x1.max(b.x1), y1: self.y1.max(b.y1) }
    }
}

/// Màu cộng dồn của các điểm con trong một ô pixel.
#[derive(Default)]
struct Sum {
    r: f64,
    g: f64,
    b: f64,
}

impl Sum {
    fn add(&mut self, c: u32, k: f64) {
        self.r += (c >> 16 & 255) as f64 * k;
        self.g += (c >> 8 & 255) as f64 * k;
        self.b += (c & 255) as f64 * k;
    }
}

impl Renderer {
    pub fn new() -> Renderer {
        Renderer {
            size: 0, pixels: Vec::new(), balls: Vec::with_capacity(MAX_BALLS), hpx: 0.0, scale: 0.0, ss: 0, big: 0, zbuf: Vec::new(), owner: Vec::new(), cover: Vec::new(), area: Area::default(), painted: Area::default(),
            eyes: Default::default(), head: Frame::default(), body: Frame::default(), skin: &ALL[0], next: None, wipe: 0.0, foot: Default::default(), planted: [false; 4],
            shadow: Shadow::default(), ground_sin: 0.0, sheen: 0.0, yarn_color: 0, toy_frame: Default::default(), light: v3(-0.30, -0.72, 0.62).unit(),
        }
    }

    pub fn begin(&mut self, hpx: f64) {
        if hpx != self.hpx {
            self.hpx = hpx;
            self.ss = ((190.0 / hpx).ceil() as usize).clamp(2, 4);
            self.size = (hpx * WINDOW_SIZE).ceil() as usize;
            self.size += self.size & 1;
            self.big = self.size * self.ss;
            self.pixels = vec![0; self.size * self.size];
            self.zbuf = vec![0.0; self.big * self.big];
            self.owner = vec![0; self.big * self.big];
            self.cover = vec![0; self.size * self.size];
            self.painted = Area::default();
            self.scale = hpx * self.ss as f64;
        }
        self.balls.clear();
    }

    pub fn ball(&mut self, c: V3, r: f64, part: Part, along: f64) {
        if self.balls.len() >= MAX_BALLS || r <= 0.0 {
            return;
        }
        let mid = self.big as f64 * 0.5;
        self.balls.push(Ball { x: (c.x * self.scale + mid) as f32, y: (c.y * self.scale + mid) as f32, z: (c.z * self.scale) as f32, r: (r * self.scale) as f32, along: along as f32, part });
    }

    /// Ống thon đầu tròn từ a đến b.
    #[allow(clippy::too_many_arguments)]
    pub fn limb(&mut self, a: V3, ra: f64, b: V3, rb: f64, part: Part, u0: f64, u1: f64) {
        let len = (b - a).dot(b - a).sqrt() * self.scale;
        let step = (ra.min(rb) * self.scale * if self.skin.black && self.next.is_none() { 0.22 } else { 0.11 }).max(0.9); // lông sáng lộ gờ giữa các hình cầu nên xếp dày hơn
        let n = ((len / step).ceil() as i32).clamp(1, 60);
        for i in 0..=n {
            let t = i as f64 / n as f64;
            self.ball(V3::lerp(a, b, t), ra + (rb - ra) * t, part, u0 + (u1 - u0) * t);
        }
    }

    fn center(&self, c: V3) -> V3 {
        let mid = self.big as f64 * 0.5;
        c * self.scale + v3(mid, mid, 0.0)
    }

    /// Hệ trục của đầu hoặc thân, để tô lông theo bề mặt. unit là độ dài một đơn vị H của khung xương.
    pub fn set_frame(&mut self, head: bool, c: V3, x: V3, y: V3, z: V3, unit: f64) {
        let f = Frame { c: self.center(c), x, y, z, inv: 1.0 / (self.scale * unit) };
        if head { self.head = f } else { self.body = f }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_eye(&mut self, i: usize, c: V3, u: V3, v: V3, n: V3, r: f64, lid: f64) {
        self.eyes[i] = Eye { c: self.center(c), u, v, n, r: r * self.scale, lid };
    }

    pub fn end(&mut self) {
        let (ss, last) = (self.ss as f64, self.big as i32 - 1);
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for b in &self.balls {
            (x0, y0, x1, y1) = (x0.min(b.x - b.r), y0.min(b.y - b.r), x1.max(b.x + b.r), y1.max(b.y + b.r));
        }
        self.area = Area::around(x0 as f64 / ss, y0 as f64 / ss, x1 as f64 / ss, y1 as f64 / ss, 1.0, self.size);
        for y in self.area.y0 * self.ss..self.area.y1 * self.ss {
            let row = y * self.big + self.area.x0 * self.ss..y * self.big + self.area.x1 * self.ss;
            self.zbuf[row.clone()].fill(f32::MIN);
            self.owner[row].fill(-1);
        }
        for (k, b) in self.balls.iter().enumerate() {
            let (k, cx, cy, cz, r) = (k as i32, b.x - 0.5, b.y - 0.5, b.z, b.r);
            let y0 = ((cy - r).ceil() as i32).max(0);
            let y1 = ((cy + r).floor() as i32).min(last);
            for y in y0..=y1 {
                let dy = y as f32 - cy;
                let w2 = r * r - dy * dy;
                if w2 < 0.0 {
                    continue;
                }
                let w = w2.sqrt();
                let x0 = ((cx - w).ceil() as i32).max(0);
                let x1 = ((cx + w).floor() as i32).min(last);
                if x1 < x0 {
                    continue;
                }
                let row = y as usize * self.big;
                let span = row + x0 as usize..row + x1 as usize + 1;
                // Không rẽ nhánh trong vòng này để trình biên dịch xử lý nhiều điểm một lúc.
                for (i, (zb, ow)) in self.zbuf[span.clone()].iter_mut().zip(&mut self.owner[span]).enumerate() {
                    let dx = (x0 + i as i32) as f32 - cx;
                    let q = w2 - dx * dx;
                    let z = cz + if q > 0.0 { q } else { 0.0 }.sqrt();
                    let front = z > *zb;
                    *zb = if front { z } else { *zb };
                    *ow = if front { k } else { *ow };
                }
            }
        }
        self.resolve();
    }

    fn resolve(&mut self) {
        let (size, ss, big) = (self.size, self.ss, self.big);
        let full = (ss * ss) as i32;
        let (mut px, mut cover) = (std::mem::take(&mut self.pixels), std::mem::take(&mut self.cover));
        // Vùng có thể có bóng: elip của con vật và của đồ chơi.
        let s = self.shadow;
        let half = size as f64 * 0.5;
        let oval = |x: f64, y: f64, r: f64| {
            let (cx, cy, rx, ry) = (x * self.hpx + half, y * self.hpx + half, r * self.hpx, r * self.hpx * self.ground_sin);
            Area::around(cx - rx, cy - ry, cx + rx, cy + ry, 1.0, size)
        };
        let mut wide = self.area.join(oval(s.x, s.y, s.long.max(s.wide)));
        if s.toy > 0.0 {
            wide = wide.join(oval(s.toy_x, s.toy_y, s.toy));
        }
        let old = wide.join(std::mem::replace(&mut self.painted, wide));
        for y in old.y0..old.y1 {
            px[y * size + old.x0..y * size + old.x1].fill(0);
            cover[y * size + old.x0..y * size + old.x1].fill(0);
        }
        for y in self.area.y0..self.area.y1 {
            for x in self.area.x0..self.area.x1 {
                let mut hit = 0;
                let mut sum = Sum::default();
                for sy in 0..ss {
                    let o = (y * ss + sy) * big + x * ss;
                    for sx in 0..ss {
                        let k = self.owner[o + sx];
                        if k < 0 {
                            continue;
                        }
                        hit += 1;
                        self.shade(k as usize, (x * ss + sx) as f64 + 0.5, (y * ss + sy) as f64 + 0.5, self.zbuf[o + sx] as f64, &mut sum);
                    }
                }
                if hit == 0 {
                    continue;
                }
                let i = y * size + x;
                cover[i] = hit;
                let a = 255 * hit / full;
                let of = |v: f64| a.min((v / full as f64 + 0.5) as i32) as u32;
                px[i] = (a as u32) << 24 | of(sum.r) << 16 | of(sum.g) << 8 | of(sum.b);
            }
        }

        // Viền mảnh và bóng nằm dưới thân. Mèo đen: viền sáng như quầng quanh mèo trong video. Lông màu: viền sẫm.
        let rim_of = |s: Who| if s.black { (0.30, 255.0) } else { (0.42, 0.0) };
        let (mut rim_alpha, mut rim_light) = rim_of(self.skin);
        if let Some(next) = self.next {
            let (a, l) = rim_of(next);
            rim_alpha += (a - rim_alpha) * self.wipe;
            rim_light += (l - rim_light) * self.wipe;
        }
        let (ca, sa) = (s.angle.cos(), s.angle.sin());
        for y in wide.y0..wide.y1 {
            for x in wide.x0..wide.x1 {
                let i = y * size + x;
                if cover[i] == full {
                    continue;
                }
                let (gx, gy) = ((x as f64 + 0.5 - half) / self.hpx, (y as f64 + 0.5 - half) / self.hpx);
                let (wx, wd) = (gx - s.x, (gy - s.y) / self.ground_sin);
                let (lx, ly) = ((wx * ca + wd * sa) / s.long, (wx * sa - wd * ca) / s.wide);
                let q = lx * lx + ly * ly;
                let mut shadow = 0.0;
                if q < 1.0 {
                    let t = 1.0 - q;
                    shadow = s.alpha * t * t * (3.0 - 2.0 * t);
                }
                if s.toy > 0.0 {
                    let (tx, ty) = ((gx - s.toy_x) / s.toy, (gy - s.toy_y) / (s.toy * self.ground_sin));
                    let t = 1.0 - tx * tx - ty * ty;
                    if t > 0.0 {
                        shadow = f64::max(shadow, 0.26 * t * t * (3.0 - 2.0 * t));
                    }
                }
                let mut near = 0;
                for yy in y.saturating_sub(1)..(y + 2).min(size) {
                    for xx in x.saturating_sub(1)..(x + 2).min(size) {
                        near = near.max(cover[yy * size + xx]);
                    }
                }
                let rim = rim_alpha * near as f64 / full as f64;
                if shadow == 0.0 && rim == 0.0 {
                    continue;
                }
                // viền phủ lên bóng, tất cả dưới con vật
                let (under, white) = (rim + shadow * (1.0 - rim), rim_light * rim);
                let p = px[i];
                let pa = (p >> 24) as f64;
                let keep = 1.0 - pa / 255.0;
                let add = (white * keep) as u32;
                px[i] = (f64::min(255.0, pa + 255.0 * under * keep) as u32) << 24 | ((p >> 16 & 255) + add).min(255) << 16 | ((p >> 8 & 255) + add).min(255) << 8 | ((p & 255) + add).min(255);
            }
        }
        self.pixels = px;
        self.cover = cover;
    }

    /// Màu đồ chơi: 0 cuộn len, 1 bóng tennis, 2 củ cà rốt, 3 lá, 4 sợi len.
    fn toy_color(&self, what: i32, n: V3) -> u32 {
        match what {
            2 => return 0xF0822E,
            3 => return 0x58A84A,
            4 => return self.yarn_color,
            _ => {}
        }
        let (a, b, c) = (n.dot(self.toy_frame[0]), n.dot(self.toy_frame[1]), n.dot(self.toy_frame[2]));
        if what == 1 {
            return if (c - 0.55 * (2.0 * b.atan2(a)).sin()).abs() < 0.13 { 0xFAFAF0 } else { 0xC6DC3C };
        }
        // Các lớp sợi quấn theo ba hướng khác nhau
        let wind = if c > 0.35 { a + b * 0.6 } else if a > 0.0 { b * 0.9 + c * 0.7 } else { c - b * 0.8 };
        if (wind * 24.0).sin() > 0.45 { self.yarn_color >> 1 & 0x7F7F7F | 0x202020 } else { self.yarn_color }
    }

    fn shade(&self, k: usize, x: f64, y: f64, z: f64, sum: &mut Sum) {
        let ball = &self.balls[k];
        let (bx, by, bz, ir) = (ball.x as f64, ball.y as f64, ball.z as f64, 1.0 / ball.r as f64);
        if ball.part == Part::Spark {
            return sum.add(SPARK_COLORS[ball.along as usize], 1.0);
        }
        if ball.part == Part::Toy {
            let m = v3((x - bx) * ir, (y - by) * ir, (z - bz) * ir);
            return sum.add(self.toy_color(ball.along as i32, m), (0.58 + 0.22 * (m.dot(self.light) + 1.0)) * (0.84 + 0.16 * f64::min(1.0, m.z * 2.0)));
        }
        if ball.part == Part::Gun {
            let m = v3((x - bx) * ir, (y - by) * ir, (z - bz) * ir);
            let (l, what) = (m.dot(self.light), ball.along as usize);
            sum.add(GUN_COLORS[what], (0.50 + 0.27 * (l + 1.0)) * (0.78 + 0.22 * f64::min(1.0, m.z * 2.0)));
            return sum.add(0xFFFFFF, if what == 2 { 0.10 } else { 0.42 } * l.max(0.0).powi(18)); // kim loại bóng, gỗ chỉ hơi bóng
        }
        let mut skin = self.skin;
        if let Some(next) = self.next {
            // Đường quét từ trên xuống, hơi gợn sóng, có một vệt sáng ở mép
            let edge = (y - self.body.c.y) / (self.scale * 0.46) + 1.75 - 3.5 * self.wipe - 0.10 * (x / self.scale * 20.0).sin();
            if edge.abs() < 0.055 {
                return sum.add(0xFFF3C8, 1.0);
            }
            if edge < 0.0 {
                skin = next;
            }
        }
        if ball.part == Part::Head {
            for eye in &self.eyes {
                let (q, r) = (v3(x - eye.c.x, y - eye.c.y, z - eye.c.z), eye.r);
                if q.x * q.x + q.y * q.y + q.z * q.z > r * r * 1.6 {
                    continue;
                }
                let (u, v) = (q.dot(eye.u) / r, q.dot(eye.v) / r);
                let d = (u * u + v * v).sqrt();
                if d > 1.0 || q.dot(eye.n) < -0.6 * r {
                    continue;
                }
                if v > eye.lid {
                    break; // mí mắt sụp từ trên xuống
                }
                let (hu, hv) = (u + 0.22, v - 0.24);
                let shut = !skin.black && eye.lid < -0.2; // lông màu: mắt nhắm là một nét sẫm
                let c = if shut { skin.ring } else if hu * hu + hv * hv < skin.glint_size { skin.glint } else if d > skin.ring_at { skin.ring } else if d > skin.iris_at { skin.iris } else { skin.pupil };
                return sum.add(c, 1.0);
            }
        }
        let l = ((x - bx) * self.light.x + (y - by) * self.light.y + (z - bz) * self.light.z) * ir;
        if !skin.black {
            let f = if matches!(ball.part, Part::Head | Part::Ear) { &self.head } else { &self.body };
            let (n, at) = (v3((x - bx) * ir, (y - by) * ir, (z - bz) * ir), v3(x, y, z) - f.c);
            let c = skin.paint(ball.part, ball.along as f64, at.dot(f.x) * f.inv, at.dot(f.y) * f.inv, at.dot(f.z) * f.inv, n.dot(f.x));
            // Ánh sáng mềm, tối dần về phía dưới và ở rìa để thấy khối tròn
            return sum.add(c, (0.58 + 0.22 * (l + 1.0)) * (0.84 + 0.16 * f64::min(1.0, n.z * 2.0)));
        }
        let (s, w) = if l > 0.0 { (l * l * l * l * self.sheen, l * 4.0 * self.sheen) } else { (0.0, 0.0) };
        sum.r += 11.0 + w + 34.0 * s;
        sum.g += 13.0 + w + 34.0 * s;
        sum.b += 17.0 + w * 1.2 + 41.0 * s;
    }
}
