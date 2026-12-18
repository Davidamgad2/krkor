//! Keep the child webview and the remote pointer in the same coordinate space.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use tauri::{Manager, PhysicalPosition, PhysicalSize};

const HEIGHT: f64 = 56.;
static EXPANDED: AtomicBool = AtomicBool::new(false);
static WIDTH: AtomicUsize = AtomicUsize::new(1280);
static VIEW_HEIGHT: AtomicUsize = AtomicUsize::new(720);

pub(super) fn set_expanded(expanded: bool) {
    EXPANDED.store(expanded, Ordering::Relaxed);
}

pub(super) fn toggle_expanded(window: &tauri::Window) {
    EXPANDED.fetch_xor(true, Ordering::Relaxed);
    resize(window);
}

pub(super) fn dimensions() -> (usize, usize) {
    (
        WIDTH.load(Ordering::Relaxed),
        VIEW_HEIGHT.load(Ordering::Relaxed),
    )
}

pub(super) fn offset(factor: f64) -> u32 {
    if EXPANDED.load(Ordering::Relaxed) {
        0
    } else {
        (HEIGHT * factor).round() as u32
    }
}
pub fn resize(window: &tauri::Window) {
    if let (Some(v), Ok(s), Ok(f)) = (
        window.get_webview("content"),
        window.inner_size(),
        window.scale_factor(),
    ) {
        let top = offset(f);
        WIDTH.store((s.width as f64 / f).round() as usize, Ordering::Relaxed);
        VIEW_HEIGHT.store(
            (s.height.saturating_sub(top) as f64 / f).round() as usize,
            Ordering::Relaxed,
        );
        if s.width > 0 && s.height > top {
            let _ = v.set_bounds(tauri::Rect {
                position: PhysicalPosition::new(0, top as i32).into(),
                size: PhysicalSize::new(s.width, s.height - top).into(),
            });
        }
    }
}
