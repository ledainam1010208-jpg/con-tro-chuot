//! Đọc touchpad qua Raw Input. Cần thiết vì khi vuốt hai ngón trên precision touchpad, Windows không phát sự kiện bánh xe
//! cho ứng dụng nền: đo trên máy thật, hàng nghìn gói hai ngón mà không có sự kiện cuộn nào. Chỉ đọc, không chặn.

use super::reg;
use crate::two_fingers::{Finger, TwoFingers};
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr::null_mut;
use windows_sys::Win32::UI::Input::{GetRawInputDeviceInfoW, RIDI_PREPARSEDDATA};

// Khai riêng thay vì dùng windows-sys: ở đây chỉ cần đọc vài ô trong các bảng của HID theo đúng vị trí đã kiểm chứng với touchpad thật.
#[link(name = "hid")]
extern "system" {
    fn HidP_GetCaps(preparsed: *const c_void, caps: *mut u16) -> i32;
    fn HidP_GetValueCaps(kind: i32, caps: *mut u64, count: *mut u16, preparsed: *const c_void) -> i32;
    fn HidP_GetUsageValue(kind: i32, page: u16, group: u16, usage: u16, value: *mut u32, preparsed: *const c_void, report: *const u8, length: u32) -> i32;
    fn HidP_GetUsages(kind: i32, page: u16, group: u16, usages: *mut u16, count: *mut u32, preparsed: *const c_void, report: *const u8, length: u32) -> i32;
}

const INPUT: i32 = 0;
const DIGITIZER: u16 = 0x0D;
const DESKTOP: u16 = 0x01;
const TIP_SWITCH: u16 = 0x42;
const CONTACT_ID: u16 = 0x51;
const CONTACT_COUNT: u16 = 0x54;
const X: u16 = 0x30;
const Y: u16 = 0x31;

struct Device {
    preparsed: Vec<u64>,
    fingers: Vec<u16>,
    height: f64,
    down: Vec<Finger>,
    seen: usize,
    expected: usize,
    gesture: TwoFingers,
}

#[derive(Default)]
pub struct Touchpad {
    devices: HashMap<usize, Option<Device>>,
}

fn int(b: &[u8], at: usize) -> i32 {
    i32::from_le_bytes(b[at..at + 4].try_into().unwrap_or_default())
}
fn short(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

impl Touchpad {
    /// raw: nguyên khối RAWINPUT kiểu HID. Trả về số nấc cuộn, âm là cuộn xuống, giống bánh xe chuột.
    pub fn read(&mut self, raw: &[u8]) -> i32 {
        if raw.len() < 32 {
            return 0;
        }
        let handle = usize::from_le_bytes(raw[8..16].try_into().unwrap_or_default());
        let Some(d) = self.devices.entry(handle).or_insert_with(|| Device::open(handle)) else { return 0 };
        let size = int(raw, 24).max(1) as usize;
        let ticks: i32 = raw[32..].chunks_exact(size).take(int(raw, 28).max(0) as usize).map(|r| d.report(r)).sum();
        if ticks == 0 { 0 } else { ticks * direction() }
    }
}

impl Device {
    /// Tìm các nhóm ngón tay trong mô tả của thiết bị; None nếu không phải touchpad hiểu được.
    fn open(handle: usize) -> Option<Device> {
        let handle = handle as *mut c_void;
        let mut size = 0u32;
        unsafe { GetRawInputDeviceInfoW(handle, RIDI_PREPARSEDDATA, null_mut(), &mut size) };
        let mut preparsed = vec![0u64; (size as usize).div_ceil(8)];
        if size == 0 || unsafe { GetRawInputDeviceInfoW(handle, RIDI_PREPARSEDDATA, preparsed.as_mut_ptr() as *mut c_void, &mut size) } as i32 <= 0 {
            return None;
        }
        let mut caps = [0u16; 32];
        if unsafe { HidP_GetCaps(preparsed.as_ptr() as *const c_void, caps.as_mut_ptr()) } < 0 {
            return None;
        }
        const CAP: usize = 72; // độ dài HIDP_VALUE_CAPS
        let mut n = caps[24];
        let mut values = vec![0u64; CAP / 8 * n as usize];
        if n == 0 || unsafe { HidP_GetValueCaps(INPUT, values.as_mut_ptr(), &mut n, preparsed.as_ptr() as *const c_void) } < 0 {
            return None;
        }
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let tall: Vec<&[u8]> = bytes.as_chunks::<CAP>().0.iter().map(|c| &c[..]).take(n as usize).filter(|c| short(c, 0) == DESKTOP && short(c, 56) == Y).collect();
        let height = tall.last().map_or(0.0, |c| (int(c, 44) - int(c, 40)) as f64);
        let fingers = tall.iter().map(|c| short(c, 6)).collect();
        (height > 0.0).then(|| Device { preparsed, fingers, height, down: Vec::new(), seen: 0, expected: 0, gesture: TwoFingers::default() })
    }

    fn value(&self, r: &[u8], page: u16, group: u16, usage: u16) -> Option<u32> {
        let mut v = 0;
        let ok = unsafe { HidP_GetUsageValue(INPUT, page, group, usage, &mut v, self.preparsed.as_ptr() as *const c_void, r.as_ptr(), r.len() as u32) } >= 0;
        ok.then_some(v)
    }

    fn touching(&self, r: &[u8], group: u16) -> bool {
        let (mut usages, mut n) = ([0u16; 16], 16u32);
        let ok = unsafe { HidP_GetUsages(INPUT, DIGITIZER, group, usages.as_mut_ptr(), &mut n, self.preparsed.as_ptr() as *const c_void, r.as_ptr(), r.len() as u32) } >= 0;
        ok && usages[..(n as usize).min(16)].contains(&TIP_SWITCH)
    }

    fn report(&mut self, r: &[u8]) -> i32 {
        let Some(contacts) = self.value(r, DIGITIZER, 0, CONTACT_COUNT) else { return 0 };
        // Có máy chia một khung thành nhiều gói: gói đầu ghi tổng số ngón, các gói sau ghi 0.
        if contacts > 0 {
            self.expected = contacts as usize;
            self.seen = 0;
            self.down.clear();
        }
        for i in 0..self.fingers.len() {
            if self.seen >= self.expected {
                break;
            }
            self.seen += 1;
            let group = self.fingers[i];
            if !self.touching(r, group) {
                continue;
            }
            if let (Some(id), Some(x), Some(y)) = (self.value(r, DIGITIZER, group, CONTACT_ID), self.value(r, DESKTOP, group, X), self.value(r, DESKTOP, group, Y)) {
                self.down.push(Finger { id, x: x as f64, y: y as f64 });
            }
        }
        if self.seen < self.expected { 0 } else { self.gesture.frame(&self.down, self.height) }
    }
}

/// Theo đúng cài đặt touchpad của người dùng: mặc định vuốt lên là cuộn xuống; 0 nếu họ đã tắt cuộn hai ngón.
fn direction() -> i32 {
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad";
    if reg::dword(KEY, "PanEnabled") == Some(0) {
        0
    } else if reg::dword(KEY, "ScrollDirection").unwrap_or(0) == 0 {
        1
    } else {
        -1
    }
}

/// Dựng gói tin theo đúng mô tả của touchpad trên máy này rồi đọc lại. Máy không có precision touchpad thì bỏ qua.
#[cfg(test)]
mod thu_tren_may_nay {
    use super::*;
    use windows_sys::Win32::UI::Input::{GetRawInputDeviceList, RAWINPUTDEVICELIST};

    extern "system" {
        fn HidP_SetUsageValue(kind: i32, page: u16, group: u16, usage: u16, value: u32, preparsed: *const c_void, report: *mut u8, length: u32) -> i32;
        fn HidP_SetUsages(kind: i32, page: u16, group: u16, usages: *const u16, count: *mut u32, preparsed: *const c_void, report: *mut u8, length: u32) -> i32;
        fn HidP_InitializeReportForID(kind: i32, id: u8, preparsed: *const c_void, report: *mut u8, length: u32) -> i32;
    }

    #[test]
    fn doc_dung_goi_tin() {
        let (mut list, mut n) = (vec![RAWINPUTDEVICELIST::default(); 64], 64u32);
        let found = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &mut n, size_of::<RAWINPUTDEVICELIST>() as u32) } as usize;
        for handle in list.iter().take(found).map(|d| d.hDevice as usize) {
            let Some(mut d) = Device::open(handle) else { continue };
            let data = d.preparsed.clone();
            let device = data.as_ptr() as *const c_void;
            let (mut caps, mut one) = ([0u16; 32], [0u8; 1]);
            unsafe { HidP_GetCaps(device, caps.as_mut_ptr()) };
            let length = caps[2] as u32;
            if unsafe { HidP_GetUsageValue(INPUT, DIGITIZER, 0, CONTACT_COUNT, &mut 0, device, one.as_mut_ptr(), 0) } == 0xC011_0004u32 as i32 {
                continue; // HIDP_STATUS_USAGE_NOT_FOUND: không đếm ngón tay, không phải touchpad
            }
            println!("touchpad cao {}, nhóm ngón {:?}, gói {length} byte", d.height, d.fingers);
            // Mã gói tin nào nhận được số ngón tay thì đó là gói của touchpad
            let blank = (0..=255u8).find_map(|id| {
                let mut r = vec![0u8; length as usize];
                (unsafe { HidP_InitializeReportForID(INPUT, id, device, r.as_mut_ptr(), length) >= 0 && HidP_SetUsageValue(INPUT, DIGITIZER, 0, CONTACT_COUNT, 2, device, r.as_mut_ptr(), length) >= 0 }).then_some(r)
            });
            let Some(blank) = blank else { continue };
            let mut swipe = |from: f64, to: f64| -> i32 {
                let groups = d.fingers.clone();
                (0..=60).map(|k| {
                    let y = (d.height * (from + (to - from) * k as f64 / 60.0)) as u32;
                    // Máy chia khung thành nhiều gói thì mỗi gói chở số ngón bằng số nhóm
                    (0..2).step_by(groups.len().max(1)).map(|first| {
                        let mut r = blank.clone();
                        for (i, &g) in groups.iter().take(2 - first).enumerate() {
                            let finger = (first + i) as u32;
                            for (page, usage, v) in [(DIGITIZER, CONTACT_ID, finger), (DESKTOP, X, 500 + 400 * finger), (DESKTOP, Y, y)] {
                                assert!(unsafe { HidP_SetUsageValue(INPUT, page, g, usage, v, device, r.as_mut_ptr(), length) } >= 0);
                            }
                            assert!(unsafe { HidP_SetUsages(INPUT, DIGITIZER, g, &TIP_SWITCH, &mut 1, device, r.as_mut_ptr(), length) } >= 0);
                        }
                        unsafe { HidP_SetUsageValue(INPUT, DIGITIZER, 0, CONTACT_COUNT, if first == 0 { 2 } else { 0 }, device, r.as_mut_ptr(), length) };
                        d.report(&r)
                    }).sum::<i32>()
                }).sum()
            };
            let (down, up) = (swipe(0.2, 0.6), swipe(0.6, 0.2));
            println!("vuốt xuống {down} nấc, vuốt lên {up} nấc");
            assert!(down >= 20 && up <= -20);
        }
    }
}
