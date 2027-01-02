//! Khung xương 3D, dùng chung cho mèo, chó và thỏ. Khẩu súng có tệp riêng là gun.rs. Trục thân: x tới trước, y sang trái, z lên trên, đơn vị H.

use crate::config::DOT_DIAMETER;
use crate::gun::{self, Gun};
use crate::math::{lerp, v3, PI, V3};
use crate::renderer::{Renderer, Shadow};
use crate::skins::{Kind, Part, Skin, Who};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Toy {
    None,
    Yarn,
    Ball,
    Carrot,
}

/// Trạng thái tư thế đã trộn; mọi trọng số trong khoảng 0..1.
#[derive(Clone, Copy)]
pub struct Pose {
    pub yaw: f64, // hướng thân trên màn hình: 0 = phải, 90° = xuống
    pub head_yaw: f64,
    pub head_pitch: f64,
    pub phase: f64, // pha bước chân, biên độ bước, mức chạy
    pub walk: f64,
    pub run: f64,
    pub sit: f64,
    pub curl: f64, // cuộn tròn và góc lăn
    pub roll: f64,
    pub wind: f64, // giơ chân và vỗ
    pub strike: f64,
    pub paw: f64, // +1 chân trước trái, -1 chân trước phải
    pub tail_swing: f64,
    pub tail_flick: f64,
    pub lid: f64,   // 1 = mở mắt, 0 = nhắm
    pub dot_x: f64, // chấm so với tâm mèo, theo H
    pub dot_y: f64,
    pub skin: Who, // con đang hiện; next khác None khi đang đổi con
    pub next: Option<Who>,
    pub aim_x: f64, // chỗ vỗ chân: con trỏ, hoặc đồ chơi khi đang chơi
    pub aim_y: f64,
    pub crouch: f64, // rình mồi, lắc mông, cúi gặm
    pub wiggle: f64,
    pub eat: f64,
    pub toy: Toy,
    pub toy_at: V3, // tâm đồ chơi so với tâm con vật trên mặt đất: phải, về phía người xem, lên cao
    pub toy_dir: f64,
    pub toy_roll: f64,
    pub toy_size: f64,
    pub toy_left: f64,
    pub wipe: f64, // tiến độ quét lông và đốm sáng, 0..1
    pub spark: f64,
    pub gun: Gun,
}

impl Pose {
    pub fn new(skin: Who) -> Pose {
        Pose {
            yaw: 0.0, head_yaw: 0.0, head_pitch: 0.0, phase: 0.0, walk: 0.0, run: 0.0, sit: 0.0, curl: 0.0, roll: 0.0, wind: 0.0, strike: 0.0, paw: 1.0, tail_swing: 0.0, tail_flick: 0.0,
            lid: 1.0, dot_x: 0.0, dot_y: 0.0, skin, next: None, aim_x: 0.0, aim_y: 0.0, crouch: 0.0, wiggle: 0.0, eat: 0.0, toy: Toy::None, toy_at: V3::default(), toy_dir: 0.0, toy_roll: 0.0,
            toy_size: 0.0, toy_left: 0.0, wipe: 0.0, spark: 0.0, gun: Gun::new(),
        }
    }

    /// Con vật đang thấy trên màn hình.
    pub fn shown(&self) -> Who {
        match self.next {
            Some(n) if self.wipe >= 0.5 => n,
            _ => self.skin,
        }
    }
}

const BALL_Z: f64 = 0.335;
pub const GROW: f64 = 1.07;
const ELEV: f64 = 24.0 * PI / 180.0; // máy quay nhìn hơi chếch từ trên xuống

fn sin_e() -> f64 {
    ELEV.sin()
}
fn cos_e() -> f64 {
    ELEV.cos()
}

#[derive(Clone, Copy)]
struct View {
    cos_y: f64,
    sin_y: f64,
    cos_r: f64,
    sin_r: f64,
    sin_e: f64,
    cos_e: f64,
}

impl View {
    fn new(yaw: f64, roll: f64) -> View {
        View { cos_y: yaw.cos(), sin_y: yaw.sin(), cos_r: roll.cos(), sin_r: roll.sin(), sin_e: sin_e(), cos_e: cos_e() }
    }
    /// Hướng: xoay lăn rồi xoay thân rồi chiếu.
    fn turn(&self, p: V3) -> V3 {
        let (x, z) = (p.x * self.cos_r + p.z * self.sin_r, -p.x * self.sin_r + p.z * self.cos_r);
        let (wx, wd) = (x * self.cos_y + p.y * self.sin_y, x * self.sin_y - p.y * self.cos_y);
        v3(wx, wd * self.sin_e - z * self.cos_e, wd * self.cos_e + z * self.sin_e)
    }
    fn at(&self, p: V3) -> V3 {
        let v = self.turn(p - v3(0.0, 0.0, BALL_Z));
        v3(v.x, v.y + (0.5 - BALL_Z) * self.cos_e, v.z) * GROW
    }
}

/// Các khớp chính ở bốn tư thế đứng, chạy, ngồi, cuộn (x và z); bán kính ở ba tư thế đứng, ngồi, cuộn.
struct Build {
    hip: [(f64, f64); 4],
    mid: [(f64, f64); 4],
    chest: [(f64, f64); 4],
    head: [(f64, f64); 4],
    r_hip: [f64; 3],
    r_mid: [f64; 3],
    r_chest: [f64; 3],
    r_neck: [f64; 3],
    r_join: f64,
}

static CAT: Build = Build {
    hip: [(-0.20, 0.325), (-0.25, 0.32), (-0.060, 0.215), (-0.05, 0.32)],
    mid: [(-0.03, 0.330), (-0.03, 0.32), (-0.030, 0.325), (-0.03, 0.36)],
    chest: [(0.13, 0.350), (0.17, 0.335), (0.035, 0.440), (0.05, 0.32)],
    head: [(0.250, 0.610), (0.33, 0.560), (0.080, 0.675), (0.185, 0.415)],
    r_hip: [0.160, 0.236, 0.275], r_mid: [0.145, 0.205, 0.295], r_chest: [0.160, 0.156, 0.265], r_neck: [0.152, 0.138, 0.230], r_join: 0.172,
};
/// Chân cao hơn, ngực nở.
static DOG: Build = Build {
    hip: [(-0.20, 0.360), (-0.25, 0.35), (-0.060, 0.215), (-0.05, 0.32)],
    mid: [(-0.03, 0.370), (-0.03, 0.35), (-0.030, 0.330), (-0.03, 0.36)],
    chest: [(0.13, 0.390), (0.17, 0.370), (0.035, 0.455), (0.05, 0.32)],
    head: [(0.230, 0.690), (0.31, 0.640), (0.070, 0.730), (0.170, 0.415)],
    r_hip: [0.152, 0.228, 0.275], r_mid: [0.148, 0.205, 0.295], r_chest: [0.172, 0.170, 0.265], r_neck: [0.150, 0.142, 0.230], r_join: 0.160,
};
/// Mông to, ngực nhỏ, đầu thấp để chừa chỗ cho tai.
static RABBIT: Build = Build {
    hip: [(-0.13, 0.235), (-0.19, 0.265), (-0.055, 0.215), (-0.05, 0.32)],
    mid: [(-0.02, 0.250), (-0.01, 0.280), (-0.025, 0.305), (-0.03, 0.36)],
    chest: [(0.10, 0.275), (0.16, 0.290), (0.035, 0.400), (0.05, 0.32)],
    head: [(0.175, 0.475), (0.255, 0.460), (0.075, 0.570), (0.170, 0.405)],
    r_hip: [0.205, 0.226, 0.275], r_mid: [0.185, 0.196, 0.295], r_chest: [0.142, 0.142, 0.265], r_neck: [0.125, 0.120, 0.215], r_join: 0.145,
};

fn joint(j: &[(f64, f64); 4], p: &Pose) -> V3 {
    let q = |i: usize| v3(j[i].0, 0.0, j[i].1);
    V3::lerp(V3::lerp(V3::lerp(q(0), q(1), p.run), q(2), p.sit), q(3), p.curl)
}
fn mix(r: [f64; 3], p: &Pose) -> f64 {
    lerp(lerp(r[0], r[1], p.sit), r[2], p.curl)
}

/// Ống tay chân, thân, tai: như Renderer::limb nhưng nhận tọa độ thân.
#[allow(clippy::too_many_arguments)]
fn limb(r: &mut Renderer, v: &View, a: V3, ra: f64, b: V3, rb: f64, part: Part, u0: f64, u1: f64) {
    r.limb(v.at(a), ra * GROW, v.at(b), rb * GROW, part, u0, u1);
}

pub fn draw(r: &mut Renderer, p: &Pose, hpx: f64) {
    let skin = p.shown(); // dáng đổi giữa chừng, lúc cả hai đều là quả cầu
    r.begin(hpx);
    r.skin = p.skin;
    r.next = p.next;
    r.wipe = p.wipe;
    let j = match skin.kind {
        Kind::Gun => return gun::draw(r, p),
        Kind::Cat => &CAT,
        Kind::Dog => &DOG,
        Kind::Rabbit => &RABBIT,
    };
    let hops = skin.kind == Kind::Rabbit;
    let v = &View::new(p.yaw, p.roll);
    let ground = 1.0 - p.curl;
    let beat = (p.phase * 4.0 * PI).sin() * p.walk * ground;
    let bob = if hops { 0.0 } else { beat * lerp(0.012, 0.030, p.run) };
    // Thỏ nhảy: cả thân rời đất, đầu chồm lên lúc bật và chúi xuống lúc chạm đất.
    let cycle = p.phase * 2.0 * PI;
    let hop = if hops { cycle.sin().max(0.0) * p.walk * ground * lerp(0.050, 0.120, p.run) } else { 0.0 };
    let tilt = if hops { cycle.cos() * p.walk * ground * 0.045 } else { 0.0 };

    // Đích vỗ: điểm trên đường nhìn đi qua mép chấm, đổi ngược về tọa độ thân.
    let paw = strike_point(p, v);
    let (up, k, w) = (((paw.z - 0.30) / 0.35).clamp(0.0, 1.0), p.strike, p.wind);
    let (dip, rear) = (k * (1.0 - up), k * up);

    // Thân
    let mut hip = joint(&j.hip, p) + v3(0.0, 0.0, bob + hop - tilt * 0.5);
    let mut mid = joint(&j.mid, p) + v3(0.02 * k, 0.0, bob * 0.5 + hop - 0.03 * dip + 0.05 * rear);
    let mut chest = joint(&j.chest, p) + v3(0.045 * dip - 0.03 * w, 0.0, -bob * 0.8 + hop + tilt - 0.075 * dip + 0.11 * rear + 0.02 * w);
    let mut head = joint(&j.head, p) + v3(0.02 * dip - 0.085 * w, -p.paw * 0.02 * w, -bob * 0.4 + hop + tilt - 0.085 * dip + 0.09 * rear + 0.035 * w);
    if p.crouch > 0.0 || p.eat > 0.0 {
        let (c, e) = (p.crouch, p.eat);
        let sway = p.wiggle * 0.035 * c;
        hip = hip + v3(0.0, sway, 0.015 * c);
        mid = mid + v3(0.0, sway * 0.5, -0.02 * c);
        chest = chest + v3(0.02 * c, 0.0, -0.075 * c - 0.05 * e);
        head = head + v3(0.03 * c + 0.07 * e, 0.0, -0.12 * c - (head.z - 0.235) * e);
    }
    let (r_hip, r_mid, r_chest, r_neck) = (mix(j.r_hip, p), mix(j.r_mid, p), mix(j.r_chest, p), mix(j.r_neck, p));

    let spine = (chest - hip).unit();
    let back = v3(-spine.z, 0.0, spine.x);
    r.set_frame(false, v.at(mid), v.turn(spine), v.turn(v3(0.0, 1.0, 0.0)), v.turn(back), GROW);
    let neck = V3::lerp(chest, head, 0.55);
    for (a, ra, b, rb) in [(hip, r_hip, mid, r_mid), (mid, r_mid, chest, r_chest), (chest, r_chest, neck, r_neck), (neck, r_neck, head, j.r_join)] {
        limb(r, v, a, ra, b, rb, Part::Body, 0.0, 1.0);
    }

    draw_head(r, v, p, head, dip + 0.30 * p.crouch + 0.75 * p.eat, skin);
    draw_toy(r, p, skin);
    draw_legs(r, v, p, hip, chest, paw, skin.kind, hop);
    if hops {
        r.ball(v.at(hip + v3(-r_hip * 0.90, 0.0, 0.035)), 0.078 * GROW, Part::Tail, 0.0); // đuôi bông
    } else {
        draw_tail(r, v, p, hip, r_hip, skin.kind == Kind::Dog);
    }

    burst(r, p);

    // Bóng: elip mềm nằm trên mặt đất, lệch nhẹ sang phải như đèn trong video, co lại khi mèo nhấc người.
    r.ground_sin = v.sin_e * GROW;
    let lift = 1.0 - 0.12 * w - 0.10 * rear - 0.8 * bob.max(0.0) - 1.8 * hop;
    r.shadow = Shadow {
        x: 0.11, y: (0.5 * v.cos_e + 0.015) * GROW, angle: p.yaw, alpha: 0.24 * lift,
        long: mix([0.47, 0.40, 0.40], p) * lift * GROW, wide: mix([0.27, 0.34, 0.36], p) * lift * GROW,
        ..r.shadow
    };
    r.sheen = 0.5 + 0.5 * p.curl;
    r.end();
}

/// Đốm sáng bắn ra khi đổi con, một nửa bay phía sau.
pub fn burst(r: &mut Renderer, p: &Pose) {
    if p.spark <= 0.0 {
        return;
    }
    for i in 0..14 {
        let third = (i % 3) as f64;
        let a = i as f64 * 2.0 * PI / 14.0 + 0.35 * third;
        let go = 1.0 - (1.0 - p.spark) * (1.0 - p.spark);
        let far = 0.30 + (0.42 + 0.14 * third) * go;
        let at = v3(a.cos() * far, a.sin() * far * 0.9 + (0.5 - BALL_Z) * cos_e() - 0.10 * go, if i % 2 == 0 { 0.7 } else { -0.7 });
        r.ball(at, (0.030 + 0.014 * (i % 2) as f64) * (1.0 - p.spark).sqrt(), Part::Spark, (i % 4) as f64);
    }
}

fn strike_point(p: &Pose, v: &View) -> V3 {
    let len = (p.aim_x * p.aim_x + p.aim_y * p.aim_y).sqrt();
    let stop = (1.0 - (DOT_DIAMETER / 2.0 + 0.070) / len.max(0.2)).max(0.0); // dừng sát vành chấm
    let (sx, sy) = (p.aim_x * stop / GROW, p.aim_y * stop / GROW - 0.5 * v.cos_e); // sy tính từ mặt đất tại gốc
    let wd = ((sy + 0.06 * v.cos_e) / v.sin_e).clamp(-0.22, 0.60);
    let z = ((wd * v.sin_e - sy) / v.cos_e).clamp(0.05, 1.05);
    v3(sx * v.cos_y + wd * v.sin_y, sx * v.sin_y - wd * v.cos_y, z)
}

/// Điểm trên mặt đất (phải, về phía người xem, cao) đổi ra màn hình, theo H so với tâm con vật.
pub fn ground(g: V3) -> V3 {
    let (s, c) = (sin_e(), cos_e());
    v3(g.x, g.y * s - g.z * c + 0.5 * c, g.y * c + (g.z - BALL_Z) * s) * GROW
}

pub fn toy_radius(t: Toy) -> f64 {
    match t {
        Toy::Yarn => 0.115,
        Toy::Ball => 0.090,
        _ => 0.055,
    }
}

fn draw_toy(r: &mut Renderer, p: &Pose, skin: &Skin) {
    r.shadow.toy = 0.0;
    if p.toy == Toy::None || p.toy_size <= 0.0 {
        return;
    }
    let k = p.toy_size;
    let rad = toy_radius(p.toy) * k;
    let v = View::new(p.toy_dir, p.toy_roll);
    let (c, along) = (p.toy_at, v3(p.toy_dir.cos(), p.toy_dir.sin(), 0.0));
    let across = v3(-along.y, along.x, 0.0);
    let foot = ground(v3(c.x, c.y, 0.0));
    r.yarn_color = skin.yarn_color();
    r.toy_frame = [v.turn(v3(1.0, 0.0, 0.0)), v.turn(v3(0.0, 1.0, 0.0)), v.turn(v3(0.0, 0.0, 1.0))];
    r.shadow.toy_x = foot.x + 0.03;
    r.shadow.toy_y = foot.y;
    r.shadow.toy = if p.toy == Toy::Carrot { 0.17 * p.toy_left + 0.05 } else { rad * 1.25 } * k * (1.0 - 0.5 * f64::min(1.0, c.z));
    if p.toy == Toy::Carrot {
        // Củ nằm ngang trước mặt, bị gặm ngắn dần từ phía chóp, chỗ gặm luôn ở trước miệng
        let len = 0.30 * p.toy_left;
        let tip = c - across * (0.10 * p.toy_left);
        let top = tip + across * len;
        let thin = 0.054 - 0.036 * p.toy_left;
        r.limb(ground(tip), thin * k * GROW, ground(top), 0.056 * k * GROW, Part::Toy, 2.0, 2.0);
        for i in -1..=1 {
            let leaf = top + across * 0.12 + along * (i as f64 * 0.05) + v3(0.0, 0.0, 0.05 + 0.03 * (i & 1) as f64);
            r.limb(ground(top), 0.018 * k * GROW, ground(leaf), 0.012 * k * GROW, Part::Toy, 3.0, 3.0);
        }
        return;
    }
    r.ball(ground(c), rad * GROW, Part::Toy, if p.toy == Toy::Yarn { 0.0 } else { 1.0 });
    if p.toy != Toy::Yarn {
        return;
    }
    // Sợi len lòng thòng phía ngoài
    let mut at = v3(c.x, c.y, 0.012) + along * (rad * 0.7);
    for i in 1..=5 {
        let i = i as f64;
        let to = v3(c.x, c.y, 0.012) + along * (rad * 0.7 + 0.034 * i * k) + across * (0.035 * (i * 1.1 + p.toy_roll * 0.4).sin() * k);
        r.limb(ground(at), 0.013 * GROW * k, ground(to), 0.013 * GROW * k, Part::Toy, 4.0, 4.0);
        at = to;
    }
}

/// Vị trí mắt trên đầu: lệch ngang, lên, ra trước, rồi chân mắt, độ nhô và cỡ mắt.
struct EyePlace {
    side: f64,
    up: f64,
    front: f64,
    base: f64,
    out: f64,
    size: f64,
}

fn draw_head(r: &mut Renderer, v: &View, p: &Pose, h: V3, dip: f64, skin: &Skin) {
    let (yaw, pitch) = (p.head_yaw * (1.0 - p.curl), p.head_pitch + 0.42 * dip - 0.12 * p.wind + 0.35 * p.curl);
    let roll = p.paw * (0.16 * p.wind - 0.05 * p.strike);
    let (cy, sy, cp, sp, cr, sr) = (yaw.cos(), yaw.sin(), pitch.cos(), pitch.sin(), roll.cos(), roll.sin());
    let f = v3(cy * cp, sy * cp, -sp); // mặt nhìn tới
    let l0 = v3(-sy, cy, 0.0);
    let u0 = f.cross(l0);
    let (l, u) = (l0 * cr + u0 * sr, u0 * cr - l0 * sr); // tai trái, đỉnh đầu

    r.set_frame(true, v.at(h), v.turn(f), v.turn(l), v.turn(u), GROW);
    let mut skull = |a: V3, ra: f64, b: V3, rb: f64| limb(r, v, a, ra, b, rb, Part::Head, 0.0, 1.0);

    let eye = match skin.kind {
        Kind::Dog => {
            skull(h + l * 0.042, 0.176, h - l * 0.042, 0.176);
            skull(h + l * 0.050 - u * 0.045 + f * 0.030, 0.156, h - l * 0.050 - u * 0.045 + f * 0.030, 0.156);
            skull(h + f * 0.090 - u * 0.060, 0.108, h + f * 0.205 - u * 0.075, 0.076); // mõm dài
            r.ball(v.at(h + f * 0.262 - u * 0.042), 0.038 * GROW, Part::Nose, 0.0);
            // Tai cụp, bay lên khi chạy
            let flap = 0.040 * p.run + 0.020 * p.walk * (1.0 + (p.phase * 4.0 * PI + 1.0).sin()) + 0.05 * p.curl;
            for s in [-1.0, 1.0] {
                let e0 = h + l * (s * 0.125) + u * 0.120 - f * 0.01;
                let e1 = h + l * (s * (0.200 + flap * 0.4)) + u * (0.070 + flap) + f * 0.005;
                let e2 = h + l * (s * (0.218 + flap)) + u * (-0.090 + flap * 2.2) + f * 0.025;
                limb(r, v, e0, 0.052, e1, 0.066, Part::Ear, 0.0, 0.4);
                limb(r, v, e1, 0.066, e2, 0.048, Part::Ear, 0.4, 1.0);
            }
            EyePlace { side: 0.40, up: 0.12, front: 0.90, base: 0.042, out: 0.178, size: 0.046 }
        }
        Kind::Rabbit => {
            skull(h + l * 0.034, 0.158, h - l * 0.034, 0.158);
            skull(h + l * 0.050 - u * 0.045 + f * 0.030, 0.132, h - l * 0.050 - u * 0.045 + f * 0.030, 0.132);
            skull(h + f * 0.085 - u * 0.050, 0.092, h + f * 0.112 - u * 0.055, 0.080);
            r.ball(v.at(h + f * 0.184 - u * 0.022), 0.022 * GROW, Part::Nose, 0.0);
            // Tai dài: dựng khi nghỉ, ngả ra sau khi chạy, nảy theo bước nhảy, thỉnh thoảng giật một bên
            for s in [-1.0, 1.0] {
                let lay = 0.16 + 0.95 * p.run + 0.22 * (p.phase * 2.0 * PI).cos() * p.walk + 1.15 * p.curl * (1.0 - 0.8 * p.run);
                let open = 0.17 + if s > 0.0 { 0.45 * p.tail_flick.abs() } else { 0.0 };
                let dir = ((u * lay.cos() - f * lay.sin()) + l * (s * open)).unit();
                let e0 = h + l * (s * 0.066) + u * 0.120 - f * 0.02;
                limb(r, v, e0, 0.044, e0 + dir * 0.120, 0.057, Part::Ear, 0.0, 0.35);
                limb(r, v, e0 + dir * 0.120, 0.057, e0 + dir * 0.230, 0.054, Part::Ear, 0.35, 0.67);
                limb(r, v, e0 + dir * 0.230, 0.054, e0 + dir * 0.345, 0.028, Part::Ear, 0.67, 1.0);
            }
            EyePlace { side: 0.66, up: 0.10, front: 0.74, base: 0.034, out: 0.158, size: 0.046 }
        }
        _ => {
            // Sọ hơi dẹt ngang, má và mõm nhỏ
            skull(h + l * 0.046, 0.186, h - l * 0.046, 0.186);
            skull(h + l * 0.055 - u * 0.045 + f * 0.030, 0.165, h - l * 0.055 - u * 0.045 + f * 0.030, 0.165);
            skull(h + f * 0.110 - u * 0.075, 0.098, h + f * 0.128 - u * 0.080, 0.085);
            if !skin.black {
                r.ball(v.at(h + f * 0.206 - u * 0.046), 0.021 * GROW, Part::Nose, 0.0);
            }
            let (fold, tall) = (0.05 * p.run, 0.375 - 0.075 * p.curl);
            for s in [-1.0, 1.0] {
                let b0 = h + l * (s * 0.108) + u * 0.075 - f * 0.01;
                let tip = h + l * (s * 0.158) + u * (tall - fold * 0.3) - f * (0.02 + fold);
                let knee = V3::lerp(b0, tip, 0.52) + l * (s * 0.006);
                limb(r, v, b0, 0.122, knee, 0.066, Part::Ear, 0.0, 0.52);
                limb(r, v, knee, 0.066, tip, 0.012, Part::Ear, 0.52, 1.0);
            }
            EyePlace { side: 0.36, up: -0.04, front: 0.92, base: 0.046, out: 0.189, size: 0.065 }
        }
    };

    for (i, s) in [1.0, -1.0].into_iter().enumerate() {
        let n = (f * eye.front + l * (s * eye.side) + u * eye.up).unit();
        let c = h + l * (s * eye.base) + n * eye.out;
        let eu = (u - n * u.dot(n)).unit();
        let er = n.cross(eu) * -1.0;
        let mut rv = v.turn(er);
        if rv.x < 0.0 {
            rv = rv * -1.0; // điểm phản sáng luôn ở phía trên bên trái
        }
        r.set_eye(i, v.at(c), rv, v.turn(eu), v.turn(n), eye.size * GROW, lerp(-0.70, 1.1, p.lid));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_legs(r: &mut Renderer, v: &View, p: &Pose, hip: V3, chest: V3, strike: V3, kind: Kind, hop: f64) {
    let rabbit = kind == Kind::Rabbit;
    let (slim, haunch) = if rabbit { (0.70, 1.18) } else { (1.0, 1.0) };
    for side in [-1.0, 1.0] {
        let left = side > 0.0;
        let (front, hind) = if left { (Part::FrontL, Part::HindL) } else { (Part::FrontR, Part::HindR) };
        // Đi: hai chân chéo cùng nhịp. Chạy: hai chân trước gần như cùng vươn, hai chân sau đạp ngược pha.
        let fp = p.phase + if left { 0.0 } else { lerp(0.5, 0.14, p.run) };
        let hp = p.phase + if left { lerp(0.5, 0.52, p.run) } else { lerp(0.0, 0.64, p.run) };
        let mut fs = chest + v3(0.015, side * 0.078, -0.055);
        let hs = hip + v3(0.0, side * 0.085, -0.04);
        let mut ff = foot(v3(lerp(0.155, 0.225, p.run), side * 0.085, 0.062), fp, p);
        let mut hf = foot(v3(lerp(-0.205, -0.27, p.run), side * 0.092, 0.062), hp, p);
        let a = p.phase * 2.0 * PI;
        if rabbit {
            // Hai chân trước đón đất trước, hai chân sau vung tới đáp vượt lên phía trước.
            let reach = lerp(0.070, 0.170, p.run) * p.walk;
            ff = v3(lerp(0.130, 0.190, p.run) + (a - 0.7 * PI).cos() * reach, side * 0.060, 0.050 + hop + 0.03 * p.walk * (a + 0.4).sin().max(0.0));
            hf = v3(lerp(-0.070, -0.130, p.run) - (a - 0.35 * PI).cos() * reach, side * 0.115, 0.055 + hop + 0.03 * p.walk * (a - 1.3).sin().max(0.0));
        }
        // Báo vị trí bàn chân trên mặt đất cho phần dấu chân
        let at = if left { 0 } else { 1 };
        r.foot[at] = v.at(v3(ff.x, ff.y, 0.0));
        r.planted[at] = if rabbit { hop <= 0.0 && (a + 0.4).sin() <= 0.0 } else { (fp * 2.0 * PI).sin() <= 0.0 };
        r.foot[at + 2] = v.at(v3(hf.x, hf.y, 0.0));
        r.planted[at + 2] = if rabbit { hop <= 0.0 && (a - 1.3).sin() <= 0.0 } else { (hp * 2.0 * PI).sin() <= 0.0 };
        ff = V3::lerp(V3::lerp(ff, v3(0.125, side * 0.062, 0.060), p.sit), v3(0.08, side * 0.08, 0.22), p.curl);
        hf = V3::lerp(V3::lerp(hf, v3(0.040, side * 0.150, 0.062), p.sit), v3(0.0, side * 0.08, 0.20), p.curl);

        let mut thick = 0.0;
        if side == p.paw {
            let wind = if rabbit { v3(chest.x - 0.02, side * 0.300, 0.470) } else { v3(chest.x - 0.05, side * 0.385, 0.600) };
            ff = ff * (1.0 - p.wind - p.strike) + wind * p.wind + strike * p.strike;
            fs = fs + v3(0.03, side * 0.03, 0.045) * p.wind;
            thick = 0.012 * p.strike;
        }
        let ankle_f = V3::lerp(fs, ff, 0.62);
        let ankle_h = V3::lerp(hs, hf, 0.62) + v3(-0.018 * (1.0 - p.sit), 0.0, 0.0);
        limb(r, v, fs, (0.085 + thick) * slim, ankle_f, (0.066 + thick) * slim, front, 0.0, 0.62);
        limb(r, v, ankle_f, (0.066 + thick) * slim, ff, (0.062 + thick * 0.4) * slim, front, 0.62, 0.95);
        limb(r, v, hs, lerp(0.105, 0.130, p.sit) * haunch, ankle_h, 0.070 * haunch, hind, 0.0, 0.62);
        limb(r, v, ankle_h, 0.070 * haunch, hf, 0.062, hind, 0.62, 0.95);
        // Bàn chân tròn hơi nhô ra trước; chân sau của thỏ dài
        let toe = 0.026 * (1.0 - p.curl);
        limb(r, v, ff, 0.062 * slim, ff + v3(toe, 0.0, 0.0), 0.060 * slim, front, 1.0, 1.0);
        limb(r, v, hf, 0.062, hf + v3(if rabbit { toe * 4.5 } else { toe }, 0.0, 0.0), if rabbit { 0.050 } else { 0.060 }, hind, 1.0, 1.0);
    }
}

fn foot(rest: V3, phase: f64, p: &Pose) -> V3 {
    let (a, reach, lift) = (phase * 2.0 * PI, lerp(0.085, 0.175, p.run) * p.walk, lerp(0.060, 0.110, p.run) * p.walk);
    rest + v3(-a.cos() * reach, 0.0, a.sin().max(0.0) * lift)
}

fn draw_tail(r: &mut Renderer, v: &View, p: &Pose, hip: V3, r_hip: f64, dog: bool) {
    const N: i32 = 12;
    let len = if dog { mix([0.36, 0.36, 0.20], p) } else { mix([0.66, 0.46, 0.22], p) };
    let seg = len / N as f64;
    let flank = p.sit * if v.cos_y > 0.02 { -1.0 } else { 1.0 }; // ngồi thì đuôi vắt sang bên nhìn thấy được
    let mut at = hip + v3(-r_hip * lerp(0.80, 0.52, p.sit), flank * r_hip * 0.68, mix([0.055, -0.165, 0.0], p));
    // Chó vẫy đuôi khi đi và từng hồi khi ngồi
    let wag = if dog { (p.phase * 4.0 * PI).sin() * 0.55 * p.walk + p.tail_flick * 0.8 } else { 0.0 };
    let (thick0, thick1) = if dog { (0.047, 0.030) } else { (0.040, 0.017) };
    for i in 0..N {
        let s = (i as f64 + 0.5) / N as f64;
        let (stand, run) = if dog { (132.0 - 62.0 * s, 160.0 - 45.0 * s) } else { (148.0 - 125.0 * s + 82.0 * s * s, 178.0 - 62.0 * s) };
        let (sit, ball) = (190.0 - 12.0 * s, 230.0 + 120.0 * s);
        let a = lerp(lerp(lerp(stand, run, p.run), sit, p.sit), ball, p.curl) * PI / 180.0;
        let side = p.tail_swing * (0.35 + s) + p.tail_flick * s * s * 1.6 + flank * (1.25 - 0.95 * s) + wag * (0.4 + s);
        let (c, flat) = (a.cos(), side.cos());
        let d = v3(c * flat, side.sin() * lerp(0.8, 1.0, c.abs()), a.sin() * (0.35 + 0.65 * flat)).unit();
        let mut next = at + d * seg;
        let (u0, u1) = (i as f64 / N as f64, (i as f64 + 1.0) / N as f64);
        if p.curl < 0.5 && next.z < 0.035 {
            next.z = 0.035; // đuôi nằm trên mặt đất, không xuyên qua
        }
        limb(r, v, at, lerp(thick0, thick1, u0), next, lerp(thick0, thick1, u1), Part::Tail, u0, u1);
        at = next;
    }
}
