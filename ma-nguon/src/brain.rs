//! Biến chuyển động chuột thành tư thế con vật. Không biết gì về hệ điều hành nên chạy thử và kiểm tra được ở đâu cũng được.

use crate::config::*;
use crate::gun;
use crate::math::{ease, follow, toward, v3, wrap, Random, PI, TAU};
use crate::rig::{ground, toy_radius, Pose, Toy};
use crate::skins::{Kind, Who};

/// Đầu vào mỗi khung hình. Tọa độ và biên màn hình tính bằng pixel thật.
#[derive(Clone, Copy, Default)]
pub struct Input {
    pub x: f64,
    pub y: f64,
    pub h: f64,
    pub dip: f64,
    pub drag_px: f64,
    pub l: f64,
    pub t: f64,
    pub r: f64,
    pub b: f64,
    pub down: bool,
    pub hide: bool,
    pub clicks: i32, // số lần nhấn và số nấc cuộn (âm = xuống) từ khung trước
    pub wheel: i32,
}

pub struct Brain {
    rnd: Random,
    now: f64,
    px: f64,
    py: f64,
    vx: f64,
    vy: f64,
    anchor_x: f64,
    anchor_y: f64,
    last_move: f64,
    last_busy: f64,
    started: bool,
    heading: f64,
    yaw: f64,
    head_yaw: f64,
    sit: f64,
    curl: f64,
    roll: f64,
    roll_vel: f64,
    last_wheel: f64,
    roll_dir: f64,
    rolling: bool,
    beat_t: f64,
    beat_speed: f64,
    beats: i32,
    again: bool,
    pending: bool,
    was_down: bool,
    dragging: bool,
    down_x: f64,
    down_y: f64,
    blink_at: f64,
    flick_at: f64,
    swing: f64,
    blinking: bool,
    flicking: bool,
    morph: f64,
    // --- Tự chơi khi vắng người ---
    calm_since: f64,
    play_t: f64,
    play_end: f64,
    play_rest: f64,
    play_turn: f64,
    play_dir: f64,
    toy_size: f64,
    toy_side: f64,
    toy_far: f64,
    hit_at: f64,
    next_bat: f64,
    orbit: f64,
    played: i32,
    bats: usize,
    orbit_way: f64,
    with_toy: bool,
    play_beat: bool,
    orbits: bool,
    strolling: bool,
    last_x: f64,
    last_y: f64,
    stroll_yaw: f64,
    stroll_w: f64,
    roomy: f64,
    // --- Khẩu súng ---
    armed: f64, // 0 là con vật, 1 là súng; ở giữa khi đang đổi
    side: f64,  // 0 chĩa sang phải, 1 sang trái
    turned: f64,
    twirl: f64,
    pub shots: usize,
    /// Chỗ viên đạn gần nhất bắn trúng, pixel thật.
    pub hit_x: f64,
    pub hit_y: f64,

    pub pose: Pose,
    pub center_x: f64,
    pub center_y: f64,
    pub alpha: f64,
    /// false khi con vật đứng yên hẳn, không cần vẽ lại.
    pub active: bool,
}

/// Đổi hướng trên màn hình thành hướng trên mặt đất nhìn chếch.
fn deep(a: f64) -> f64 {
    (a.sin() * DEPTH).atan2(a.cos())
}

fn hump(t: f64, a: f64, b: f64, soft: f64) -> f64 {
    ease((t - a) / soft) * (1.0 - ease((t - b + soft) / soft))
}

fn offset(angle: f64) -> (f64, f64) {
    let mut k = angle / (PI / 8.0);
    k -= (k / 16.0).floor() * 16.0;
    let (i, t) = (k as usize % 16, k - k.floor());
    let j = (i + 1) % 16;
    (OFFSET_X[i] + (OFFSET_X[j] - OFFSET_X[i]) * t, OFFSET_Y[i] + (OFFSET_Y[j] - OFFSET_Y[i]) * t)
}

/// Gần mép màn hình thì chọn phía đặt con vật gần hướng cũ nhất mà không bị cắt.
fn keep_on_screen(want: f64, m: &Input, gun: bool) -> f64 {
    let (mut best, mut cost) = (want, f64::MAX);
    for i in 0..=12 {
        for s in [-1.0, 1.0] {
            let a = want + s * i as f64 * PI / 12.0;
            let (ox, oy) = if gun { (-gun::REACH * a.cos(), -gun::REACH * a.sin()) } else { offset(a) };
            let (cx, cy) = (m.x + ox * m.h, m.y + oy * m.h);
            let over = (m.l - (cx - 0.36 * m.h)).max(0.0) + (cx + 0.36 * m.h - m.r).max(0.0) + (m.t - (cy - 0.52 * m.h)).max(0.0) + (cy + 0.52 * m.h - m.b).max(0.0);
            if i == 0 && over == 0.0 {
                return want;
            }
            let c = over / m.h * 8.0 + i as f64 * 0.08;
            if c < cost {
                cost = c;
                best = a;
            }
        }
    }
    best
}

impl Brain {
    pub fn new(seed: i32, skin: Who) -> Brain {
        Brain {
            rnd: Random::new(seed), now: 0.0, px: 0.0, py: 0.0, vx: 0.0, vy: 0.0, anchor_x: 0.0, anchor_y: 0.0, last_move: -9.0, last_busy: 0.0, started: false, heading: PI / 4.0, yaw: PI / 4.0, head_yaw: PI / 4.0,
            sit: 0.0, curl: 0.0, roll: 0.0, roll_vel: 0.0, last_wheel: -9.0, roll_dir: 0.0, rolling: false, beat_t: -1.0, beat_speed: 1.0, beats: 0, again: false, pending: false, was_down: false, dragging: false,
            down_x: 0.0, down_y: 0.0, blink_at: 2.0, flick_at: 3.0, swing: 0.0, blinking: false, flicking: false, morph: -1.0, calm_since: -1.0, play_t: -1.0, play_end: 0.0, play_rest: PLAY_DELAY, play_turn: 0.0,
            play_dir: 0.0, toy_size: 0.0, toy_side: 0.0, toy_far: 0.0, hit_at: 0.0, next_bat: 0.0, orbit: 0.0, played: 0, bats: 0, orbit_way: 0.0, with_toy: false, play_beat: false, orbits: false, strolling: false,
            last_x: 0.0, last_y: 0.0, stroll_yaw: 0.0, stroll_w: 0.0, roomy: 0.0, armed: 0.0, side: 0.0, turned: 0.0, twirl: 0.0, shots: 0, hit_x: 0.0, hit_y: 0.0, pose: Pose::new(skin), center_x: 0.0, center_y: 0.0, alpha: 0.0, active: false,
        }
    }

    /// Con vật đang được chọn (kể cả khi đang đổi dở).
    pub fn skin(&self) -> Who {
        self.pose.next.unwrap_or(self.pose.skin)
    }

    /// Đổi con vật: con cũ cuộn tròn, xoay một vòng, lông quét sang con mới rồi mở người.
    pub fn set_skin(&mut self, skin: Who) {
        if skin == self.skin() {
            return;
        }
        if !self.started {
            self.pose.skin = skin; // chưa hiện lần nào thì không cần hiệu ứng
            return;
        }
        self.pose.skin = self.pose.shown(); // đổi tiếp khi đang đổi dở: đi từ con đang thấy
        self.pose.next = Some(skin);
        self.pose.wipe = 0.0;
        self.morph = 0.0;
        if !self.rolling && self.curl == 0.0 {
            self.roll = 0.0;
            self.roll_vel = 0.0;
        }
        self.rolling = true;
        self.last_wheel = self.now;
        self.roll_dir = 1.0;
        self.beat_t = -1.0;
    }

    /// Hướng đi trên màn hình.
    pub fn yaw(&self) -> f64 {
        self.yaw
    }

    pub fn step(&mut self, dt: f64, m: &Input) {
        if !self.started {
            self.started = true;
            (self.px, self.anchor_x, self.py, self.anchor_y) = (m.x, m.x, m.y, m.y);
        }
        let dt = dt.clamp(0.0005, 0.15);
        self.now += dt;
        let gun = self.pose.shown().kind == Kind::Gun;

        // --- Vận tốc và hướng ---
        let a = follow(dt, VELOCITY_TAU);
        self.vx += ((m.x - self.px) / dt / m.h - self.vx) * a;
        self.vy += ((m.y - self.py) / dt / m.h - self.vy) * a;
        self.px = m.x;
        self.py = m.y;
        let (ax, ay, speed) = (m.x - self.anchor_x, m.y - self.anchor_y, (self.vx * self.vx + self.vy * self.vy).sqrt());
        if ax * ax + ay * ay > DEAD_ZONE_DIP * DEAD_ZONE_DIP * m.dip * m.dip {
            self.heading = if speed > 0.3 { self.vy.atan2(self.vx) } else { ay.atan2(ax) };
            self.anchor_x = m.x;
            self.anchor_y = m.y;
            self.last_move = self.now;
        }
        let moving = self.now - self.last_move < STOP_DELAY;

        let disturbed = moving || m.down || m.clicks > 0 || m.wheel != 0 || m.hide || self.rolling || self.pose.gun.shot >= 0.0 || self.morph >= 0.0 || (self.beat_t >= 0.0 && !self.play_beat);
        self.step_play(dt, m, disturbed);
        let aim = keep_on_screen(self.heading, m, gun) + self.orbit;
        let before = self.yaw;
        self.yaw = wrap(self.yaw + (wrap(aim - self.yaw) * follow(dt, TURN_TAU)).clamp(-22.0 * dt, 22.0 * dt));
        self.head_yaw = wrap(self.head_yaw + (wrap(aim - self.head_yaw) * follow(dt, HEAD_TAU)).clamp(-34.0 * dt, 34.0 * dt));
        let turn_rate = wrap(self.yaw - before) / dt;

        // --- Nút chuột, kéo, vỗ ---
        if m.clicks > 0 || (m.down && !self.was_down) {
            self.down_x = m.x;
            self.down_y = m.y;
            self.dragging = false;
        }
        if m.down && !self.dragging && (m.x - self.down_x).abs().max((m.y - self.down_y).abs()) > m.drag_px {
            self.dragging = true;
        }
        if !m.down {
            self.dragging = false;
        }
        self.was_down = m.down;
        if m.clicks > 0 {
            self.play_beat = false;
            if gun {
                self.shoot(m);
            } else if self.beat_t < 0.0 {
                self.start_beat();
                self.pose.paw = if self.yaw.cos() < 0.0 { 1.0 } else { -1.0 }; // giơ chân ở phía người xem để thấy rõ
            } else {
                self.pending = true; // bấm đúp: nối thêm đúng một nhịp
            }
            self.rolling = false;
        }
        if self.dragging {
            self.beat_t = -1.0;
            self.pending = false;
        }
        self.step_swipe(dt, m.down && !self.dragging && !gun);

        // --- Lăn khi cuộn ---
        if m.wheel != 0 && !self.dragging {
            if !self.rolling && self.curl == 0.0 {
                self.roll = 0.0;
                self.roll_vel = 0.0;
            }
            self.rolling = true;
            self.last_wheel = self.now;
            self.roll_dir = if m.wheel < 0 { WHEEL_DOWN_ROLL } else { -WHEEL_DOWN_ROLL };
        }
        self.step_roll(dt, speed);
        self.step_morph(dt);

        // --- Bước chân ---
        let mut want_move = if moving && !self.rolling { (speed / WALK_SPEED).clamp(0.35, 1.0) } else { 0.0 };
        let mut want_run = if moving && !self.rolling { ease((speed - WALK_SPEED) / (RUN_SPEED - WALK_SPEED)) } else { 0.0 };
        self.step_stroll(dt, &mut want_move, &mut want_run);
        let p = &mut self.pose;
        p.walk += (want_move - p.walk) * follow(dt, if want_move > p.walk { 0.04 } else { 0.075 });
        p.run += (want_run - p.run) * follow(dt, if want_run > p.run { 0.06 } else { 0.10 });
        if p.walk < 0.01 && !moving && !self.strolling {
            p.walk = 0.0;
            p.run = 0.0;
            p.phase = 0.0;
        }
        p.phase = (p.phase + dt * (2.1 + 2.7 * p.run) * if p.walk > 0.0 { 1.0 } else { 0.0 }) % 1000.0;

        // --- Ngồi ---
        let busy = moving || m.down || self.pose.gun.shot >= 0.0 || self.rolling || self.curl > 0.0 || (self.beat_t >= 0.0 && !self.play_beat) || self.morph >= 0.0;
        if busy {
            self.last_busy = self.now;
        }
        let want_sit = self.now - self.last_busy > SIT_DELAY;
        let rest = want_sit && self.play_t < 0.0;
        let sit_to = if rest { 1.0 } else { 0.0 };
        self.sit = toward(self.sit, sit_to, dt / if rest { SIT_TIME } else if self.play_t >= 0.0 { 0.24 } else { STAND_TIME });

        let idle_anim = self.step_idle();

        // --- Đuôi trễ sau hông, đánh ngược với thân khi vỗ ---
        let p = &mut self.pose;
        let want_swing = (turn_rate * 0.06).clamp(-1.1, 1.1) + (p.phase * TAU).sin() * 0.16 * p.walk + p.paw * (0.55 * p.strike - 0.35 * p.wind);
        self.swing += (want_swing - self.swing) * follow(dt, 0.07);

        // --- Ghép tư thế ---
        let (body, s) = (deep(self.yaw), ease(self.sit));
        let to_viewer = wrap(PI / 2.0 - body);
        let bias = if to_viewer.abs() < 2.2 { (to_viewer * 0.6).clamp(-SIT_TURN_TO_VIEWER, SIT_TURN_TO_VIEWER) * s } else { 0.0 }; // xoay nửa chừng, không chính diện hẳn
        p.yaw = body + bias;
        if self.stroll_w > 0.0 {
            p.yaw += wrap(self.stroll_yaw - p.yaw) * ease(self.stroll_w);
        }
        if self.play_turn > 0.0 {
            p.yaw += wrap(self.play_dir - p.yaw) * ease(self.play_turn);
        }
        p.head_yaw = -wrap(deep(self.head_yaw) - body).clamp(-1.0, 1.0);
        p.head_pitch = 0.06 * p.run;
        p.sit = s;
        p.curl = ease(self.curl);
        p.roll = wrap(self.roll) * p.curl;
        p.tail_swing = self.swing;

        let (mut ox, mut oy) = offset(self.yaw);
        if self.armed > 0.0 {
            let w = ease(self.armed);
            ox += (-gun::REACH * self.yaw.cos() - ox) * w;
            oy += (-gun::REACH * self.yaw.sin() - oy) * w;
        }
        let off = 1.0 + 0.27 * ease(self.roomy) + RUN_GAP * p.run + BALL_GAP / (ox * ox + oy * oy).sqrt() * p.curl;
        ox *= off;
        oy *= off;
        let lag = LAG_TIME.min(LAG_MAX / speed.max(0.001));
        ox -= self.vx * lag;
        oy -= self.vy * lag;
        // Phần còn lấn mép (nhất là ở góc) thì đẩy con vật vào trong, tức là ra xa chấm chứ không đè lên chấm.
        let keep = |v: f64, lo: f64, hi: f64| if v < lo { lo } else if v > hi { hi } else { v };
        self.center_x = keep(m.x + ox * m.h, m.l + 0.42 * m.h, m.r - 0.42 * m.h);
        self.center_y = keep(m.y + oy * m.h, m.t + 0.62 * m.h, m.b - 0.58 * m.h);
        p.dot_x = (m.x - self.center_x) / m.h;
        p.dot_y = (m.y - self.center_y) / m.h;
        (p.aim_x, p.aim_y) = (p.dot_x, p.dot_y);
        if self.toy_size > 0.0 {
            let t = ground(p.toy_at);
            (p.aim_x, p.aim_y) = (t.x, t.y);
        }

        let gun_moves = self.step_gun(dt, m, gun);
        let p = &self.pose;

        let alpha_to = if m.hide { 0.0 } else { 1.0 };
        self.alpha = toward(self.alpha, alpha_to, dt / FADE_TIME);

        self.active = busy || gun_moves || self.play_t >= 0.0 || self.toy_size > 0.0 || self.play_turn > 0.0 || self.stroll_w > 0.0 || idle_anim || p.walk > 0.0 || speed > 0.02 || wrap(aim - self.yaw).abs() > 0.004 || self.swing.abs() > 0.01
            || self.sit != sit_to || !want_sit || p.wind > 0.0 || p.strike > 0.0 || self.alpha != alpha_to;
    }

    // ---------- Khẩu súng ----------

    fn shoot(&mut self, m: &Input) {
        self.shots += 1;
        self.hit_x = m.x;
        self.hit_y = m.y;
        self.sit = 0.0; // đang nghỉ thì bật dậy ngay để nòng thẳng vào con trỏ
        let g = &mut self.pose.gun;
        g.shot = 0.0;
        g.kick = (g.kick + 1.0).min(1.3);
    }

    /// Hướng nòng, độ giật, ổ đạn. Trả về còn đang chuyển động hay không.
    fn step_gun(&mut self, dt: f64, m: &Input, gun: bool) -> bool {
        let to = if gun { 1.0 } else { 0.0 };
        self.armed = if self.now <= dt { to } else { toward(self.armed, to, dt / 0.22) };
        if !gun && self.armed == 0.0 {
            return false;
        }
        let p = &mut self.pose;
        let g = &mut p.gun;
        let toward_dot = p.dot_y.atan2(p.dot_x);
        // Qua phương thẳng đứng thì súng xoay nửa vòng quanh nòng để báng luôn ở dưới; có khoảng trễ nên không lật qua lật lại
        if toward_dot.cos().abs() > 0.22 {
            self.side = if toward_dot.cos() < 0.0 { 1.0 } else { 0.0 };
        }
        self.turned = if self.now <= dt { self.side } else { toward(self.turned, self.side, dt / 0.24) };
        g.flip = gun::TILT + (PI - 2.0 * gun::TILT) * ease(self.turned);
        g.aim = gun::aim_at(p.dot_x, p.dot_y, g.flip);
        if g.shot >= 0.0 {
            g.shot = if g.shot > gun::SHOT_TIME { -1.0 } else if g.shot == 0.0 { 0.001 } else { g.shot + dt };
        }
        g.kick = if g.kick < 0.01 { 0.0 } else { g.kick * (-dt / 0.075).exp() };
        g.chamber += (self.shots as f64 * TAU / 6.0 - g.chamber) * follow(dt, 0.035);
        g.hit_x = (self.hit_x - self.center_x) / m.h;
        g.hit_y = (self.hit_y - self.center_y) / m.h;
        if self.play_t < 0.0 {
            self.twirl = toward(wrap(self.twirl), 0.0, dt * 20.0);
        }
        p.roll = wrap(p.roll + self.twirl);
        self.armed != to || self.turned != self.side || g.kick > 0.0 || self.twirl != 0.0
    }

    /// Súng tự múa: xoay hai vòng quanh ngón tay, dừng lại ngắm, rồi xoay ngược về.
    fn step_twirl(&mut self) {
        let t = self.play_t;
        self.twirl = -2.0 * TAU * (ease((t - 0.25) / 1.05) - ease((t - 1.85) / 1.05));
    }

    fn start_beat(&mut self) {
        self.beat_t = 0.0;
        self.beat_speed = 1.0;
        self.beats = 0;
        self.again = false;
        self.pending = false;
    }

    fn step_swipe(&mut self, dt: f64, hold: bool) {
        let p = &mut self.pose;
        if self.beat_t < 0.0 {
            let keep = (-dt / 0.035).exp();
            p.wind = if p.wind < 0.01 { 0.0 } else { p.wind * keep };
            p.strike = if p.strike < 0.01 { 0.0 } else { p.strike * keep };
            return;
        }
        let old = self.beat_t;
        self.beat_t += dt * self.beat_speed;
        if old < HOLD_END && self.beat_t >= HOLD_END {
            self.again = hold || self.pending;
            if hold && self.beats == 0 {
                self.beat_speed = (SWIPE_END - LIFT_END) / REPEAT_SLOW;
            }
        }
        if self.beat_t >= SWIPE_END {
            if self.again && (hold || self.pending) {
                // Các nhịp nối bắt đầu từ lúc chân đã giơ sẵn, nhanh dần khi giữ nút.
                let period = REPEAT_SLOW + (REPEAT_FAST - REPEAT_SLOW) * f64::min(1.0, self.beats as f64 / REPEAT_RAMP);
                self.beats += 1;
                self.beat_t = LIFT_END + (self.beat_t - SWIPE_END);
                self.beat_speed = (SWIPE_END - LIFT_END) / period;
            } else if self.pending {
                self.beat_t = 0.0;
                self.beat_speed = 1.0;
            } else {
                self.beat_t = -1.0;
                p.strike = 0.0;
                return; // chân đang giơ (nếu có) tự hạ dần
            }
            self.again = false;
            self.pending = false;
        }
        let t = self.beat_t;
        if t < LIFT_END {
            p.wind = p.wind.max(ease(t / LIFT_END));
            p.strike = 0.0;
        } else if t < REACH_END {
            let e = ease((t - LIFT_END) / (REACH_END - LIFT_END));
            p.wind = 1.0 - e;
            p.strike = e;
        } else if t < HOLD_END {
            p.wind = 0.0;
            p.strike = 1.0;
        } else {
            let e = ease((t - HOLD_END) / (SWIPE_END - HOLD_END));
            p.strike = 1.0 - e;
            p.wind = if self.again { e } else { 0.0 };
        }
    }

    fn step_play(&mut self, dt: f64, m: &Input, disturbed: bool) {
        if self.beat_t < 0.0 {
            self.play_beat = false;
        }
        if disturbed {
            if self.play_t >= 0.0 {
                self.end_play();
            }
            self.calm_since = -1.0;
            self.played = 0;
            self.play_rest = PLAY_DELAY;
        } else if self.play_t < 0.0 {
            if self.sit < 1.0 || self.alpha < 1.0 {
                self.calm_since = -1.0;
            } else if self.calm_since < 0.0 {
                self.calm_since = self.now;
            } else if self.now - self.calm_since >= self.play_rest {
                self.start_play(m);
            }
        }
        if self.play_t >= 0.0 {
            self.play_t += dt;
            if self.pose.skin.kind == Kind::Gun {
                self.step_twirl();
            } else if !self.with_toy {
                self.step_tease();
            } else if self.pose.skin.kind == Kind::Rabbit {
                self.step_carrot();
            } else {
                self.step_ball();
            }
            if self.play_t >= self.play_end {
                self.end_play();
            }
        }
        let t = self.play_t;
        let toy = t >= 0.0 && self.with_toy && t < self.play_end - 0.35;
        let to = |on: bool| if on { 1.0 } else { 0.0 };
        // Quay người ngay cạnh con trỏ thì đầu có thể lướt qua nó: lùi ra trước khi quay, quay xong mới lại gần.
        self.roomy = toward(self.roomy, to(self.play_turn > 0.0 || self.stroll_w > 0.0 || (t >= 0.0 && (self.with_toy || (self.orbits && t > 1.5 && t < 3.9)))), dt / 0.22);
        self.play_turn = toward(self.play_turn, to(toy && t > 0.22), dt / if disturbed { 0.10 } else { 0.32 });
        let p = &mut self.pose;
        self.toy_size = toward(self.toy_size, to(toy && !(p.toy == Toy::Carrot && p.toy_left <= 0.0)), dt / if disturbed { 0.10 } else { 0.22 });
        p.toy_size = ease(self.toy_size) * (1.0 + 0.25 * (PI * self.toy_size).sin()); // nảy nhẹ khi hiện ra
        if self.toy_size <= 0.0 {
            p.toy = Toy::None;
        }
        if t < 0.0 {
            p.crouch = toward(p.crouch, 0.0, dt / 0.12);
            p.eat = toward(p.eat, 0.0, dt / 0.12);
        }
    }

    fn start_play(&mut self, m: &Input) {
        self.play_t = 0.0;
        self.bats = 0;
        self.hit_at = -9.0;
        self.calm_since = -1.0;
        self.orbit = 0.0;
        self.strolling = false;
        self.with_toy = if self.played == 0 { self.rnd.coin() } else { !self.with_toy }; // lần đầu ngẫu nhiên, sau đó thay phiên
        self.played += 1;
        self.play_rest = if self.played >= PLAY_TIMES { PLAY_REST_LONG } else { PLAY_REST_MIN + self.rnd.double() * (PLAY_REST_MAX - PLAY_REST_MIN) };
        if self.with_toy && (self.pose.skin.kind == Kind::Gun || !self.place_toy(m)) {
            self.with_toy = false; // không đủ chỗ cho đồ chơi thì đùa với con trỏ
        }
        self.orbit_way = if self.rnd.coin() { 1.0 } else { -1.0 };
        // Chạy vòng quanh con trỏ chỉ khi bốn phía đều đủ chỗ
        self.orbits = m.x - m.l > 1.2 * m.h && m.r - m.x > 1.2 * m.h && m.y - m.t > 1.4 * m.h && m.b - m.y > 1.4 * m.h;
        self.next_bat = 0.95;
        self.toy_side = 0.0;
        self.play_end = if self.with_toy { if self.pose.skin.kind == Kind::Rabbit { 6.9 } else { 7.2 } } else if self.orbits { 6.4 } else { 4.2 };
        if self.pose.skin.kind == Kind::Gun {
            (self.orbits, self.play_end) = (false, 3.1);
        }
    }

    /// Tìm hướng đặt đồ chơi: trong màn hình, không đè con trỏ, và ưu tiên góc nghiêng để thấy cả mặt con vật lẫn đường lăn.
    fn place_toy(&mut self, m: &Input) -> bool {
        let p = &mut self.pose;
        let mut best = 9.0;
        for i in 0..24 {
            let a = i as f64 * TAU / 24.0;
            let mut cost = (a.sin() - 0.5).abs();
            let mut r = 0.30;
            while r <= 1.0 {
                let mut z = 0.1;
                while z < 0.6 {
                    let mut back = 1.0;
                    while back < 1.3 {
                        let g = ground(v3(a.cos() * r, a.sin() * r, z));
                        let (x, y) = (self.center_x + g.x * m.h, self.center_y + g.y * m.h);
                        let (dx, dy) = (g.x - p.dot_x * back, g.y - p.dot_y * back);
                        if x < m.l + 0.2 * m.h || x > m.r - 0.2 * m.h || y < m.t + 0.1 * m.h || y > m.b - 0.15 * m.h || dx * dx + dy * dy < 0.26 * 0.26 {
                            cost += 10.0;
                        }
                        back += 0.27; // con vật lùi xa con trỏ một chút khi chơi
                    }
                    z += if p.skin.kind == Kind::Dog { 0.2 } else { 1.0 }; // bóng của chó còn nảy lên cao
                }
                r += 0.115;
            }
            if wrap(a - deep(self.yaw)).abs() > 1.9 {
                cost += 10.0; // không quay đuôi vào con trỏ
            }
            if cost < best {
                best = cost;
                self.play_dir = a;
            }
        }
        if best > 5.0 {
            return false;
        }
        p.toy = match p.skin.kind {
            Kind::Dog => Toy::Ball,
            Kind::Rabbit => Toy::Carrot,
            _ => Toy::Yarn,
        };
        p.toy_dir = self.play_dir;
        p.toy_roll = 0.0;
        p.toy_left = 1.0;
        self.toy_far = 0.9;
        self.move_toy(0.9, 0.0, 0.0);
        true
    }

    fn move_toy(&mut self, far: f64, side: f64, high: f64) {
        let (r, c, s) = (toy_radius(self.pose.toy), self.play_dir.cos(), self.play_dir.sin());
        self.pose.toy_roll += (far - self.toy_far) / r;
        self.toy_far = far;
        self.pose.toy_at = v3(far * c - side * s, far * s + side * c, r + high);
    }

    fn end_play(&mut self) {
        self.play_t = -1.0;
        self.orbit = 0.0;
        self.strolling = false;
    }

    fn bat(&mut self) {
        if self.beat_t >= 0.0 {
            return;
        }
        self.start_beat();
        self.play_beat = true;
        self.pose.paw = if self.pose.yaw.cos() < 0.0 { 1.0 } else { -1.0 };
    }

    /// Đùa với con trỏ: rình và lắc mông, vỗ, chạy một vòng quanh nó, rồi vỗ tiếp.
    fn step_tease(&mut self) {
        let t = self.play_t;
        let second = if self.orbits { 4.15 } else { 2.05 };
        self.pose.crouch = hump(t, 0.20, 1.02, 0.16).max(hump(t, second, second + 0.72, 0.16));
        self.pose.wiggle = (t * 2.0 * PI * 4.2).sin();
        let at = [1.00, 1.32, second + 0.70, second + 1.00, second + 1.30];
        if self.bats < at.len() && t >= at[self.bats] {
            self.bat();
            self.bats += 1;
        }
        self.strolling = self.orbits && t > 1.85 && t < 3.85;
        self.orbit = if !self.orbits || t <= 1.85 { 0.0 } else { self.orbit_way * TAU * ease((t - 1.85) / 2.0) };
    }

    /// Mèo vờn cuộn len, chó hất bóng: vật chơi lăn ra xa rồi lăn về.
    fn step_ball(&mut self) {
        const HOME: f64 = 0.54;
        const TRIP: f64 = 0.95;
        let (now, dog) = (self.play_t, self.pose.toy == Toy::Ball);
        if now < 0.6 {
            self.move_toy(0.9 + (HOME - 0.9) * ease(now / 0.6), 0.0, 0.0);
        }
        if now >= self.next_bat && now < self.play_end - 1.5 {
            self.bat();
            self.hit_at = now + 0.10;
            self.next_bat = now + 1.12 + self.rnd.double() * 0.35;
            self.toy_side = (self.rnd.double() - 0.5) * 0.36;
        }
        let t = (now - self.hit_at) / TRIP;
        if (0.0..1.0).contains(&t) {
            let out = (PI * t).sin();
            self.move_toy(HOME + 0.32 * out, self.toy_side * out, if dog { 0.42 * (2.0 * PI * t).sin().abs() * (1.0 - 0.45 * t) } else { 0.0 });
        } else if now >= 0.6 {
            self.move_toy(HOME, 0.0, 0.0);
        }
        self.pose.crouch = hump(now, self.next_bat - 0.42, self.next_bat + 0.06, 0.14) * 0.8;
        self.pose.wiggle = (now * 2.0 * PI * 4.2).sin();
    }

    /// Thỏ gặm cà rốt từng miếng cho tới hết, rồi nhảy mừng.
    fn step_carrot(&mut self) {
        const BITES: f64 = 6.0;
        const FROM: f64 = 0.95;
        const EACH: f64 = 0.70;
        let now = self.play_t;
        let (t, done) = (now - FROM, FROM + BITES * EACH);
        self.move_toy(0.52, 0.0, 0.0);
        self.pose.toy_left = (1.0 - (t.max(0.0) / EACH + 0.25).floor() / BITES).clamp(0.0, 1.0);
        let bite = if t > 0.0 && now < done { 0.90 + 0.10 * (t / EACH * TAU).sin() * (now * 34.0).sin() } else { 1.0 };
        self.pose.eat = hump(now, 0.55, done + 0.1, 0.22) * bite;
        self.strolling = now > done + 0.35 && now < done + 1.05;
    }

    /// Khi chạy vòng quanh con trỏ, thân quay theo hướng đang đi.
    fn step_stroll(&mut self, dt: f64, walk: &mut f64, run: &mut f64) {
        if self.strolling {
            *walk = 0.9; // chạy quanh con trỏ hoặc nhảy mừng
            *run = 0.12;
        }
        let (dx, dy) = (self.center_x - self.last_x, self.center_y - self.last_y);
        self.last_x = self.center_x;
        self.last_y = self.center_y;
        let around = self.strolling && !self.with_toy;
        if around && dx * dx + dy * dy > 0.01 {
            let a = deep(dy.atan2(dx));
            self.stroll_yaw = if self.stroll_w <= 0.0 { a } else { self.stroll_yaw + wrap(a - self.stroll_yaw) * follow(dt, 0.05) };
        }
        self.stroll_w = toward(self.stroll_w, if around { 1.0 } else { 0.0 }, dt / 0.18);
    }

    fn step_morph(&mut self, dt: f64) {
        if self.morph < 0.0 {
            return;
        }
        self.morph += dt;
        let p = &mut self.pose;
        p.wipe = ease((self.morph - MORPH_START) / (MORPH_END - MORPH_START));
        p.spark = ((self.morph - SPARK_START) / (SPARK_END - SPARK_START)).clamp(0.0, 1.0);
        if p.wipe >= 1.0 {
            if let Some(next) = p.next.take() {
                p.skin = next;
            }
        }
        if self.morph >= SPARK_END {
            self.morph = -1.0;
            p.spark = 0.0;
        }
    }

    fn step_roll(&mut self, dt: f64, speed: f64) {
        if self.rolling && speed > FLEE_ROLL_SPEED && self.pose.next.is_none() {
            self.rolling = false;
        }
        let mut open = !self.rolling;
        if self.rolling {
            let w = TAU / ROLL_TURN * if self.morph >= 0.0 { MORPH_SPIN } else { 1.0 };
            let mut want = self.roll_dir * w;
            if self.now - self.last_wheel > ROLL_LINGER {
                // Lăn nốt vòng đang dở theo đúng chiều rồi mở người; không tích lũy vòng.
                let done = self.roll * self.roll_dir;
                let full = ((done / TAU - 0.08).ceil() * TAU).max(TAU);
                let left = full - done;
                want = self.roll_dir * (left / 0.07).clamp(0.8, w);
                if left < 0.40 {
                    open = true;
                }
                if left < 0.03 {
                    self.rolling = false;
                    self.roll = 0.0;
                    self.roll_vel = 0.0;
                }
            }
            self.roll_vel += (want - self.roll_vel) * follow(dt, 0.05);
            if self.rolling && self.curl > 0.25 {
                self.roll += self.roll_vel * dt;
            }
            if self.roll.abs() > TAU * 2.0 {
                self.roll -= self.roll.signum() * TAU; // nối pha liên tục
            }
        }
        self.curl = toward(self.curl, if open { 0.0 } else { 1.0 }, dt / CURL_TIME);
        if self.curl == 0.0 && !self.rolling {
            self.roll = 0.0;
        }
    }

    fn step_idle(&mut self) -> bool {
        // Lúc nghỉ nhịp khung hình thưa, nên bắt đầu tính từ khung đầu tiên nhìn thấy để không mất phần đầu động tác.
        if !self.blinking && self.now >= self.blink_at {
            self.blinking = true;
            self.blink_at = self.now;
        }
        if !self.flicking && self.now >= self.flick_at {
            self.flicking = true;
            self.flick_at = self.now;
        }
        let (b, f) = (self.now - self.blink_at, self.now - self.flick_at);
        self.pose.lid = lid(b);
        if b > 0.18 {
            self.blinking = false;
            self.blink_at = self.now + 2.2 + self.rnd.double() * 3.6;
        }
        self.pose.tail_flick = if f < 0.0 || self.sit < 1.0 { 0.0 } else { (f / 0.9 * TAU * if self.pose.skin.kind == Kind::Dog { 4.0 } else { 1.0 }).sin() * (f / 0.9 * PI).sin() };
        if f > 0.9 {
            self.flicking = false;
            self.flick_at = self.now + 4.0 + self.rnd.double() * 6.0;
        }
        (0.0..=0.18).contains(&b) || (self.sit == 1.0 && (0.0..=0.9).contains(&f))
    }
}

/// Mí mắt ở thời điểm b của một cái chớp: 1 mở, 0 nhắm.
pub fn lid(b: f64) -> f64 {
    if b < 0.0 { 1.0 } else if b < 0.06 { 1.0 - b / 0.06 } else if b < 0.10 { 0.0 } else if b < 0.18 { (b - 0.10) / 0.08 } else { 1.0 }
}

#[cfg(test)]
#[path = "kiem_tra.rs"]
mod kiem_tra; // nằm trong brain để xem được trạng thái bên trong
