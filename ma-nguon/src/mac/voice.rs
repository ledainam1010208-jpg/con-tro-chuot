//! Phát tiếng kêu. Lệnh phát của macOS mất 20-60 ms (lần đầu gần 200 ms), nên làm lần lượt ở luồng riêng để con vật không khựng đúng lúc vỗ.
//! Tiếng mới cắt tiếng cũ: bấm nhanh thì con vật kêu dồn chứ không chồng tiếng.

use super::objc::*;
use crate::math::Random;
use std::sync::mpsc::{channel, Sender};

pub struct Voice {
    calls: Sender<Vec<u8>>,
    rnd: Random,
}

impl Voice {
    pub fn new(seed: i32) -> Voice {
        let (calls, queue) = channel::<Vec<u8>>();
        let speaker = std::thread::Builder::new().name("Tiếng kêu".into()).stack_size(512 * 1024);
        let _ = speaker.spawn(move || {
            let mut playing = NIL;
            for wav in queue {
                pool(|| {
                    if !playing.is_null() {
                        send!(playing, "stop");
                        send!(playing, "release");
                    }
                    let data = send!(class("NSData"), "dataWithBytes:length:", wav.as_ptr() as Id, wav.len());
                    playing = send!(send!(class("NSSound"), "alloc"), "initWithData:", data);
                    if !playing.is_null() {
                        send!(playing, "play");
                    }
                });
            }
        });
        Voice { calls, rnd: Random::new(seed) }
    }

    /// Mỗi lần cao thấp hơn kém tối đa 6% cho đỡ giống máy: chỉ cần ghi lại tần số lấy mẫu ở đầu tệp.
    pub fn cry(&mut self, wav: &[u8]) {
        let rate = (22050.0 * (0.94 + 0.12 * self.rnd.double())) as u32;
        let mut wav = wav.to_vec();
        wav[24..28].copy_from_slice(&rate.to_le_bytes());
        wav[28..32].copy_from_slice(&(rate * 2).to_le_bytes());
        let _ = self.calls.send(wav); // luồng phát không tạo được thì con vật chỉ im, không ảnh hưởng gì khác
    }
}
