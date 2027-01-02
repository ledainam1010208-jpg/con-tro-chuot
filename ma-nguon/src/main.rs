//! Con Trỏ Chuột: con vật 3D chạy theo con trỏ chuột. Phần lõi (dáng, chuyển động, lông, dấu chân) dùng chung;
//! mỗi hệ điều hành có phần riêng trong thư mục mac và win.
#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]

mod brain;
mod choices;
mod config;
mod dot;
mod gun;
mod math;
mod painter;
mod renderer;
mod rig;
mod sitter;
mod skins;
mod trail;
#[cfg(any(windows, test))]
mod two_fingers;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(windows)]
mod win;

#[cfg(test)]
mod so_khop;

fn main() {
    #[cfg(target_os = "macos")]
    mac::app::run(!std::env::args().any(|a| a == "--an"));
    #[cfg(windows)]
    std::process::exit(win::app::run());
    #[cfg(not(any(windows, target_os = "macos")))]
    eprintln!("Ứng dụng này chỉ chạy trên Windows và macOS.");
}
