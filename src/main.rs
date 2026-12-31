#![windows_subsystem = "windows"]
use deskroach::Scene;
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::{core::w, Win32::UI::WindowsAndMessaging::*};

mod platform;

fn main() {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let mut args = std::env::args_os().skip(1);
    let test_seconds = if args.next().as_deref() == Some(std::ffi::OsStr::new("--test-seconds")) {
        let Some(seconds) = args
            .next()
            .and_then(|s| s.to_string_lossy().parse::<f32>().ok())
            .filter(|s| (0.1..=120.0).contains(s))
        else {
            return;
        };
        Some(seconds)
    } else {
        None
    };
    let mut scene = Scene::new(seed);
    if cfg!(feature = "spider-preview") {
        scene.select(Some(deskroach::Species::Spider));
        scene.set_count(1);
        scene.weave_now();
    }
    if let Err(e) = platform::run(scene, test_seconds) {
        let msg: Vec<u16> = e.encode_utf16().chain([0]).collect();
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                msg.as_ptr(),
                w!("桌面宠物"),
                MB_ICONERROR | MB_OK,
            );
        }
        std::process::exit(1);
    }
}
