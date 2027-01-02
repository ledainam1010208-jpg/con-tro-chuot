//! Khẩu súng ổ quay: nòng chĩa vào con trỏ, mỗi lần bấm chuột là một phát bắn.
//! Trục súng: x dọc nòng, y sang trái, z lên trên, gốc ở cò súng, đơn vị H.

use crate::math::{ease, lerp, v3, PI, TAU, V3};
use crate::renderer::{Renderer, Shadow};
use crate::rig::{burst, Pose, GROW};
use crate::skins::Part;

pub const REACH: f64 = 0.86; // cò súng cách con trỏ
pub const SHOT_TIME: f64 = 0.80; // hết khói
pub const TILT: f64 = 0.36; // nghiêng nhẹ để thấy mặt trên của súng
const MUZZLE: f64 = 0.55;
const BORE: f64 = 0.10; // độ cao của nòng so với cò

#[derive(Clone, Copy, Debug)]
pub struct Gun {
    pub aim: f64,     // hướng nòng trên màn hình
    pub flip: f64,    // góc xoay quanh nòng, để báng luôn ở dưới
    pub depth: f64,   // góc nòng chĩa về phía người xem
    pub low: f64,     // hạ thấp, khi nằm trong nhà
    pub shot: f64,    // số giây từ phát bắn gần nhất, âm nếu không có
    pub kick: f64,    // độ giật
    pub chamber: f64, // góc ổ đạn
    pub hit_x: f64,   // chỗ trúng đạn so với tâm hình, theo H
    pub hit_y: f64,
}

impl Gun {
    pub const fn new() -> Gun {
        Gun { aim: 0.0, flip: TILT, depth: 0.20, low: 0.0, shot: -1.0, kick: 0.0, chamber: 0.0, hit_x: 0.0, hit_y: 0.0 }
    }
}

// Chất liệu, khớp với GUN_COLORS trong renderer.rs
const STEEL: f64 = 0.0;
const DARK: f64 = 1.0;
const WOOD: f64 = 2.0;
const BRASS: f64 = 3.0;
const HOLE: f64 = 4.0;
// Màu sáng rực, khớp với SPARK_COLORS trong renderer.rs
const YELLOW: f64 = 0.0;
const WHITE: f64 = 1.0;
const ORANGE: f64 = 4.0;
const SMOKE: f64 = 5.0;

/// Hướng nòng để đường đạn đi đúng vào con trỏ ở (x, y): nòng cao hơn cò nên phải chúi xuống một chút.
pub fn aim_at(x: f64, y: f64, flip: f64) -> f64 {
    y.atan2(x) + (BORE * GROW * flip.cos() / x.hypot(y).max(0.3)).asin()
}

/// Xoay quanh trục ngang của súng tại điểm about, chiều dương là chúi nòng xuống, như chiều lăn của các con vật.
fn pitch(p: V3, about: V3, a: f64) -> V3 {
    let (q, c, s) = (p - about, a.cos(), a.sin());
    about + v3(q.x * c + q.z * s, q.y, -q.x * s + q.z * c)
}

pub fn draw(r: &mut Renderer, p: &Pose) {
    let g = &p.gun;
    // Đổi qua lại với con vật: súng thu nhỏ đúng lúc con vật là quả cầu
    let size = if p.next.is_some() { GROW * lerp(0.60, 1.0, (2.0 * p.wipe - 1.0).abs()) } else { GROW };
    let (ca, sa, cb, sb) = (g.aim.cos(), g.aim.sin(), g.depth.cos(), g.depth.sin());
    let along = v3(ca * cb, sa * cb, sb);
    let up = v3(sa, -ca, 0.0) * g.flip.cos() + v3(-ca * sb, -sa * sb, cb) * g.flip.sin();
    let left = up.cross(along);
    let center = v3(0.0, 0.016 * (p.phase * 4.0 * PI).sin() * p.walk + g.low, 0.0);

    let recoil = -0.46 * g.kick;
    let sway = p.roll - 0.24 * p.sit - 0.16 * p.tail_swing - 0.10 * p.tail_flick;
    let place = |q: V3| pitch(pitch(q, v3(-0.24, 0.0, -0.20), recoil) - v3(0.09 * g.kick, 0.0, 0.0), v3(0.0, 0.0, -0.05), sway);
    let view = |q: V3| along * q.x + left * q.y + up * q.z;
    let at = |x: f64, y: f64, z: f64| center + view(place(v3(x, y, z))) * size;
    let turn = |q: V3| view(pitch(q, V3::default(), recoil + sway));
    r.set_frame(false, at(0.0, 0.0, 0.0), turn(v3(1.0, 0.0, 0.0)), turn(v3(0.0, 1.0, 0.0)), turn(v3(0.0, 0.0, 1.0)), size);

    let mut tube = |a: V3, ra: f64, b: V3, rb: f64, what: f64| r.limb(a, ra * size, b, rb * size, Part::Gun, what, what);
    // Nòng, vành miệng nòng, đầu ruồi
    tube(at(0.12, 0.0, BORE), 0.047, at(0.47, 0.0, BORE), 0.043, STEEL);
    tube(at(0.12, 0.0, BORE - 0.062), 0.024, at(0.36, 0.0, BORE - 0.056), 0.020, DARK);
    tube(at(0.475, 0.0, BORE), 0.053, at(0.50, 0.0, BORE), 0.053, DARK);
    tube(at(0.515, 0.0, BORE), 0.036, at(0.522, 0.0, BORE), 0.034, HOLE);
    tube(at(0.43, 0.0, BORE + 0.050), 0.012, at(0.47, 0.0, BORE + 0.066), 0.013, DARK);
    // Khung
    tube(at(-0.13, 0.0, 0.160), 0.028, at(0.14, 0.0, 0.152), 0.026, STEEL);
    tube(at(-0.13, 0.0, -0.022), 0.036, at(0.13, 0.0, -0.022), 0.034, STEEL);
    tube(at(-0.145, 0.0, 0.135), 0.046, at(-0.145, 0.0, 0.0), 0.056, STEEL);
    tube(at(0.125, 0.0, 0.135), 0.034, at(0.125, 0.0, 0.0), 0.034, STEEL);
    // Ổ đạn: sáu ngăn xếp vòng quanh, mỗi phát quay một nấc
    tube(at(-0.07, 0.0, 0.066), 0.058, at(0.075, 0.0, 0.066), 0.058, HOLE);
    for i in 0..6 {
        let (s, c) = (g.chamber + i as f64 * TAU / 6.0).sin_cos();
        let (y, z) = (0.062 * c, 0.066 + 0.062 * s);
        tube(at(-0.066, y, z), 0.034, at(0.070, y, z), 0.034, DARK);
        tube(at(-0.094, y, z), 0.022, at(-0.092, y, z), 0.022, BRASS);
    }
    // Búa, cò, vòng cò
    let cock = 0.05 * (1.0 - ease(g.kick * 1.5));
    tube(at(-0.165, 0.0, 0.150), 0.022, at(-0.195 - cock, 0.0, 0.215 - 0.4 * cock), 0.018, DARK);
    tube(at(0.005, 0.0, -0.045), 0.012, at(-0.010, 0.0, -0.100), 0.011, DARK);
    let ring = |i: i32| {
        let (s, c) = (-PI + i as f64 * PI / 6.0).sin_cos();
        at(-0.005 + 0.082 * c, 0.0, -0.055 + 0.082 * s)
    };
    for i in 0..6 {
        tube(ring(i), 0.014, ring(i + 1), 0.014, STEEL);
    }
    // Báng gỗ cong, loe ở đáy, đinh đồng hai bên
    let grip = [(-0.150, 0.000, 0.052), (-0.192, -0.080, 0.056), (-0.240, -0.170, 0.062), (-0.278, -0.255, 0.070), (-0.292, -0.300, 0.072)];
    for w in grip.windows(2) {
        tube(at(w[0].0, 0.0, w[0].1), w[0].2, at(w[1].0, 0.0, w[1].1), w[1].2, WOOD);
    }
    for side in [-1.0, 1.0] {
        tube(at(-0.212, side * 0.050, -0.118), 0.018, at(-0.213, side * 0.050, -0.119), 0.018, BRASS);
    }

    if g.shot >= 0.0 {
        fire(r, g, at(MUZZLE, 0.0, BORE), turn(v3(1.0, 0.0, 0.0)), turn(v3(0.0, 0.0, 1.0)), size);
    }
    burst(r, p);

    // Súng lơ lửng, chỉ có bóng mềm phía dưới
    r.planted = [true; 4]; // không có bàn chân nên không có dấu chân
    r.ground_sin = 0.42;
    r.shadow = Shadow { x: 0.10, y: 0.54, long: 0.42, wide: 0.30, angle: 0.0, alpha: 0.15, toy: 0.0, ..r.shadow };
    r.end();
}

/// Lửa ở miệng nòng, tia đạn, tia lửa chỗ trúng đạn và khói. Tất cả tính từ số giây sau phát bắn.
fn fire(r: &mut Renderer, g: &Gun, muzzle: V3, along: V3, up: V3, size: f64) {
    let t = g.shot;
    let near = v3(g.hit_x, g.hit_y, 0.9);
    if t < 0.085 {
        let k = 1.0 - t / 0.085;
        let side = along.cross(up);
        let mut flame = |a: f64, b: f64, far: f64, wide: f64, color: f64, front: f64| {
            let d = along * a.cos() + (up * b.cos() + side * b.sin()) * a.sin();
            let z = v3(0.0, 0.0, front);
            r.limb(muzzle + z, wide * k * size, muzzle + d * (far * (0.55 + 0.45 * k)) + z, 0.004, Part::Spark, color, color);
        };
        for i in 0..5 {
            let b = i as f64 * TAU / 5.0 + g.chamber;
            flame(0.95, b, 0.20, 0.050, ORANGE, 0.0);
            flame(0.50, b + 0.6, 0.23, 0.046, YELLOW, 0.05);
        }
        flame(0.0, 0.0, 0.30, 0.060, YELLOW, 0.06);
        flame(0.0, 0.0, 0.19, 0.046, WHITE, 0.14);
    }
    if g.hit_x.abs().max(g.hit_y.abs()) < 1.10 { // chuột đã đi xa thì chỗ trúng đạn nằm ngoài hình
        let (head, tail) = ((t + 0.014) / 0.045, (t - 0.008) / 0.045);
        if tail < 1.0 {
            let path = |f: f64| V3 { z: 0.8, ..V3::lerp(muzzle, near, f.clamp(0.10, 1.0)) };
            r.limb(path(tail), 0.006, path(head), 0.014, Part::Spark, YELLOW, YELLOW);
        }
        let e = (t - 0.022) / 0.30;
        if (0.0..1.0).contains(&e) {
            let go = 1.0 - (1.0 - e) * (1.0 - e);
            for i in 0..9 {
                let (s, c) = (i as f64 * TAU / 9.0 + g.chamber * 1.7).sin_cos();
                let far = 0.07 + (0.13 + 0.05 * (i % 3) as f64) * go;
                let spark = near + v3(c * far, s * far * 0.9 + 0.10 * e * e, 0.0);
                r.ball(spark, 0.021 * (1.0 - e), Part::Spark, [YELLOW, WHITE, ORANGE][i % 3]);
            }
        }
    }
    for i in 0..5 {
        let i = i as f64;
        let e = (t - 0.04 - 0.045 * i) / 0.57;
        if (0.0..1.0).contains(&e) {
            let drift = v3(0.045 * (i * 2.1 + 4.0 * e).sin(), -(0.04 + 0.34 * e), -0.05 * i);
            r.ball(muzzle + along * (0.04 + 0.02 * i) + drift, (0.040 + 0.008 * i) * (PI * e).sin().sqrt(), Part::Spark, SMOKE);
        }
    }
}
