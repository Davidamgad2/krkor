//! Embed only a top-level window created by the process we started.
use serde_json::Value;
use std::{
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};
use tauri::WebviewWindow;
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{ClientToScreen, ScreenToClient},
    UI::WindowsAndMessaging::*,
};
#[link(name = "user32")]
extern "system" {
    fn GetDpiForWindow(hwnd: HWND) -> u32;
}
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
struct Search {
    pid: u32,
    found: HWND,
}
unsafe extern "system" fn find(hwnd: HWND, data: isize) -> i32 {
    let search = &mut *(data as *mut Search);
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == search.pid
        && IsWindowVisible(hwnd) != 0
        && GetWindow(hwnd, GW_OWNER).is_null()
        && GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW == 0
    {
        let mut r: RECT = std::mem::zeroed();
        if GetClientRect(hwnd, &mut r) != 0 && r.right >= 160 && r.bottom >= 100 {
            search.found = hwnd;
            return 0;
        }
    }
    1
}
pub fn resize() {
    unsafe {
        let h = ACTIVE.load(Ordering::SeqCst) as HWND;
        if h.is_null() {
            return;
        }
        let parent = GetParent(h);
        let mut r: RECT = std::mem::zeroed();
        if !parent.is_null() && GetClientRect(parent, &mut r) != 0 {
            let top = (GetDpiForWindow(parent) as i32 * 56 / 96).max(1);
            SetWindowPos(
                h,
                HWND_TOP,
                0,
                top,
                r.right,
                (r.bottom - top).max(1),
                SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
            );
        }
    }
}
pub struct Host {
    child: Child,
    handle: usize,
    owner: usize,
    win: WebviewWindow,
    android: bool,
    x: f64,
    y: f64,
}
pub struct Pending {
    child: Option<Child>,
    hwnd: usize,
}
impl Drop for Pending {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
impl Pending {
    pub fn wait(
        mut cmd: Command,
        name: &str,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<Self, String> {
        let mut child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| format!("{name} could not start. {e}"))?;
        let start = Instant::now();
        let mut search = Search {
            pid: child.id(),
            found: std::ptr::null_mut(),
        };
        loop {
            if !matches!(child.try_wait(), Ok(None)) {
                return Err(format!("{name} did not create its own window. Close any existing instance and try again."));
            }
            unsafe {
                EnumWindows(Some(find), &mut search as *mut _ as isize);
            }
            if !search.found.is_null() {
                break;
            }
            if cancel.load(Ordering::Acquire) || start.elapsed() > Duration::from_secs(40) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "Timed out opening {name} in krkor. Check its setup on the PC."
                ));
            }
            thread::sleep(Duration::from_millis(35))
        }
        Ok(Self {
            child: Some(child),
            hwnd: search.found as usize,
        })
    }
    pub fn attach(
        mut self,
        win: &WebviewWindow,
        name: &str,
        android: bool,
    ) -> Result<Host, String> {
        let owner = win.hwnd().map_err(|e| e.to_string())?.0 as HWND;
        let hwnd = self.hwnd as HWND;
        let mut pid = 0;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        if pid != self.child.as_ref().unwrap().id() {
            return Err("The player closed before it could be embedded.".into());
        }

        unsafe {
            let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            SetWindowLongW(
                hwnd,
                GWL_STYLE,
                ((style & !(WS_POPUP | WS_CAPTION | WS_THICKFRAME | WS_MAXIMIZE | WS_MINIMIZE))
                    | WS_CHILD) as i32,
            );
            SetParent(hwnd, owner);
            if GetParent(hwnd) != owner || IsChild(owner, hwnd) == 0 {
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
                return Err(format!("Windows could not embed {name}."));
            }
        }
        let _ = win.eval(format!(
            "window.storeUI.native({})",
            serde_json::json!(name)
        ));
        ACTIVE.store(hwnd as usize, Ordering::SeqCst);
        resize();
        let (x, y) = win
            .inner_size()
            .map(|s| (s.width as f64 / 2., s.height as f64 / 2.))
            .unwrap_or((200., 200.));
        Ok(Host {
            child: self.child.take().unwrap(),
            handle: hwnd as usize,
            owner: owner as usize,
            win: win.clone(),
            android,
            x,
            y,
        })
    }
}
impl Host {
    fn owns(&self, h: HWND) -> bool {
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(h, &mut pid);
            pid == self.child.id()
                && (h == self.handle as HWND || IsChild(self.handle as HWND, h) != 0)
        }
    }
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
            && self.owns(self.handle as HWND)
            && unsafe { GetParent(self.handle as HWND) == self.owner as HWND }
    }
    pub fn android(&self) -> bool {
        self.android
    }
    pub fn input(&mut self, b: &Value) -> crate::Cmd {
        if !self.alive() {
            return Err("App closed.".into());
        }
        let kind = b["action"].as_str().unwrap_or_default();
        let h = self.handle as HWND;
        unsafe {
            if matches!(kind, "pointer" | "click" | "scroll") {
                let mut r: RECT = std::mem::zeroed();
                GetClientRect(h, &mut r);
                let scale = self.win.scale_factor().unwrap_or(1.);
                let bound = |s: &str| b[s].as_f64().unwrap_or_default().clamp(-330., 330.);
                if kind == "pointer" {
                    self.x = (self.x + bound("dx") * scale).clamp(0., (r.right - 1).max(0) as f64);
                    self.y = (self.y + bound("dy") * scale).clamp(0., (r.bottom - 1).max(0) as f64);
                }
                let (owner, x, y) = (self.owner, self.x, self.y);
                let _ = self.win.run_on_main_thread(move || {
                    crate::pointer::show(owner, x, y, r.right as usize, r.bottom as usize)
                });
                let mut screen = POINT {
                    x: x as i32,
                    y: y as i32,
                };
                ClientToScreen(h, &mut screen);
                let mut target = h;
                let mut pt = screen;
                for _ in 0..20 {
                    pt = screen;
                    ScreenToClient(target, &mut pt);
                    let next = ChildWindowFromPointEx(
                        target,
                        pt,
                        CWP_SKIPDISABLED | CWP_SKIPINVISIBLE | CWP_SKIPTRANSPARENT,
                    );
                    if next == target || next.is_null() || !self.owns(next) {
                        break;
                    }
                    target = next;
                }
                let pack = |p: POINT| ((p.x & 65535) | ((p.y & 65535) << 16)) as isize;
                if kind == "scroll" {
                    let delta = if bound("dy") > 0. { -120i16 } else { 120i16 };
                    PostMessageW(
                        target,
                        WM_MOUSEWHEEL,
                        (delta as u16 as usize) << 16,
                        pack(screen),
                    );
                } else {
                    PostMessageW(target, WM_MOUSEMOVE, 0, pack(pt));
                    if kind == "click" {
                        PostMessageW(target, WM_LBUTTONDOWN, 1, pack(pt));
                        PostMessageW(target, WM_LBUTTONUP, 0, pack(pt));
                    }
                }
                return Ok(());
            }
            let mut info: GUITHREADINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
            let tid = GetWindowThreadProcessId(h, std::ptr::null_mut());
            let focus = if GetGUIThreadInfo(tid, &mut info) != 0 && self.owns(info.hwndFocus) {
                info.hwndFocus
            } else {
                h
            };
            if kind == "text" {
                for unit in b["text"]
                    .as_str()
                    .unwrap_or_default()
                    .encode_utf16()
                    .take(1024)
                {
                    PostMessageW(focus, WM_CHAR, unit as usize, 1);
                }
            } else if kind == "key" {
                let key = b["key"].as_str().unwrap_or_default();
                let vk = match key {
                    "left" => 37,
                    "up" => 38,
                    "right" => 39,
                    "down" => 40,
                    "enter" => 13,
                    "back" => 27,
                    "backspace" => 8,
                    "play" | "space" => 32,
                    "next" => 176,
                    "prev" => 177,
                    "tab" => 9,
                    _ => return Err("This app supports the touchpad, arrows and Home.".into()),
                };
                PostMessageW(focus, WM_KEYDOWN, vk, 1);
                PostMessageW(focus, WM_KEYUP, vk, 0xc0000001u32 as isize);
            } else {
                return Err("Unsupported app control.".into());
            }
        }
        Ok(())
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        ACTIVE
            .compare_exchange(self.handle, 0, Ordering::SeqCst, Ordering::SeqCst)
            .ok();
        let h = self.handle as HWND;
        if self.owns(h) {
            unsafe {
                ShowWindowAsync(h, SW_HIDE);
                PostMessageW(h, WM_CLOSE, 0, 0);
            }
        }
        let _ = self.win.eval("window.storeUI.native(null)");
        let _ = self.win.run_on_main_thread(crate::pointer::clear);
    }
}
