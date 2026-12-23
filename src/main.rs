#![windows_subsystem = "windows"]

mod app;
mod browser;
mod commands;
mod http;
mod media;
mod native;
mod package_data;
mod player;
mod pointer;
mod power;
mod receiver;
mod store;
mod ui;

use app::{secret, Core};
use commands::action;
use media::media_list;
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR};

const NAME: &str = "krkor";
type Cmd = Result<(), String>;
type Fail = Box<dyn std::error::Error>;

fn main() {
    if let Err(err) = app::run() {
        let msg: Vec<u16> = format!("krkor could not start.\n{err}\0")
            .encode_utf16()
            .collect();
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                msg.as_ptr(),
                windows_sys::core::w!("krkor"),
                MB_ICONERROR,
            );
        }
    }
}
