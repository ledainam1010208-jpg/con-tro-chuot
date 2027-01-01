//! Nhận ra động tác vuốt dọc bằng đúng hai ngón. Không đụng tới Windows nên kiểm tra được bằng dữ liệu ghi sẵn.

#[derive(Clone, Copy, Default)]
pub struct Finger {
    pub id: u32,
    pub x: f64,
    pub y: f64,
}

// Theo chiều cao touchpad: vượt START mới coi là vuốt, sau đó mỗi TICK là một nấc
const START: f64 = 0.020;
const TICK: f64 = 0.012;

#[derive(Default)]
pub struct TwoFingers {
    a: Finger,
    b: Finger,
    tracking: bool,
    engaged: bool,
    sideways: bool,
}

/// Quãng mà cả hai ngón cùng đi; ngược chiều thì không tính, để chụm hoặc xòe không bị nhầm là cuộn.
fn together(u: f64, v: f64) -> f64 {
    if u * v <= 0.0 { 0.0 } else { u.signum() * u.abs().min(v.abs()) }
}

impl TwoFingers {
    /// Hướng ngón tay đi trong khung này: -1 lên, +1 xuống, 0 nếu chưa đủ một nấc hoặc không phải vuốt dọc.
    pub fn frame(&mut self, down: &[Finger], height: f64) -> i32 {
        let &[mut p, mut q] = down else {
            self.tracking = false;
            return 0;
        };
        if p.id == self.b.id && q.id == self.a.id {
            std::mem::swap(&mut p, &mut q);
        }
        if !self.tracking || p.id != self.a.id || q.id != self.b.id {
            *self = TwoFingers { a: p, b: q, tracking: true, engaged: false, sideways: false };
            return 0;
        }
        let (dx, dy) = (together(p.x - self.a.x, q.x - self.b.x), together(p.y - self.a.y, q.y - self.b.y));
        if !self.engaged && !self.sideways && dx.abs() >= START * height && dx.abs() > dy.abs() {
            self.sideways = true;
        }
        if self.sideways || dy.abs() < if self.engaged { TICK } else { START } * height {
            return 0;
        }
        self.engaged = true;
        self.a = p;
        self.b = q;
        dy.signum() as i32
    }
}
