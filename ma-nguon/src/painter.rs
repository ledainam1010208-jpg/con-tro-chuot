//! Một luồng vẽ chung cho các con vật ngồi trong cửa sổ: con vật ngoài màn hình vẫn mượt, và chỉ tốn một bộ đệm vẽ.
//! Bỏ Painter thì luồng tự dừng và trả bộ nhớ.

use crate::renderer::Renderer;
use crate::rig::{self, Pose};
use std::sync::mpsc::{channel, Receiver, Sender};

pub struct Job {
    pub who: usize,
    pub pose: Pose,
    pub height: f64,
    pub pixels: Vec<u32>,
    pub size: usize,
}

pub struct Painter {
    pub jobs: Sender<Job>,
    pub done: Receiver<Job>,
}

impl Painter {
    pub fn new() -> Painter {
        let (jobs, todo) = channel::<Job>();
        let (finished, done) = channel();
        let _ = std::thread::Builder::new().name("Vẽ con vật trong nhà".into()).stack_size(1 << 20).spawn(move || {
            let mut r = Renderer::new();
            for mut job in todo {
                rig::draw(&mut r, &job.pose, job.height);
                job.size = r.size;
                job.pixels.clear();
                job.pixels.extend_from_slice(&r.pixels);
                if finished.send(job).is_err() {
                    break;
                }
            }
        });
        Painter { jobs, done }
    }
}
