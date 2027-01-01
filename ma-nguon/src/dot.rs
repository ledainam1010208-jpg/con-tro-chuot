//! Chấm đen viền sáng mảnh, thay cho con trỏ.

/// Hình vuông side điểm, chấm đường kính d nằm giữa, BGRA alpha nhân sẵn.
pub fn pixels(side: usize, d: f64) -> Vec<u32> {
    const S: usize = 8;
    const N: u32 = (S * S) as u32;
    let (r, mid) = (d / 2.0, side as f64 / 2.0);
    let rim = r + f64::max(0.8, d * 0.10);
    (0..side * side).map(|i| {
        let (mut ink, mut halo) = (0, 0);
        for k in 0..S * S {
            let x = (i % side) as f64 + ((k % S) as f64 + 0.5) / S as f64 - mid;
            let y = (i / side) as f64 + ((k / S) as f64 + 0.5) / S as f64 - mid;
            let q = x * x + y * y;
            if q < r * r { ink += 1 } else if q < rim * rim { halo += 1 }
        }
        let white = 150 * halo / N;
        (255 * ink / N + white).min(255) << 24 | white << 16 | white << 8 | white
    }).collect()
}
