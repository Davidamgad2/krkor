//! A click-through marker owned by the TV. It never moves the desktop mouse.
//! All window and GDI calls run on krkor's UI thread.
use std::cell::Cell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT, SIZE},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::*,
};
thread_local! {
    static MARKER: Cell<(usize,usize,i32)> = const {Cell::new((0,0,0))};
}
const IDLE_MS: u32 = 2600;
unsafe extern "system" fn timeout(hwnd: HWND, _: u32, id: usize, _: u32) {
    KillTimer(hwnd, id);
    MARKER.with(|m| {
        if m.get().0 == hwnd as usize {
            m.set((0, 0, 0));
            DestroyWindow(hwnd);
        }
    });
}
pub fn clear() {
    MARKER.with(|m| {
        let (h, _, _) = m.replace((0, 0, 0));
        if h != 0 {
            unsafe {
                KillTimer(h as HWND, 1);
                DestroyWindow(h as HWND);
            }
        }
    });
}
unsafe fn draw(hwnd: HWND, position: POINT, side: i32) -> bool {
    let dc = CreateCompatibleDC(null_mut());
    if dc.is_null() {
        return false;
    }
    let mut info: BITMAPINFO = std::mem::zeroed();
    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = side;
    info.bmiHeader.biHeight = -side;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biPlanes = 1;
    let mut bits = null_mut();
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bmp.is_null() {
        DeleteDC(dc);
        return false;
    }
    let data = std::slice::from_raw_parts_mut(bits as *mut u32, (side * side) as usize);
    let center = (side / 2) as f32;
    for y in 0..side {
        for x in 0..side {
            let r = (x as f32 - center).hypot(y as f32 - center) * 16. / center;
            // Premultiplied alpha. The exact click point is a small white dot.
            let color = if r < 1.75 {
                0xffffffff
            } else if r < 3.0 {
                0xff081525
            } else if r < 8.0 {
                0x30061628
            } else if r < 9.0 {
                0xfe0a1527
            } else if r < 11.4 {
                0xff4addff
            } else if r < 13.0 {
                0xffffffff
            } else if r < 14.4 {
                0xe0060d1c
            } else {
                0
            };
            data[(y * side + x) as usize] = color;
        }
    }
    let old = SelectObject(dc, bmp);
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let success = UpdateLayeredWindow(
        hwnd,
        null_mut(),
        &position,
        &SIZE { cx: side, cy: side },
        dc,
        &POINT { x: 0, y: 0 },
        0,
        &blend,
        ULW_ALPHA,
    ) != 0;
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
    success
}
pub fn show(parent: usize, x: f64, y: f64, css_width: usize, css_height: usize) {
    unsafe {
        let owner = parent as HWND;
        if owner.is_null() || IsWindowVisible(owner) == 0 || IsIconic(owner) != 0 {
            return;
        }
        let mut rect: RECT = std::mem::zeroed();
        if GetClientRect(owner, &mut rect) == 0 || rect.right == 0 || css_width == 0 {
            return;
        }
        let scale = rect.right as f64 / css_width as f64;
        let side = (16. * scale).round().clamp(14., 48.) as i32 * 2 + 1;
        let mut pos = POINT {
            x: (x * scale).round() as i32 - side / 2,
            y: rect.bottom - ((css_height as f64 - y) * scale).round() as i32 - side / 2,
        };
        if ClientToScreen(owner, &mut pos) == 0 {
            return;
        }
        MARKER.with(|m| {
            let (raw, prev, sz) = m.get();
            let mut h = raw as HWND;
            if h.is_null() || prev != parent || side != sz || IsWindow(h) == 0 {
                if !h.is_null() && IsWindow(h) != 0 {
                    DestroyWindow(h);
                }
                m.set((0, 0, 0));
                h = CreateWindowExW(
                    WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_LAYERED,
                    windows_sys::core::w!("STATIC"),
                    windows_sys::core::w!("krkor touchpad"),
                    WS_POPUP,
                    pos.x,
                    pos.y,
                    side,
                    side,
                    owner,
                    null_mut(),
                    null_mut(),
                    null(),
                );
                if h.is_null() {
                    return;
                }
                if !draw(h, pos, side) {
                    DestroyWindow(h);
                    return;
                }
                m.set((h as usize, parent, side));
            }
            SetWindowPos(
                h,
                HWND_TOP,
                pos.x,
                pos.y,
                side,
                side,
                SWP_NOACTIVATE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
            SetTimer(h, 1, IDLE_MS, Some(timeout));
        })
    }
}
