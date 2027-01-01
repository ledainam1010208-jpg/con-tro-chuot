//! Phát tiếng kêu ra loa bằng WASAPI. PlaySound trễ 0,1-0,3 giây và nuốt tiếng khi bấm nhanh, nên ở đây một luồng riêng
//! giữ đường ra loa mở trong lúc đang bấm và nghỉ hẳn sau vài giây yên. Tiếng mới cắt tiếng cũ: bấm nhanh thì con vật kêu dồn.

use super::{check, guid, Com};
use crate::math::Random;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::mpsc::{channel, Receiver, Sender};
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT_MULTITHREADED};
use windows_sys::Win32::System::Threading::{CreateEventW, GetCurrentThread, SetThreadPriority, WaitForSingleObject, THREAD_PRIORITY_ABOVE_NORMAL};

const ENUMERATOR: GUID = guid(0xBCDE0395, 0xE52F, 0x467C, [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E]);
const IENUMERATOR: GUID = guid(0xA95664D2, 0x9614, 0x4F35, [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6]);
const ICLIENT: GUID = guid(0x1CB9AD4C, 0xDBFA, 0x4C32, [0xB1, 0x78, 0xC2, 0xF5, 0x68, 0xA7, 0x03, 0xB2]);
const IRENDER: GUID = guid(0xF294ACFC, 0x3146, 0x4483, [0xA7, 0xBF, 0xAD, 0xDC, 0xA7, 0xC2, 0x60, 0xE2]);

const RATE: u32 = 44100;
const QUIET: usize = RATE as usize * 5; // nghỉ sau 5 giây
const FADE: u32 = 200; // tiếng cũ tắt dần trong 200 mẫu để không nổ lụp bụp

/// Một lần kêu: phần âm thanh sau đầu tệp WAV, và bước nhảy theo tần số.
#[derive(Clone, Copy)]
struct Call {
    wav: &'static [u8],
    at: f64,
    step: f64,
}

impl Call {
    /// Mẫu tiếp theo, nội suy giữa hai mẫu liền nhau; None khi hết tệp.
    fn next(&mut self) -> Option<f64> {
        let i = 2 * self.at as usize;
        let s = self.wav.get(i..i + 4)?;
        let f = self.at.fract();
        self.at += self.step;
        Some(i16::from_le_bytes([s[0], s[1]]) as f64 * (1.0 - f) + i16::from_le_bytes([s[2], s[3]]) as f64 * f)
    }
}

pub struct Speaker {
    calls: Sender<Call>,
    rnd: Random,
}

impl Speaker {
    pub fn new(seed: i32) -> Speaker {
        let (calls, queue) = channel();
        // Luồng không tạo được thì con vật chỉ im, không ảnh hưởng gì khác.
        let _ = std::thread::Builder::new().name("Tiếng kêu".into()).stack_size(256 * 1024).spawn(move || listen(queue));
        Speaker { calls, rnd: Random::new(seed) }
    }

    /// Mỗi lần cao thấp hơn kém tối đa 6% cho đỡ giống máy.
    pub fn cry(&mut self, wav: &'static [u8]) {
        let pitch = 0.94 + 0.12 * self.rnd.double();
        let _ = self.calls.send(Call { wav: &wav[44..], at: 0.0, step: 22050.0 * pitch / RATE as f64 });
    }
}

fn listen(queue: Receiver<Call>) {
    unsafe {
        CoInitializeEx(null(), COINIT_MULTITHREADED as u32);
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
    }
    let mut out: Option<Output> = None;
    while let Ok(first) = queue.recv() {
        // Không có loa, vừa rút tai nghe...: con vật im, lần bấm sau mở lại từ đầu.
        if play(&mut out, first, &queue).is_err() {
            out = None;
        }
    }
}

/// Đường ra loa đang mở.
struct Output {
    device: Vec<u16>,
    client: Com,
    render: Com,
    room: HANDLE,
    size: u32,
}

impl Drop for Output {
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.room) };
    }
}

impl Output {
    fn open(device: &Com, id: Vec<u16>) -> Result<Output, i32> {
        let mut o = null_mut();
        check(com!(device.0, 3, (*const GUID, u32, *const c_void, *mut *mut c_void), &ICLIENT, 23, null(), &mut o))?;
        let client = Com(o);
        // WAVEFORMATEX: PCM, một kênh, 16 bit
        let format: [u16; 9] = [1, 1, RATE as u16, (RATE >> 16) as u16, (RATE * 2) as u16, ((RATE * 2) >> 16) as u16, 2, 16, 0];
        const AUTO_CONVERT: u32 = 0x8000_0000;
        const GOOD_CONVERT: u32 = 0x0800_0000;
        const EVENT: u32 = 0x0004_0000;
        // Độ dài 0: bộ đệm ngắn nhất loa cho phép
        check(com!(client.0, 3, (i32, u32, i64, i64, *const u16, *const c_void), 0, AUTO_CONVERT | GOOD_CONVERT | EVENT, 0, 0, format.as_ptr(), null()))?;
        let mut size = 0;
        check(com!(client.0, 4, (*mut u32), &mut size))?;
        let mut o = null_mut();
        check(com!(client.0, 14, (*const GUID, *mut *mut c_void), &IRENDER, &mut o))?;
        let out = Output { device: id, client, render: Com(o), room: unsafe { CreateEventW(null(), 0, 0, null()) }, size };
        check(com!(out.client.0, 13, (HANDLE), out.room))?;
        Ok(out)
    }

    fn fill(&self, mut next: impl FnMut() -> i16) -> Result<u32, i32> {
        let mut waiting = 0;
        check(com!(self.client.0, 6, (*mut u32), &mut waiting))?;
        let n = self.size - waiting;
        if n > 0 {
            let mut p: *mut i16 = null_mut();
            check(com!(self.render.0, 3, (u32, *mut *mut i16), n, &mut p))?;
            for i in 0..n as usize {
                unsafe { *p.add(i) = next() };
            }
            check(com!(self.render.0, 4, (u32, u32), n, 0))?;
        }
        Ok(n)
    }
}

/// Loa mặc định hiện giờ và mã của nó.
fn default_device() -> Result<(Com, Vec<u16>), i32> {
    let list = Com::create(&ENUMERATOR, &IENUMERATOR)?;
    let mut o = null_mut();
    check(com!(list.0, 4, (i32, i32, *mut *mut c_void), 0, 0, &mut o))?;
    let device = Com(o);
    let mut id: *mut u16 = null_mut();
    check(com!(device.0, 5, (*mut *mut u16), &mut id))?;
    let text = unsafe {
        let n = (0..).take_while(|&i| *id.add(i) != 0).count();
        let text = std::slice::from_raw_parts(id, n).to_vec();
        CoTaskMemFree(id as *const c_void);
        text
    };
    Ok((device, text))
}

fn play(out: &mut Option<Output>, first: Call, queue: &Receiver<Call>) -> Result<(), i32> {
    let (device, id) = default_device()?;
    if out.as_ref().is_none_or(|o| o.device != id) {
        *out = None; // người dùng vừa đổi sang loa khác thì đi theo
        *out = Some(Output::open(&device, id)?);
    }
    let Some(o) = out else { return Ok(()) };
    let (mut now, mut old, mut fade, mut silent) = (Some(first), None::<Call>, 0u32, 0usize);
    let mut started = false;
    while silent < QUIET {
        if let Some(call) = queue.try_iter().last() {
            old = now.replace(call);
            fade = FADE;
            silent = 0;
        }
        let n = o.fill(|| {
            let mut v = now.as_mut().and_then(Call::next).unwrap_or(0.0);
            if fade > 0 {
                fade -= 1;
                v += old.as_mut().and_then(Call::next).unwrap_or(0.0) * fade as f64 / FADE as f64;
            }
            v as i16 // tự chặn ở hai đầu, không tràn
        })?;
        if now.is_some_and(|c| 2 * c.at as usize + 4 > c.wav.len()) {
            now = None;
        }
        if now.is_none() {
            silent += n as usize;
        }
        if !started {
            started = true;
            check(com!(o.client.0, 10, ()))?;
        }
        unsafe { WaitForSingleObject(o.room, 200) };
    }
    check(com!(o.client.0, 11, ()))?;
    check(com!(o.client.0, 12, ()))
}
