//! Vectơ, vài hàm số dùng chung, và bộ số ngẫu nhiên.

use std::ops::{Add, Mul, Sub};

pub const TAU: f64 = std::f64::consts::PI * 2.0;
pub const PI: f64 = std::f64::consts::PI;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub const fn v3(x: f64, y: f64, z: f64) -> V3 {
    V3 { x, y, z }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, b: V3) -> V3 {
        v3(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, b: V3) -> V3 {
        v3(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, k: f64) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}

impl V3 {
    pub fn dot(self, b: V3) -> f64 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
    pub fn cross(self, b: V3) -> V3 {
        v3(self.y * b.z - self.z * b.y, self.z * b.x - self.x * b.z, self.x * b.y - self.y * b.x)
    }
    pub fn unit(self) -> V3 {
        let l = self.dot(self).sqrt();
        if l < 1e-9 { self } else { self * (1.0 / l) }
    }
    pub fn lerp(a: V3, b: V3, t: f64) -> V3 {
        a + (b - a) * t
    }
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn wrap(a: f64) -> f64 {
    let a = a % TAU;
    if a > PI { a - TAU } else if a < -PI { a + TAU } else { a }
}
/// Phần quãng đường đi được trong dt khi đuổi theo đích với hằng số thời gian tau.
pub fn follow(dt: f64, tau: f64) -> f64 {
    1.0 - (-dt / tau).exp()
}
pub fn toward(v: f64, target: f64, step: f64) -> f64 {
    if v < target { target.min(v + step) } else { target.max(v - step) }
}

/// Bộ số ngẫu nhiên của .NET (Knuth, trừ dần), để cùng một hạt giống thì hai bản cho ra cùng hành vi và so được từng khung hình.
pub struct Random {
    seed: [i32; 56],
    next: usize,
    nextp: usize,
}

impl Random {
    pub fn new(seed: i32) -> Random {
        let mut a = [0i32; 56];
        let mut mj = 161803398i32.wrapping_sub(if seed == i32::MIN { i32::MAX } else { seed.abs() });
        a[55] = mj;
        let (mut mk, mut ii) = (1i32, 0usize);
        for _ in 1..55 {
            ii += 21;
            if ii >= 55 {
                ii -= 55;
            }
            a[ii] = mk;
            mk = mj.wrapping_sub(mk);
            if mk < 0 {
                mk = mk.wrapping_add(i32::MAX);
            }
            mj = a[ii];
        }
        for _ in 1..5 {
            for i in 1..56 {
                let mut n = i + 30;
                if n >= 55 {
                    n -= 55;
                }
                a[i] = a[i].wrapping_sub(a[1 + n]);
                if a[i] < 0 {
                    a[i] = a[i].wrapping_add(i32::MAX);
                }
            }
        }
        Random { seed: a, next: 0, nextp: 21 }
    }

    /// Số thực trong [0, 1).
    pub fn double(&mut self) -> f64 {
        self.next = if self.next + 1 >= 56 { 1 } else { self.next + 1 };
        self.nextp = if self.nextp + 1 >= 56 { 1 } else { self.nextp + 1 };
        let mut r = self.seed[self.next].wrapping_sub(self.seed[self.nextp]);
        if r == i32::MAX {
            r -= 1;
        }
        if r < 0 {
            r = r.wrapping_add(i32::MAX);
        }
        self.seed[self.next] = r;
        r as f64 * (1.0 / i32::MAX as f64)
    }

    pub fn coin(&mut self) -> bool {
        (self.double() * 2.0) as i32 == 0
    }
}
