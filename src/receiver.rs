use super::*;
use std::io::{self, Read, Write};
fn install(root: &Path) -> io::Result<PathBuf> {
    let dir = root.join("airplay");
    let package = include_bytes!(concat!(env!("OUT_DIR"), "/receiver.gz"));
    let tag = format!("1.74-live-{}", package.len());
    if dir.join(r"bin\uxplay.exe").is_file()
        && dir.join(r"lib\gstreamer-1.0\libgstlevel.dll").is_file()
        && fs::read_to_string(dir.join(".version")).ok().as_deref() == Some(&tag)
    {
        return Ok(dir);
    }
    let mut zip = flate2::read::GzDecoder::new(&package[..]);
    let pending = root.join(format!("receiver-{}", std::process::id()));
    fs::create_dir_all(&pending)?;
    let mut written = 0;
    loop {
        let mut short = [0u8; 2];
        zip.read_exact(&mut short)?;
        let n = u16::from_le_bytes(short) as usize;
        if n == 0 {
            break;
        }
        let mut raw = vec![0; n];
        zip.read_exact(&mut raw)?;
        let file = PathBuf::from(String::from_utf8(raw).map_err(io::Error::other)?);
        if !file
            .components()
            .all(|x| matches!(x, std::path::Component::Normal(_)))
        {
            return Err(io::Error::other("Invalid bundled file name."));
        }
        let path = pending.join(&file);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut length = [0u8; 4];
        zip.read_exact(&mut length)?;
        let count = u32::from_le_bytes(length) as u64;
        let mut out = fs::File::create(path)?;
        if io::copy(&mut zip.by_ref().take(count), &mut out)? != count {
            return Err(io::Error::other("Receiver file truncated."));
        }
        out.flush()?;
        written += 1;
    }
    if written < 20 || !pending.join(r"bin\uxplay.exe").is_file() || zip.read(&mut [0])? != 0 {
        return Err(io::Error::other("Receiver package invalid."));
    }
    fs::write(pending.join(".version"), tag)?;
    if dir.exists() {
        fs::rename(&dir, root.join(format!("prior-receiver-{}", secret())))?;
    }
    fs::rename(&pending, &dir)?;
    Ok(dir)
}
pub fn directory(root: &Path) -> io::Result<PathBuf> {
    let local = root.join("airplay");
    if local.join(r"bin\uxplay.exe").is_file()
        && local.join(r"lib\gstreamer-1.0\libgstlevel.dll").is_file()
    {
        return Ok(local);
    }
    install(&root.join("runtime"))
}

// UxPlay creates its D3D video surface only after the phone connects.
// Dock the receiver's own window in the TV client area when it becomes visible.
use windows_sys::Win32::Foundation::{HWND, RECT};
struct ReceiverWindow {
    pid: u32,
    handle: HWND,
}
unsafe extern "system" fn find(hwnd: HWND, param: isize) -> i32 {
    let wanted = &mut *(param as *mut ReceiverWindow);
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == wanted.pid && IsWindowVisible(hwnd) != 0 {
        let mut size = RECT {
            left: 0,
            right: 0,
            top: 0,
            bottom: 0,
        };
        GetClientRect(hwnd, &mut size);
        if size.right > 90 && size.bottom > 50 {
            wanted.handle = hwnd;
            return 0;
        }
    }
    1
}
pub fn dock(pid: u32, main: usize) {
    thread::spawn(move || unsafe {
        let parent = main as HWND;
        let proc = windows_sys::Win32::System::Threading::OpenProcess(0x00100000, 0, pid);
        if proc.is_null() {
            return;
        }
        let mut target = ReceiverWindow {
            pid,
            handle: std::ptr::null_mut(),
        };
        let mut size = (0, 0);
        while IsWindow(parent) != 0
            && windows_sys::Win32::System::Threading::WaitForSingleObject(proc, 450) == 258
        {
            if IsWindow(target.handle) == 0 {
                target.handle = std::ptr::null_mut();
                EnumWindows(Some(find), &mut target as *mut _ as isize);
                if target.handle.is_null() {
                    continue;
                }
                let w = target.handle;
                let style = GetWindowLongW(w, GWL_STYLE) as u32;
                SetWindowLongW(
                    w,
                    GWL_STYLE,
                    ((style & !(WS_POPUP | WS_CAPTION | WS_THICKFRAME | WS_SYSMENU))
                        | WS_CHILD
                        | WS_VISIBLE) as i32,
                );
                SetParent(w, parent);
                if GetParent(w) != parent {
                    SetWindowLongW(w, GWL_STYLE, style as i32);
                    break;
                }
                size = (0, 0);
            }
            let mut rect = RECT {
                left: 0,
                right: 0,
                top: 0,
                bottom: 0,
            };
            GetClientRect(parent, &mut rect);
            if rect.right > 0 && rect.bottom > 0 && size != (rect.right, rect.bottom) {
                size = (rect.right, rect.bottom);
                SetWindowPos(
                    target.handle,
                    HWND_TOP,
                    0,
                    0,
                    size.0,
                    size.1,
                    SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
            }
        }
        windows_sys::Win32::Foundation::CloseHandle(proc);
    });
}
