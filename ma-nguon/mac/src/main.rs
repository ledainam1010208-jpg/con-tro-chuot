//! Con Trỏ Chuột bản macOS. Phần lõi (dáng, chuyển động, lông, dấu chân) là bản dịch từng dòng của mã C# bên bản Windows;
//! `cargo test` đối chiếu hai bên bằng tệp chuẩn do C# tạo ra (xem thư mục so-khop).
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

mod brain;
mod config;
mod math;
mod renderer;
mod rig;
mod sitter;
mod skins;
mod trail;

#[cfg(target_os = "macos")]
mod mac;

#[cfg(test)]
mod so_khop;

fn main() {
    #[cfg(target_os = "macos")]
    mac::app::run(!std::env::args().any(|a| a == "--an"));
    #[cfg(not(target_os = "macos"))]
    eprintln!("Bản này chỉ chạy trên macOS.");
}
