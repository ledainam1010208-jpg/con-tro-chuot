//! Năm con vật và khẩu súng: dáng (Kind) và bộ lông. Màu được tính trên bề mặt 3D nên vằn và mảng xoay theo thân. Màu là 0xRRGGBB.

use crate::math::{v3, V3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Cat,
    Dog,
    Rabbit,
    Gun,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Body,
    Head,
    Ear,
    FrontL,
    FrontR,
    HindL,
    HindR,
    Tail,
    Nose,
    Spark,
    Toy,
    Gun,
}

pub struct Skin {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    /// Mèo đen trong video: lông bóng nhẹ, viền sáng. Các con khác: lông màu, viền sẫm để nổi trên nền trắng.
    pub black: bool,
    pub ring: u32,
    pub iris: u32,
    pub pupil: u32,
    pub glint: u32,
    pub ring_at: f64,
    pub iris_at: f64,
    pub glint_size: f64,
    /// Tiếng kêu: tệp WAV trong thư mục tieng.
    pub wav: &'static [u8],
}

pub type Who = &'static Skin;

impl PartialEq for Skin {
    fn eq(&self, other: &Skin) -> bool {
        self.id == other.id
    }
}

pub static ALL: [Skin; 6] = [
    Skin { id: "den", name: "Mèo đen", kind: Kind::Cat, black: true, ring: 0xD09E54, iris: 0x5C300E, pupil: 0x0A0605, glint: 0xFAE2BE, ring_at: 0.70, iris_at: 0.50, glint_size: 0.032, wav: include_bytes!("../tieng/den.wav") },
    Skin { id: "cam", name: "Mèo cam", kind: Kind::Cat, black: false, ring: 0x3E2212, iris: 0x96BA4A, pupil: 0x0A0806, glint: 0xFAFAFA, ring_at: 0.84, iris_at: 0.52, glint_size: 0.032, wav: include_bytes!("../tieng/cam.wav") },
    Skin { id: "tam-the", name: "Mèo tam thể", kind: Kind::Cat, black: false, ring: 0x30221C, iris: 0xE2B03E, pupil: 0x0A0806, glint: 0xFAFAFA, ring_at: 0.84, iris_at: 0.52, glint_size: 0.032, wav: include_bytes!("../tieng/tam-the.wav") },
    Skin { id: "cho", name: "Chó", kind: Kind::Dog, black: false, ring: 0x301A0E, iris: 0x462614, pupil: 0x100A08, glint: 0xFAFAFA, ring_at: 0.80, iris_at: 0.52, glint_size: 0.075, wav: include_bytes!("../tieng/cho.wav") },
    Skin { id: "tho", name: "Thỏ", kind: Kind::Rabbit, black: false, ring: 0x3C2226, iris: 0x5C2C34, pupil: 0x180C10, glint: 0xFAFAFA, ring_at: 0.84, iris_at: 0.52, glint_size: 0.075, wav: include_bytes!("../tieng/tho.wav") },
    Skin { id: "sung", name: "Khẩu súng", kind: Kind::Gun, black: false, ring: 0, iris: 0, pupil: 0, glint: 0, ring_at: 0.0, iris_at: 0.0, glint_size: 0.0, wav: include_bytes!("../tieng/sung.wav") },
];

pub fn find(id: &str) -> Option<Who> {
    ALL.iter().find(|s| s.id == id)
}

const ORANGE: u32 = 0xEE9440;
const RUST: u32 = 0xC8661F;
const CREAM: u32 = 0xFCE4BE;
const WHITE: u32 = 0xF8F4EC;
const COAL: u32 = 0x2E2A2C;
const PINK: u32 = 0xF0A8A0;
const CARAMEL: u32 = 0xD29A58;
const COCOA: u32 = 0x7E4C2A;
const MILK: u32 = 0xFBEBD2;

/// Điểm p có nằm trong elip tâm c, bán kính r không.
fn within(p: V3, c: V3, r: V3) -> bool {
    let (x, y, z) = ((p.x - c.x) / r.x, (p.y - c.y) / r.y, (p.z - c.z) / r.z);
    x * x + y * y + z * z < 1.0
}

impl Skin {
    /// Dòng đầu của bảng điều khiển.
    pub fn headline(&self) -> String {
        format!("{} đang {} theo con trỏ của bạn", self.name, if self.kind == Kind::Gun { "ngắm" } else { "chạy" })
    }

    /// Màu cuộn len của từng con mèo.
    pub fn yarn_color(&self) -> u32 {
        if self.black { 0xDE4650 } else if self.id == "cam" { 0x4A8AD8 } else { 0xE56C9E }
    }

    /// Màu dấu chân; mèo tam thể để lại dấu hai màu.
    pub fn print_color(&self, foot: usize) -> u32 {
        match self.kind {
            _ if self.black => 0x4C4A56,
            Kind::Dog => COCOA,
            Kind::Rabbit => 0xD98C9A,
            Kind::Gun => 0, // lỗ đạn có màu riêng
            Kind::Cat => if self.id == "cam" || foot % 3 == 0 { RUST } else { 0x4A4446 },
        }
    }

    /// Màu lông tại một điểm. Đầu và tai: tọa độ quanh tâm đầu; phần còn lại: quanh giữa thân, x dọc sống lưng.
    /// nx là thành phần pháp tuyến hướng ra trước, u là vị trí 0..1 dọc theo chân, tai hoặc đuôi.
    pub fn paint(&self, part: Part, u: f64, x: f64, y: f64, z: f64, nx: f64) -> u32 {
        if self.kind == Kind::Gun {
            return 0x8E97A6; // con vật đang biến thành súng: lông quét thành màu thép
        }
        let ay = y.abs();
        if part == Part::Nose {
            return if self.kind == Kind::Dog { 0x221A1A } else { 0xE58A8A };
        }
        let paw = matches!(part, Part::FrontL | Part::FrontR | Part::HindL | Part::HindR);
        let bib = z < -0.085 || x - 0.9 * z > 0.18; // bụng và yếm trước ngực
        let (ear, head, tail) = (part == Part::Ear, part == Part::Head, part == Part::Tail);

        if self.kind == Kind::Rabbit {
            return if ear && nx > 0.45 && u > 0.12 && u < 0.93 { 0xF4B8B8 } else { WHITE };
        }
        if self.kind == Kind::Dog {
            if ear {
                return COCOA;
            }
            let pale = if head { x > 0.155 || z < -0.075 || (ay < 0.030 && x > 0.0 && z > 0.0) } else if paw { u > 0.70 } else if tail { u > 0.72 } else { bib };
            return if pale { MILK } else { CARAMEL };
        }

        let p = v3(x, y, z);
        let inner = ear && nx > 0.55 && u > 0.10 && u < 0.82;
        let muzzle = head && (within(p, v3(0.17, 0.0, -0.090), v3(0.11, 0.105, 0.070)) || (z < -0.125 && x > 0.0));
        if inner {
            return PINK;
        }
        if self.id == "cam" {
            if ear {
                return ORANGE;
            }
            if muzzle {
                return CREAM;
            }
            let pick = |stripe: bool| if stripe { RUST } else { ORANGE };
            if head {
                return pick((z > 0.070 && (ay < 0.013 || (ay - 0.052).abs() < 0.013)) || (ay > 0.145 && x < 0.12 && ((z + 0.005).abs() < 0.012 || (z + 0.055).abs() < 0.012)));
            }
            if paw {
                return if u > 0.80 { CREAM } else { pick((u - 0.50).abs() < 0.06 || (u - 0.25).abs() < 0.05) };
            }
            if tail {
                return pick(u > 0.90 || (u * 34.0).sin() > 0.35);
            }
            if bib {
                return CREAM;
            }
            return pick(z > -0.055 && (x * 58.0 + ay * 4.0).sin() > 0.42 + (0.06 - z).max(0.0) * 5.0);
        }

        // Tam thể: nền trắng, mảng đen và cam không đối xứng
        if ear {
            return if y > 0.0 { COAL } else { ORANGE };
        }
        if muzzle {
            return WHITE;
        }
        if head {
            return if within(p, v3(0.02, 0.165, 0.085), v3(0.24, 0.135, 0.150)) { COAL }
                else if within(p, v3(-0.03, -0.150, 0.110), v3(0.20, 0.125, 0.150)) || within(p, v3(-0.20, 0.02, 0.02), v3(0.10, 0.12, 0.12)) { ORANGE }
                else { WHITE };
        }
        match part {
            Part::Tail => return if u < 0.22 { ORANGE } else if u < 0.62 { COAL } else if u < 0.78 { ORANGE } else { COAL },
            Part::HindR => return if u < 0.55 { ORANGE } else { WHITE },
            Part::HindL => return if u < 0.40 { COAL } else { WHITE },
            Part::FrontL => return if u > 0.28 && u < 0.62 { ORANGE } else { WHITE },
            Part::FrontR => return WHITE,
            _ => {}
        }
        let round = 0.15 / (y * y + z * z).sqrt().max(0.05); // mảng bám theo da, thân phồng khi cuộn vẫn còn mảng
        let p = v3(x, y * round, z * round);
        if within(p, v3(-0.20, 0.12, 0.05), v3(0.15, 0.14, 0.14)) || within(p, v3(0.13, -0.11, 0.10), v3(0.11, 0.11, 0.12)) { COAL }
        else if within(p, v3(-0.20, -0.12, 0.05), v3(0.16, 0.14, 0.13)) || within(p, v3(0.03, 0.10, 0.11), v3(0.10, 0.14, 0.10)) { ORANGE }
        else { WHITE }
    }
}
