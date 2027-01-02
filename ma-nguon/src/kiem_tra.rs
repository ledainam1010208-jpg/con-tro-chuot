//! Kiểm tra hành vi của con vật bằng chuột giả, không đụng tới hệ thống. Chiều dài tính theo H, thời gian tính bằng giây.

use super::*;
use crate::choices::Choices;
use crate::renderer::Renderer;
use crate::rig::{self, Toy};
use crate::skins::{find, ALL};
use crate::trail::{Print, Trail};
use crate::two_fingers::{Finger, TwoFingers};

const TICK: f64 = 1.0 / 240.0;

fn mouse(h: f64) -> Input {
    Input { h, dip: h / HEIGHT_DIP, drag_px: 4.0, l: -1e6, t: -1e6, r: 1e6, b: 1e6, ..Input::default() }
}

/// Cho chuột đi theo góc deg (độ) với vận tốc speed trong t giây, gọi each sau mỗi bước.
fn go_with(b: &mut Brain, m: &mut Input, t: f64, deg: f64, speed: f64, mut each: impl FnMut(&Brain)) {
    for _ in 0..(t / TICK).round() as i32 {
        m.x += deg.to_radians().cos() * speed * TICK * m.h;
        m.y += deg.to_radians().sin() * speed * TICK * m.h;
        b.step(TICK, m);
        (m.clicks, m.wheel) = (0, 0);
        each(b);
    }
}
fn go(b: &mut Brain, m: &mut Input, t: f64, deg: f64, speed: f64) {
    go_with(b, m, t, deg, speed, |_| {});
}

/// Phần diện tích chấm bị hình con vật che.
fn covered(r: &mut Renderer, b: &Brain, h: f64) -> f64 {
    rig::draw(r, &b.pose, h);
    let (cx, cy, rad) = (r.size as f64 * 0.5 + b.pose.dot_x * h, r.size as f64 * 0.5 + b.pose.dot_y * h, h * DOT_DIAMETER / 2.0);
    let (mut hit, mut all) = (0, 0);
    for y in (cy - rad) as i32..=(cy + rad) as i32 {
        for x in (cx - rad) as i32..=(cx + rad) as i32 {
            if (x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2) > rad * rad {
                continue;
            }
            all += 1;
            let inside = x >= 0 && y >= 0 && (x as usize) < r.size && (y as usize) < r.size;
            hit += (inside && r.pixels[y as usize * r.size + x as usize] >> 24 > 150) as i32;
        }
    }
    hit as f64 / all.max(1) as f64
}

/// Mọi điểm đều là alpha nhân sẵn hợp lệ, và ở mép hình không có điểm nào đậm hơn limit.
fn sound_picture(r: &Renderer, limit: u32) -> bool {
    r.pixels.iter().enumerate().all(|(i, p)| {
        let (a, x, y) = (p >> 24, i % r.size, i / r.size);
        (p >> 16 & 255) <= a && (p >> 8 & 255) <= a && (p & 255) <= a && (a <= limit || (x > 0 && y > 0 && x < r.size - 1 && y < r.size - 1))
    })
}

#[test]
fn con_tro_khong_bi_che() {
    let (h, mut r) = (104.0, Renderer::new());
    for s in &ALL {
        for mode in ["đứng", "đi", "chạy", "ngồi", "lăn", "quay đầu"] {
            for deg in (0..360).step_by(5).map(f64::from) {
                let (mut b, mut m, mut worst, mut n) = (Brain::new(1, s), mouse(h), 0f64, 0);
                let mut look = |b: &Brain| {
                    if n % 6 == 0 {
                        worst = worst.max(covered(&mut r, b, h));
                    }
                    n += 1;
                };
                go(&mut b, &mut m, 0.5, deg, if mode == "chạy" { 18.0 } else if mode == "quay đầu" { 4.0 } else { 3.0 });
                match mode {
                    "đi" => go_with(&mut b, &mut m, 0.4, deg, 3.0, look),
                    "chạy" => go_with(&mut b, &mut m, 0.4, deg, 18.0, look),
                    "quay đầu" => go_with(&mut b, &mut m, 0.35, deg + 180.0, 4.0, look),
                    "lăn" => {
                        go(&mut b, &mut m, 0.3, 0.0, 0.0);
                        for k in 0..24 {
                            m.wheel = -1;
                            go_with(&mut b, &mut m, 0.05, 0.0, 0.0, |b| if k > 3 { look(b) });
                        }
                    }
                    _ => {
                        go(&mut b, &mut m, if mode == "đứng" { 0.4 } else { 1.2 }, 0.0, 0.0);
                        look(&b);
                    }
                }
                let limit = if mode == "quay đầu" { 0.6 } else { 0.02 }; // khi quay người, thân lướt ngang chấm trong chốc lát
                assert!(worst <= limit, "{} {mode} hướng {deg}°: che {worst:.2}", s.name);
            }
        }
    }
}

#[test]
fn vo_chan_theo_nut_chuot() {
    // Bấm ngắn vẫn đủ một nhịp khoảng 240 ms
    let (mut b, mut m) = (Brain::new(1, &ALL[0]), mouse(104.0));
    go(&mut b, &mut m, 0.5, 135.0, 3.0);
    go(&mut b, &mut m, 0.3, 0.0, 0.0);
    m.clicks = 1;
    let (mut t, mut len, mut peak) = (0.0, 0.0, 0f64);
    go_with(&mut b, &mut m, 0.6, 0.0, 0.0, |b| {
        t += TICK;
        peak = peak.max(b.pose.strike);
        if b.pose.strike > 0.0 || b.pose.wind > 0.0 {
            len = t;
        }
    });
    assert!((len - 0.24f64).abs() < 0.02 && peak > 0.99, "một nhịp dài {len:.3} giây, chạm {peak:.2}");

    // Giữ nút thì vỗ lặp và nhanh dần; kéo chuột thì thôi vỗ để chạy
    let beats = |b: &mut Brain, m: &mut Input, t: f64, speed: f64| {
        let (mut now, mut on, mut hits) = (0.0, b.pose.strike > 0.98, Vec::new());
        go_with(b, m, t, 0.0, speed, |b| {
            now += TICK;
            if b.pose.strike > 0.98 && !on {
                hits.push(now);
            }
            on = b.pose.strike > 0.98;
        });
        hits
    };
    let (mut b, mut m) = (Brain::new(1, &ALL[0]), mouse(104.0));
    (m.down, m.clicks) = (true, 1);
    let hits = beats(&mut b, &mut m, 3.0, 0.0);
    let (first, last) = (hits[1] - hits[0], hits[hits.len() - 1] - hits[hits.len() - 2]);
    assert!((0.23..0.28).contains(&first) && (0.14..0.17).contains(&last), "nhịp {first:.3} -> {last:.3}");
    assert!(beats(&mut b, &mut m, 0.5, 6.0).len() <= 1 && b.dragging && b.pose.strike == 0.0 && b.pose.walk > 0.5, "đang kéo mà vẫn vỗ");

    // Bấm đúp: đúng hai nhịp
    let (mut b, mut m) = (Brain::new(1, &ALL[0]), mouse(104.0));
    m.clicks = 1;
    let first = beats(&mut b, &mut m, 0.18, 0.0).len();
    m.clicks = 1;
    assert_eq!(first + beats(&mut b, &mut m, 1.0, 0.0).len(), 2);
}

#[test]
fn lan_theo_con_lan() {
    for way in [-1, 1] {
        let (mut b, mut m) = (Brain::new(1, &ALL[0]), mouse(104.0));
        let spin = |b: &mut Brain, m: &mut Input| {
            let (mut turned, mut last, mut t, mut end) = (0.0, b.pose.roll, 0.0, 0.0);
            go_with(b, m, 3.0, 0.0, 0.0, |b| {
                t += TICK;
                turned += (b.pose.roll - last + PI).rem_euclid(2.0 * PI) - PI;
                last = b.pose.roll;
                if b.pose.curl > 0.0 {
                    end = t;
                }
            });
            (turned, end)
        };
        m.wheel = way;
        let (turned, end) = spin(&mut b, &mut m);
        assert!((turned.abs() - 2.0 * PI).abs() < 0.2 && turned.signum() == -way as f64 * WHEEL_DOWN_ROLL && end < 1.4 && b.pose.curl == 0.0, "một nấc {way}: {turned:.2} rad trong {end:.2} giây");
        for _ in 0..60 {
            m.wheel = way;
            go(&mut b, &mut m, 0.05, 0.0, 0.0);
        }
        let (_, end) = spin(&mut b, &mut m);
        assert!(end < 1.3, "cuộn dài xong còn lăn {end:.2} giây");
    }
}

#[test]
fn ngoi_nghi_va_bat_day() {
    let (mut b, mut m) = (Brain::new(1, &ALL[0]), mouse(104.0));
    go(&mut b, &mut m, 0.5, 0.0, 3.0);
    go(&mut b, &mut m, 0.55, 0.0, 0.0);
    assert!(b.pose.sit < 0.05, "ngồi quá sớm");
    go(&mut b, &mut m, 0.5, 0.0, 0.0);
    assert_eq!(b.pose.sit, 1.0);
    // Rung tay nhẹ không làm con vật đổi hướng hay đứng dậy
    let dot = b.pose.dot_x;
    for i in 0..60 {
        m.x += if i % 2 == 0 { 1.5 } else { -1.5 };
        go(&mut b, &mut m, 0.02, 0.0, 0.0);
    }
    assert!((b.pose.dot_x - dot).abs() < 0.05 && b.pose.sit == 1.0, "rung nhẹ mà đổi dáng");
    let (mut idle, mut all) = (0, 0);
    go_with(&mut b, &mut m, 3.0, 0.0, 0.0, |b| {
        all += 1;
        idle += !b.active as i32;
    });
    assert!(idle * 10 > all * 6, "ngồi yên mà vẫn vẽ {} trên {all} khung", all - idle);
    go(&mut b, &mut m, 0.15, 0.0, 4.0);
    assert_eq!(b.pose.sit, 0.0);

    // Ngồi lâu có chớp mắt và động đuôi, ở nhịp nghỉ thật của ứng dụng
    let (mut b, mut m) = (Brain::new(3, &ALL[0]), mouse(65.0));
    go(&mut b, &mut m, 0.5, 90.0, 3.0);
    go(&mut b, &mut m, 1.5, 0.0, 0.0);
    b.play_rest = f64::MAX;
    let (mut t, mut blinks, mut flicks, mut shut, mut swinging) = (0.0, 0, 0, false, false);
    while t < 60.0 {
        let dt = if b.active { 1.0 / 80.0 } else { 0.1 };
        t += dt;
        b.step(dt, &m);
        blinks += (b.pose.lid < 0.5 && !shut) as i32;
        shut = b.pose.lid < 0.5;
        let on = b.pose.tail_flick != 0.0 || (swinging && b.active);
        flicks += (on && !swinging) as i32;
        swinging = on;
    }
    assert!((8..=25).contains(&blinks) && flicks >= 4, "{blinks} lần chớp, {flicks} lần động đuôi");

    // Vào ô nhập chữ thì mờ đi trong khoảng 100 ms, ra thì hiện lại
    let (mut b, mut m) = (Brain::new(1, &ALL[0]), mouse(104.0));
    go(&mut b, &mut m, 0.5, 0.0, 0.0);
    m.hide = true;
    let (mut t, mut gone) = (0.0, 0.0);
    go_with(&mut b, &mut m, 0.5, 0.0, 0.0, |b| {
        t += TICK;
        if b.alpha > 0.0 {
            gone = t;
        }
    });
    m.hide = false;
    go(&mut b, &mut m, 0.12, 0.0, 0.0);
    assert!((0.08..0.12).contains(&gone) && b.alpha == 1.0, "mờ trong {gone:.3} giây");
}

#[test]
fn nam_tron_trong_man_hinh() {
    let (h, mut r) = (65.0, Renderer::new());
    for (x, y) in [0.0, 960.0, 1919.0].into_iter().flat_map(|x| [0.0, 600.0, 1199.0].map(|y| (x, y))) {
        for (deg, s) in (0..360).step_by(45).map(f64::from).flat_map(|deg| [(deg, &ALL[0]), (deg, &ALL[5])]) {
            let (mut b, mut m) = (Brain::new(1, s), Input { l: 0.0, t: 0.0, r: 1920.0, b: 1200.0, ..mouse(h) });
            (m.x, m.y) = (x - deg.to_radians().cos() * 100.0, y - deg.to_radians().sin() * 100.0);
            go(&mut b, &mut m, 0.5, deg, 200.0 / h);
            go(&mut b, &mut m, 0.3, 0.0, 0.0);
            let out = (27.0 - b.center_x).max(b.center_x - 1893.0).max(40.0 - b.center_y).max(b.center_y - 1163.0) / h;
            assert!(out < 0.02 && covered(&mut r, &b, h) < 0.02, "{} ở ({x}, {y}) tới từ {deg}°: lấn {out:.2}", s.name);
        }
    }
}

#[test]
fn dau_chan_dung_cho() {
    let (h, mut r) = (65.0, Renderer::new());
    let wide = |p: &Print| {
        let dark = p.pixels.iter().enumerate().filter(|(_, c)| *c >> 24 > 90).map(|(i, _)| i % p.size);
        dark.clone().max().unwrap_or(0).saturating_sub(dark.min().unwrap_or(0)) > 11
    };
    for s in ALL.iter().filter(|s| s.kind != Kind::Gun) {
        let mut hind = false;
        for speed in [1.5, 4.0, 14.0] {
            let (mut b, mut m, mut t) = (Brain::new(1, s), mouse(h), Trail::new());
            let mut walk = |b: &mut Brain, m: &mut Input, time: f64, speed: f64| {
                let mut count = 0;
                go_with(b, m, time, 20.0, speed, |b| {
                    rig::draw(&mut r, &b.pose, h);
                    t.step(TICK, b, &r, h, true);
                    for i in 0..t.prints.len() {
                        if !std::mem::take(&mut t.prints[i].fresh) {
                            continue;
                        }
                        count += 1;
                        let p = &t.prints[i];
                        hind |= s.kind != Kind::Rabbit || (speed > 10.0 && p.size > 0 && wide(p)); // thỏ chạy nhanh vẫn phải có dấu chân sau dài
                        assert!((p.x - b.center_x).abs() <= 0.75 * h && (b.center_y - 0.1 * h..=b.center_y + 0.8 * h).contains(&p.y), "{}: dấu chân đặt xa con vật", s.name);
                        let near = t.prints.iter().enumerate().any(|(j, q)| j != i && q.level > 0 && q.age > 0.0 && q.age < 0.5 && (p.x - q.x).abs() + (p.y - q.y).abs() < 0.14 * h);
                        assert!(!near, "{}: dấu chân chồng nhau", s.name);
                    }
                });
                (count, t.any())
            };
            assert!(walk(&mut b, &mut m, 1.5, speed).0 >= 6, "{}: quá ít dấu chân ở tốc độ {speed}", s.name);
            walk(&mut b, &mut m, 0.3, 0.0);
            assert_eq!(walk(&mut b, &mut m, 1.5, 0.0), (0, false), "{}: đứng yên mà còn dấu chân", s.name);
            for _ in 0..20 {
                m.wheel = -1;
                assert_eq!(walk(&mut b, &mut m, 0.05, 0.0).0, 0, "{}: lăn mà có dấu chân", s.name);
            }
        }
        assert!(hind, "{}: thiếu dấu chân sau", s.name);
    }
}

#[test]
fn doi_con_vat() {
    let (h, mut r) = (65.0, Renderer::new());
    for (from, to) in ALL.iter().flat_map(|a| ALL.iter().map(move |b| (a, b))).filter(|(a, b)| a != b) {
        let (mut b, mut m) = (Brain::new(1, from), mouse(h));
        go(&mut b, &mut m, 0.4, 30.0, 3.0);
        go(&mut b, &mut m, 1.2, 0.0, 0.0);
        b.set_skin(to);
        let (mut k, mut end) = (0, 0);
        go_with(&mut b, &mut m, 1.6, 0.0, 0.0, |b| {
            k += 1;
            if b.pose.next.is_some() || b.pose.curl > 0.0 || b.pose.spark > 0.0 {
                end = k;
            }
            if k % 8 == 0 {
                rig::draw(&mut r, &b.pose, h);
                assert!(sound_picture(&r, 60), "{} -> {}: hình hỏng hoặc bị cắt", from.name, to.name);
            }
        });
        assert!(b.pose.skin == to && b.pose.next.is_none() && b.pose.curl == 0.0 && end < 288, "{} -> {} chưa xong sau {end} bước", from.name, to.name);
    }
    // Đổi dồn dập khi đang chạy: dừng ở con chọn cuối
    let (mut b, mut m) = (Brain::new(1, &ALL[0]), mouse(h));
    go(&mut b, &mut m, 0.5, 0.0, 3.0);
    for i in [1, 2, 3, 0, 4] {
        b.set_skin(&ALL[i]);
        go(&mut b, &mut m, 0.23, 0.0, 20.0);
    }
    go(&mut b, &mut m, 1.5, 0.0, 0.0);
    assert!(b.pose.skin == &ALL[4] && b.pose.next.is_none() && b.pose.curl == 0.0);
}

#[test]
fn hinh_khong_bi_cat_o_moi_co() {
    let mut r = Renderer::new();
    for s in &ALL {
        for h in [39.0, 65.0, 104.0, 208.0] {
            let (mut b, mut m, mut k) = (Brain::new(1, s), mouse(h), 0);
            let mut look = |b: &Brain| {
                k += 1;
                if k % 7 == 0 {
                    rig::draw(&mut r, &b.pose, h);
                    assert!(sound_picture(&r, 200), "{} cao {h}: hình hỏng hoặc bị cắt ở bước {k}", s.name);
                }
            };
            for deg in (0..360).step_by(45).map(f64::from) {
                go_with(&mut b, &mut m, 0.5, deg, 14.0, &mut look);
            }
            (m.down, m.clicks) = (true, 1);
            go_with(&mut b, &mut m, 1.5, 0.0, 0.0, &mut look);
            m.down = false;
            for way in [-1, 1] {
                for _ in 0..12 {
                    m.wheel = way;
                    go_with(&mut b, &mut m, 0.08, 0.0, 0.0, &mut look);
                }
            }
        }
    }
}

#[test]
fn tu_choi_khi_vang_nguoi() {
    let (h, mut r) = (65.0, Renderer::new());
    for s in &ALL {
        let (mut toy, mut tease) = (false, false);
        for deg in (0..360).step_by(15).map(f64::from) {
            let (mut b, mut m) = (Brain::new(deg as i32 + 1, s), Input { l: -400.0, t: -400.0, r: 400.0, b: 400.0, ..mouse(h) });
            go(&mut b, &mut m, 0.5, deg, 3.0);
            (m.x, m.y) = (0.0, 0.0);
            go(&mut b, &mut m, 1.3, 0.0, 0.0);
            let (mut t, mut first, mut n) = (0.0, 0.0, 0);
            go_with(&mut b, &mut m, 30.0, 0.0, 0.0, |b| {
                t += TICK;
                if b.play_t < 0.0 {
                    return;
                }
                if first == 0.0 {
                    first = t;
                }
                toy |= b.with_toy;
                tease |= !b.with_toy;
                n += 1;
                if n % 12 == 0 {
                    let c = covered(&mut r, b, h);
                    assert!(b.pose.strike >= 0.3 || c <= 0.10, "{} hướng {deg}°: lúc chơi che con trỏ {c:.2}", s.name);
                    assert!(sound_picture(&r, 60), "{} hướng {deg}°: lúc chơi bị cắt hình", s.name);
                }
            });
            assert!((4.3..5.3).contains(&first), "{}: bắt đầu chơi sau {first:.1} giây", s.name);
            // Có người động vào giữa lúc chơi với đồ chơi: bỏ chơi ngay
            let mut wait = 0;
            while !(b.play_t >= 0.0 && (b.with_toy || s.kind == Kind::Gun)) && wait < 240 {
                go(&mut b, &mut m, 0.25, 0.0, 0.0);
                wait += 1;
            }
            go(&mut b, &mut m, 1.5, 0.0, 0.0);
            let (mut k, mut gone) = (0, 0);
            go_with(&mut b, &mut m, 0.5, 40.0, 5.0, |b| {
                k += 1;
                if b.pose.toy != Toy::None {
                    gone = k;
                }
            });
            assert!(gone < 60 && b.play_t < 0.0 && b.pose.sit == 0.0 && b.pose.walk > 0.5, "{} hướng {deg}°: động chuột mà chưa bỏ chơi", s.name);
        }
        assert!(toy != (s.kind == Kind::Gun) && tease, "{}: thiếu một kiểu chơi", s.name);
        // Con trỏ nằm trong ô nhập chữ thì không chơi
        let (mut b, mut m) = (Brain::new(5, s), mouse(h));
        go(&mut b, &mut m, 0.5, 0.0, 3.0);
        m.hide = true;
        go_with(&mut b, &mut m, 12.0, 0.0, 0.0, |b| assert!(b.play_t < 0.0));
    }
}

/// Khẩu súng: bấm bao nhiêu lần thì bắn bấy nhiêu phát, đúng chỗ bấm, xong thì im hẳn.
#[test]
fn sung_ban_moi_lan_bam() {
    let (h, gun, mut r) = (104.0, find("sung").unwrap(), Renderer::new());
    let holes = |t: &Trail| t.prints.iter().filter(|p| p.level > 0).count();
    for deg in (0..360).step_by(15).map(f64::from) {
        let (mut b, mut m, mut t) = (Brain::new(1, gun), mouse(h), Trail::new());
        go(&mut b, &mut m, 0.6, deg, 4.0);
        go(&mut b, &mut m, 1.5, 0.0, 0.0);
        rig::draw(&mut r, &b.pose, h);
        let quiet = r.pixels.clone();
        // Nòng chĩa đúng vào con trỏ, báng ở dưới trừ khi chĩa gần thẳng đứng
        let g = b.pose.gun;
        let (ahead, side) = (b.pose.dot_x * g.aim.cos() + b.pose.dot_y * g.aim.sin(), b.pose.dot_x * g.aim.sin() - b.pose.dot_y * g.aim.cos());
        assert!(ahead > 0.7 && (side - 0.107 * g.flip.cos()).abs() < 0.01, "hướng {deg}°: đường đạn lệch {side:.3}");
        assert!(g.aim.cos().abs() < 0.35 || g.aim.cos() * g.flip.cos() > 0.0, "hướng {deg}°: súng lộn ngược");

        let mut shoot = |b: &mut Brain, m: &mut Input, time: f64| {
            let mut bright = 0;
            m.clicks = 1;
            go_with(b, m, time, 0.0, 0.0, |b| {
                rig::draw(&mut r, &b.pose, h);
                t.step(TICK, b, &r, h, true);
                bright = bright.max(r.pixels.iter().filter(|&&p| p == 0xFFFFD45C).count());
            });
            (bright, holes(&t), t.prints.iter().rev().find(|p| p.level > 0).map_or((0.0, 0.0), |p| (p.x, p.y)))
        };
        let (bright, n, at) = shoot(&mut b, &mut m, 0.15);
        assert!(bright > 60 && n == 1 && at == (m.x, m.y), "hướng {deg}°: {bright} điểm lửa, {n} lỗ đạn ở {at:?}");
        assert!(shoot(&mut b, &mut m, 0.15).1 == 2 && b.shots == 2, "bấm đúp phải ra hai phát");
        m.down = true;
        assert!(shoot(&mut b, &mut m, 1.0).1 == 3 && b.shots == 3, "giữ nút chỉ ra một phát");
        m.down = false;
        go_with(&mut b, &mut m, 3.0, 0.0, 0.0, |b| t.step(TICK, b, &r, h, true));
        assert!(holes(&t) == 0 && b.pose.gun.shot < 0.0 && !b.active, "hướng {deg}°: bắn xong chưa im");
        rig::draw(&mut r, &b.pose, h);
        b.pose.gun.chamber = g.chamber; // ổ đạn đã quay ba nấc, là nửa vòng
        rig::draw(&mut r, &b.pose, h);
        let changed = quiet.iter().zip(&r.pixels).filter(|(a, b)| a != b).count();
        assert!(changed < 40, "hướng {deg}°: dáng nghỉ lệch {changed} điểm so với trước khi bắn");
        // Trong ô nhập chữ thì súng đang ẩn, không để lại lỗ đạn
        m.hide = true;
        go(&mut b, &mut m, 0.3, 0.0, 0.0);
        m.clicks = 1;
        go_with(&mut b, &mut m, 0.2, 0.0, 0.0, |b| t.step(TICK, b, &r, h, true));
        assert_eq!(holes(&t), 0, "bắn lúc đang ẩn mà có lỗ đạn");
    }
    // Con vật thì chỉ vỗ, không bắn
    let (mut b, mut m) = (Brain::new(1, &ALL[1]), mouse(h));
    m.clicks = 1;
    go(&mut b, &mut m, 0.5, 0.0, 0.0);
    assert!(b.shots == 0 && b.pose.gun.shot < 0.0);
}

/// Đường vuốt hai ngón ghi lại trên máy thật (touchpad cao 2742 đơn vị), mẫu cách nhau 0,1 giây, máy gửi khoảng 140 gói mỗi giây.
#[test]
fn vuot_hai_ngon() {
    const TALL: f64 = 2742.0;
    let swipe = |path: &[[f64; 4]]| {
        let (mut g, mut up, mut down) = (TwoFingers::default(), 0, 0);
        for w in path.windows(2) {
            for k in 0..13 {
                let at = |n: usize| w[0][n] + (w[1][n] - w[0][n]) * k as f64 / 13.0;
                let s = g.frame(&[Finger { id: 0, x: at(0), y: at(1) }, Finger { id: 1, x: at(2), y: at(3) }], TALL);
                up += (s < 0) as i32;
                down += (s > 0) as i32;
            }
        }
        (up, down)
    };
    let (up, down) = swipe(&[[3024.0, 1341.0, 2407.0, 1851.0], [3057.0, 1166.0, 2403.0, 1707.0], [3067.0, 1005.0, 2399.0, 1547.0], [3105.0, 787.0, 2419.0, 1308.0], [3155.0, 609.0, 2460.0, 1085.0]]);
    assert!(up >= 8 && down == 0, "vuốt lên: {up} lên, {down} xuống");
    let (up, down) = swipe(&[[3174.0, 404.0, 2521.0, 801.0], [3137.0, 490.0, 2490.0, 883.0], [3067.0, 649.0, 2420.0, 1073.0], [3007.0, 786.0, 2363.0, 1263.0], [2956.0, 910.0, 2334.0, 1415.0], [2850.0, 1243.0, 2282.0, 1782.0], [2764.0, 1544.0, 2247.0, 2107.0]]);
    assert!(down >= 12 && up == 0, "vuốt xuống: {up} lên, {down} xuống");
    let (up, down) = swipe(&[[1000.0, 1000.0, 1600.0, 1000.0], [1000.0, 1030.0, 1600.0, 1026.0], [1002.0, 1062.0, 1601.0, 1055.0], [1003.0, 1095.0, 1602.0, 1088.0], [1003.0, 1130.0, 1602.0, 1121.0], [1003.0, 1166.0, 1602.0, 1156.0]]);
    assert!(down >= 2 && up == 0, "vuốt chậm: {up} lên, {down} xuống");
    assert_eq!(swipe(&[[1000.0, 1000.0, 1600.0, 1000.0], [1008.0, 1012.0, 1594.0, 993.0], [995.0, 990.0, 1607.0, 1010.0], [1004.0, 1009.0, 1599.0, 1004.0]]), (0, 0), "để yên");
    assert_eq!(swipe(&[[1000.0, 900.0, 1600.0, 1500.0], [1100.0, 1050.0, 1500.0, 1350.0], [1200.0, 1150.0, 1400.0, 1250.0]]), (0, 0), "chụm");
    assert_eq!(swipe(&[[1000.0, 1000.0, 1600.0, 1000.0], [1200.0, 1020.0, 1800.0, 1015.0], [1500.0, 1060.0, 2100.0, 1050.0], [1800.0, 1110.0, 2400.0, 1100.0]]), (0, 0), "vuốt ngang");
    let mut g = TwoFingers::default();
    assert!((0..60).all(|i| g.frame(&[Finger { id: 0, x: 1000.0, y: 1000.0 + 20.0 * i as f64 }], TALL) == 0), "một ngón");
}

#[test]
fn lua_chon_luu_va_doc_lai() {
    let mine = Choices { dot: true, prints: false, sound: false, size: 175, skin: find("tho").unwrap() };
    assert!(Choices::parse(&mine.text()) == mine);
    let first = Choices::parse("che-do=cham\r\nkich-thuoc=100\r\n"); // tệp của bản đầu tiên
    assert!(first == Choices { dot: true, ..Choices::default() });
    assert!(Choices::parse("kich-thuoc=9999\r\ncon-vat=rong\r\n===\r\nxyz") == Choices::default());
}
