//! Khung vẽ trong bộ nhớ cho các cửa sổ: hình bo góc, chữ Be Vietnam Pro và ảnh bằng GDI+. Tọa độ vào là DIP (96 điểm mỗi inch).
//! GDI+ chỉ được nạp khi có cửa sổ mở lần đầu; phông chữ và ảnh được trả lại bộ nhớ khi đóng.

use super::cursors::bitmap_info;
use super::wide;
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::UI::Shell::SHCreateMemStream;

pub const INK: u32 = 0x16322E;
pub const INK_SOFT: u32 = 0x4A635E;
pub const AMBER: u32 = 0xBF720C;
pub const OFF: u32 = 0x84988F;
pub const WHITE: u32 = 0xFFFFFF;
pub const PAPER: u32 = 0xF7F9F5;

const LINE: f64 = 1.265; // chiều cao một dòng so với cỡ chữ, như WPF

static REGULAR: &[u8] = include_bytes!("../../fonts/BeVietnamPro-Regular.ttf");
static BOLD: &[u8] = include_bytes!("../../fonts/BeVietnamPro-SemiBold.ttf");
static HOUSE: &[u8] = include_bytes!("../../nen-nha.png"); // tường và gạch bông, 844 x 292 DIP ở cỡ gấp đôi

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Middle,
    Right,
}

/// Kiểu chữ.
#[derive(Clone, Copy)]
pub struct Look {
    pub size: f64,
    pub bold: bool,
    pub rgb: u32,
    pub align: Align,
    pub underline: bool,
}

pub const fn look(size: f64, bold: bool, rgb: u32, align: Align) -> Look {
    Look { size, bold, rgb, align, underline: false }
}

/// GDI+ đang mở, cùng phông chữ và ảnh nền.
pub struct Gdi {
    fonts: *mut GpFontCollection,
    families: [*mut GpFontFamily; 2],
    lift: f64, // phần GDI+ chừa thêm trên đầu chữ so với WPF, theo cỡ chữ
    format: *mut GpStringFormat,
    house: *mut GpBitmap,
    stream: Option<super::Com>, // GDI+ còn đọc dần ảnh nền từ đây cho tới khi bỏ ảnh
}

impl Gdi {
    pub fn open() -> Gdi {
        let mut g = Gdi { fonts: null_mut(), families: [null_mut(); 2], lift: 0.0, format: null_mut(), house: null_mut(), stream: None };
        unsafe {
            static ONCE: std::sync::Once = std::sync::Once::new(); // mở rồi đóng GDI+ nhiều lần thì nó giữ lại bộ nhớ mỗi lần một ít
            ONCE.call_once(|| {
                GdiplusStartup(&mut 0, &GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() }, null_mut());
            });
            GdipNewPrivateFontCollection(&mut g.fonts);
            for (data, name, family) in [(REGULAR, "Be Vietnam Pro", 0), (BOLD, "Be Vietnam Pro SemiBold", 1)] {
                GdipPrivateAddMemoryFont(g.fonts, data.as_ptr() as *const _, data.len() as i32);
                if GdipCreateFontFamilyFromName(wide(name).as_ptr(), g.fonts, &mut g.families[family]) != 0 {
                    GdipGetGenericFontFamilySansSerif(&mut g.families[family]);
                }
            }
            let (mut ascent, mut em) = (0, 1);
            GdipGetCellAscent(g.families[0], 0, &mut ascent);
            GdipGetEmHeight(g.families[0], 0, &mut em);
            g.lift = ascent as f64 / em.max(1) as f64 - 1.0;
            let mut shared = null_mut();
            GdipStringFormatGetGenericTypographic(&mut shared);
            GdipCloneStringFormat(shared, &mut g.format);
            const NO_WRAP_NO_CLIP: i32 = 0x1000 | 0x4000;
            GdipSetStringFormatFlags(g.format, NO_WRAP_NO_CLIP);
            let stream = SHCreateMemStream(HOUSE.as_ptr(), HOUSE.len() as u32);
            if !stream.is_null() {
                GdipCreateBitmapFromStream(stream, &mut g.house);
                g.stream = Some(super::Com(stream));
            }
        }
        g
    }
}

impl Drop for Gdi {
    fn drop(&mut self) {
        unsafe {
            GdipDisposeImage(self.house as *mut GpImage);
            self.stream = None;
            GdipDeleteStringFormat(self.format);
            self.families.iter().for_each(|&f| {
                GdipDeleteFontFamily(f);
            });
            GdipDeletePrivateFontCollection(&mut self.fonts);
        }
    }
}

/// Ảnh 32 bit trong bộ nhớ, vừa vẽ bằng GDI+ vừa sửa từng điểm được, rồi chép thẳng ra cửa sổ.
pub struct Canvas {
    pub dc: HDC,
    dib: HBITMAP,
    bits: *mut u32,
    pub w: i32,
    pub h: i32,
    scale: f64,
    image: *mut GpBitmap,
    g: *mut GpGraphics,
}

impl Canvas {
    pub fn new(w: f64, h: f64, scale: f64) -> Canvas {
        let (w, h) = ((w * scale).round() as i32, (h * scale).round() as i32);
        let (mut bits, mut image, mut g) = (null_mut(), null_mut(), null_mut());
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let dib = CreateDIBSection(dc, &bitmap_info(w, h), DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            assert!(!dib.is_null(), "không đủ bộ nhớ vẽ cửa sổ");
            SelectObject(dc, dib);
            const RGB32: i32 = 0x22009; // PixelFormat32bppRGB
            GdipCreateBitmapFromScan0(w, h, w * 4, RGB32, bits as *const u8, &mut image);
            GdipGetImageGraphicsContext(image as *mut GpImage, &mut g);
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
            GdipSetTextRenderingHint(g, TextRenderingHintAntiAlias);
            Canvas { dc, dib, bits: bits as *mut u32, w, h, scale, image, g }
        }
    }

    fn px(&self, v: f64) -> f32 {
        (v * self.scale).round() as f32
    }

    fn pixels(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize) }
    }

    fn rounded(&self, r: [f64; 4], round: f64, each: impl FnOnce(*mut GpPath)) {
        let (x0, y0, x1, y1) = (self.px(r[0]), self.px(r[1]), self.px(r[0] + r[2]), self.px(r[1] + r[3]));
        let d = (2.0 * round * self.scale).min((x1 - x0) as f64).min((y1 - y0) as f64).max(0.01) as f32;
        unsafe {
            let mut path = null_mut();
            GdipCreatePath(FillModeAlternate, &mut path);
            for (x, y, from) in [(x0, y0, 180.0), (x1 - d, y0, 270.0), (x1 - d, y1 - d, 0.0), (x0, y1 - d, 90.0)] {
                GdipAddPathArc(path, x, y, d, d, from, 90.0);
            }
            GdipClosePathFigure(path);
            each(path);
            GdipDeletePath(path);
        }
    }

    fn brush(rgb: u32) -> *mut GpBrush {
        let mut b = null_mut();
        unsafe { GdipCreateSolidFill(0xFF000000 | rgb, &mut b) };
        b as *mut GpBrush
    }

    /// r: trái, trên, rộng, cao.
    pub fn fill(&self, rgb: u32, r: [f64; 4], round: f64) {
        self.rounded(r, round, |path| unsafe {
            let b = Canvas::brush(rgb);
            GdipFillPath(self.g, b, path);
            GdipDeleteBrush(b);
        });
    }

    /// Viền bo góc dày 2, nằm gọn trong r.
    pub fn ring(&self, rgb: u32, r: [f64; 4], round: f64) {
        self.rounded([r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, r[3] - 2.0], round - 1.0, |path| unsafe {
            let mut pen = null_mut();
            GdipCreatePen1(0xFF000000 | rgb, (2.0 * self.scale) as f32, UnitPixel, &mut pen);
            GdipDrawPath(self.g, pen, path);
            GdipDeletePen(pen);
        });
    }

    fn with_font<T>(&self, gdi: &Gdi, look: &Look, f: impl FnOnce(*mut GpFont) -> T) -> T {
        unsafe {
            const UNDERLINE: i32 = 4;
            let mut font = null_mut();
            GdipCreateFont(gdi.families[look.bold as usize], (look.size * self.scale) as f32, if look.underline { UNDERLINE } else { 0 }, UnitPixel, &mut font);
            let out = f(font);
            GdipDeleteFont(font);
            out
        }
    }

    /// Viết một dòng trong khoảng ngang [x, x + w]; y là mép trên của dòng như trong WPF.
    pub fn line(&self, gdi: &Gdi, s: &str, look: &Look, x: f64, y: f64, w: f64) {
        let text = wide(s);
        let at = RectF { X: self.px(x), Y: ((y - gdi.lift * look.size) * self.scale).round() as f32, Width: self.px(w), Height: 0.0 };
        self.with_font(gdi, look, |font| unsafe {
            GdipSetStringFormatAlign(gdi.format, match look.align {
                Align::Left => StringAlignmentNear,
                Align::Middle => StringAlignmentCenter,
                Align::Right => StringAlignmentFar,
            });
            let b = Canvas::brush(look.rgb);
            GdipDrawString(self.g, text.as_ptr(), -1, font, &at, gdi.format, b);
            GdipDeleteBrush(b);
        });
    }

    fn measure(&self, gdi: &Gdi, s: &str, look: &Look) -> f64 {
        let (text, mut out) = (wide(s), RectF::default());
        self.with_font(gdi, look, |font| unsafe {
            GdipMeasureString(self.g, text.as_ptr(), -1, font, &RectF { X: 0.0, Y: 0.0, Width: 1e6, Height: 1e6 }, gdi.format, &mut out, null_mut(), null_mut());
        });
        out.Width as f64 / self.scale
    }

    /// Viết cả đoạn, tự xuống dòng khi quá rộng.
    pub fn paragraph(&self, gdi: &Gdi, s: &str, look: &Look, x: f64, mut y: f64, w: f64) {
        let mut line = String::new();
        for word in s.split_inclusive(' ') {
            let longer = format!("{line}{word}");
            if !line.is_empty() && self.measure(gdi, longer.trim_end(), look) > w {
                self.line(gdi, line.trim_end(), look, x, y, w);
                y += LINE * look.size;
                line = word.into();
            } else {
                line = longer;
            }
        }
        self.line(gdi, line.trim_end(), look, x, y, w);
    }

    /// Căn nhà: ảnh nền dịch lên trên rise, cắt ở chiều cao h.
    pub fn house(&self, gdi: &Gdi, rise: f64, h: f64) {
        let (w, full) = (self.px(844.0) as i32, self.px(292.0) as i32);
        unsafe {
            GdipSetClipRectI(self.g, 0, 0, self.w, self.px(h) as i32, CombineModeReplace);
            GdipDrawImageRectI(self.g, gdi.house as *mut GpImage, 0, -self.px(rise) as i32, w, full);
            GdipResetClip(self.g);
        }
    }

    /// Chép nguyên các hàng [y0, y1) từ khung khác cùng cỡ.
    pub fn copy_rows(&mut self, from: &Canvas, y0: i32, y1: i32) {
        let (a, b) = ((y0.max(0) * self.w) as usize, (y1.min(self.h) * self.w) as usize);
        unsafe { std::ptr::copy_nonoverlapping(from.bits.add(a), self.bits.add(a), b - a) };
    }

    /// Chồng hình vuông alpha nhân sẵn lên, tâm (x, y) DIP, không vượt quá đáy DIP.
    pub fn blend(&mut self, pixels: &[u32], side: usize, x: f64, y: f64, opacity: f64, bottom: f64) {
        let corner = |v: f64| (v * self.scale - side as f64 / 2.0).round() as i32;
        let (left, top, w, h, k) = (corner(x), corner(y), self.w, (bottom * self.scale).round() as i32, (opacity * 256.0) as u32);
        let out = self.pixels();
        for (row, y) in pixels.chunks_exact(side).zip(top..h) {
            if y < 0 {
                continue;
            }
            for (&p, x) in row.iter().zip(left..w) {
                if p >> 24 == 0 || x < 0 {
                    continue;
                }
                let o = &mut out[(y * w + x) as usize];
                let keep = 255 - (p >> 24) * k / 256;
                let mix = |shift: u32| ((p >> shift & 255) * k / 256 + (*o >> shift & 255) * keep / 255).min(255) << shift;
                *o = mix(16) | mix(8) | mix(0);
            }
        }
    }

    /// Chép phần bắt đầu từ (x, y) pixel ra cửa sổ, lấp kín w x h.
    pub fn show(&self, to: HDC, w: i32, h: i32, x: i32, y: i32) {
        unsafe { BitBlt(to, 0, 0, w, h, self.dc, x, y, SRCCOPY) };
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            GdipDeleteGraphics(self.g);
            GdipDisposeImage(self.image as *mut GpImage);
            DeleteDC(self.dc);
            DeleteObject(self.dib);
        }
    }
}
