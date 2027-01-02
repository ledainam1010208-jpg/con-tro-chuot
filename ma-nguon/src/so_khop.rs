//! Chạy một kịch bản cố định rồi so từng dòng với chuan.txt: trạng thái và mọi điểm ảnh phải giống hệt. Tệp chuẩn đầu tiên do bản C# 2.3.0 tạo ra.
//! Khi cố ý đổi dáng, hành vi hay màu lông: đặt biến môi trường GHI_CHUAN=1 rồi chạy cargo test để ghi lại tệp chuẩn.
//! Hàm sin, cos, atan2 của mỗi hệ điều hành lệch nhau ở chữ số cuối, nên phép so tuyệt đối này chỉ chạy trên Windows, nơi tệp chuẩn được tạo.

use crate::brain::{Brain, Input};
use crate::math::PI;
use crate::renderer::Renderer;
use crate::sitter::{track, Sitter, HEIGHT, TRACK_COUNT};
use crate::skins::ALL;
use crate::trail::Trail;
use crate::{rig, trail::Print};

struct Dice(u32);
impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 16 & 0x7FFF) as f64 / 32768.0
    }
}

const START: u64 = 14695981039346656037;
const PRIME: u64 = 1099511628211;
fn mix(mut h: u64, mut v: u64) -> u64 {
    for _ in 0..8 {
        h = (h ^ (v & 255)).wrapping_mul(PRIME);
        v >>= 8;
    }
    h
}
fn mix_f(h: u64, v: &[f64]) -> u64 {
    v.iter().fold(h, |h, v| mix(h, v.to_bits()))
}
fn mix_px(h: u64, px: &[u32]) -> u64 {
    px.iter().fold(h, |h, &p| (h ^ p as u64).wrapping_mul(PRIME))
}

fn play(out: &mut Vec<String>, who: usize, h: f64) {
    let mut dice = Dice(who as u32 * 7919 + 17);
    let (mut b, mut r, mut t, mut hash) = (Brain::new(who as i32 * 31 + 5, &ALL[who]), Renderer::new(), Trail::new(), START);
    let mut m = Input { h, dip: h / 52.0, drag_px: 8.0, l: 0.0, t: 0.0, r: 2048.0, b: 1536.0, x: 900.0, y: 700.0, ..Input::default() };
    let (mut act, mut drawn, mut left, mut dx, mut dy) = (1, 0, 1.0, 0.0, 0.0);
    for frame in 0..9000 {
        let dt = if act == 8 { 0.05 } else { 1.0 / 60.0 * (0.8 + 0.4 * dice.roll()) };
        m.clicks = 0;
        m.wheel = 0;
        left -= dt;
        if left <= 0.0 {
            (m.down, m.hide, dx, dy) = (false, false, 0.0, 0.0);
            act = (dice.roll() * 9.0) as i32;
            left = 0.2 + dice.roll();
            let (a, speed) = (dice.roll() * 2.0 * PI, h * (1.0 + 18.0 * dice.roll()));
            match act {
                0 | 4 => (dx, dy) = (a.cos() * speed, a.sin() * speed),
                1 => left *= 2.5,
                6 => m.hide = true,
                7 => b.set_skin(&ALL[(dice.roll() * 5.0) as usize]),
                8 => left = 14.0 + 6.0 * dice.roll(),
                _ => {}
            }
            if (2..=4).contains(&act) {
                m.clicks = 1;
            }
            m.down = act == 3 || act == 4;
        }
        if act == 2 && dice.roll() < 0.06 {
            m.clicks = 1;
        }
        if act == 5 && dice.roll() < 0.3 {
            m.wheel = if frame / 40 & 1 == 0 { -1 } else { 1 };
        }
        m.x = (m.x + dx * dt).clamp(0.0, 2047.0);
        m.y = (m.y + dy * dt).clamp(0.0, 1535.0);
        b.step(dt, &m);
        hash = mix_f(hash, &[b.center_x, b.center_y, b.alpha, b.yaw(), b.pose.yaw, b.pose.phase, b.pose.sit, b.pose.toy_roll, b.pose.head_yaw]);
        let draw = frame % 5 == 0;
        if draw {
            rig::draw(&mut r, &b.pose, h);
            drawn += 1;
        }
        t.step(dt, &b, &r, h, draw);
        if !draw || drawn % 4 != 0 {
            continue;
        }
        let shown: Vec<&Print> = t.prints.iter().filter(|p| p.level > 0).collect();
        let pic = shown.iter().fold(mix_px(START, &r.pixels), |h, p| mix(mix_f(mix_px(h, &p.pixels), &[p.x, p.y]), p.level as u64));
        out.push(format!("{} {} {} {} {} {:016x} {:016x}", ALL[who].id, frame, act, b.active as i32, shown.len(), hash, pic));
    }
}

fn sit(out: &mut Vec<String>, who: usize) {
    let mut dice = Dice(who as u32 * 131 + 3);
    let (mut s, mut r, mut h) = (Sitter::new(&ALL[who], who as i32 * 7 + 3), Renderer::new(), START);
    let (mut hover, mut outside, mut x, mut y) = (false, who % 2 == 0, 0.0, 0.0);
    for i in 0..900 {
        hover ^= dice.roll() < 0.02;
        outside ^= dice.roll() < 0.01;
        x += dice.roll() * 40.0 - 20.0;
        y += dice.roll() * 20.0 - 10.0;
        s.advance(1.0 / 30.0, x, y, hover, outside, i > 800);
        h = mix_f(h, &[s.opacity()]);
        if let Some(p) = s.take() {
            rig::draw(&mut r, &p, HEIGHT * 2.0);
            h = mix_px(h, &r.pixels);
        }
        if i % 50 == 49 {
            out.push(format!("ngoi {} {} {:016x}", ALL[who].id, i, h));
        }
    }
    for k in 0..TRACK_COUNT {
        let (p, a, c, o) = track(&ALL[who], k, 2.0);
        h = mix_f(mix_px(h, &p.pixels), &[a, c, o]);
    }
    out.push(format!("dau {} {:016x}", ALL[who].id, h));
}

#[test]
#[cfg(windows)]
fn khop_tung_diem_anh_voi_tep_chuan() {
    let mut out = Vec::new();
    for (who, h) in [78.0, 104.0, 156.0, 104.0, 208.0].into_iter().enumerate() {
        play(&mut out, who, h);
    }
    (0..5).for_each(|who| sit(&mut out, who));
    play(&mut out, 5, 104.0); // khẩu súng có từ bản 3.1, xếp cuối để các dòng cũ giữ nguyên chỗ
    sit(&mut out, 5);
    if std::env::var_os("GHI_CHUAN").is_some() {
        std::fs::write("src/chuan.txt", out.join("\n") + "\n").unwrap();
        return;
    }
    let want: Vec<&str> = include_str!("chuan.txt").lines().collect();
    assert_eq!(out.len(), want.len(), "số dòng");
    let bad: Vec<usize> = (0..out.len()).filter(|&i| out[i] != want[i]).collect();
    for &i in bad.iter().take(12) {
        println!("chuẩn {}\nđược  {}", want[i], out[i]);
    }
    assert!(bad.is_empty(), "{} trên {} dòng lệch", bad.len(), out.len());
}

/// Dữ liệu tiếng kêu đúng định dạng mà phần phát tiếng trông đợi: WAV 16 bit một kênh, đầu tệp 44 byte.
#[test]
fn tieng_keu_dung_dinh_dang() {
    for s in &ALL {
        assert_eq!((&s.wav[..4], &s.wav[36..40]), (&b"RIFF"[..], &b"data"[..]), "{}", s.id);
        assert_eq!(u32::from_le_bytes(s.wav[40..44].try_into().unwrap()) as usize, s.wav.len() - 44, "{}", s.id);
    }
}
