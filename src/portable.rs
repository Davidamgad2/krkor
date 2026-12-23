#![windows_subsystem = "windows"]
// The optional x64 portable distribution includes the native launcher, the
// WebView2 loader and the complete TV application. The launcher exits after
// starting the single krkor window. No service or installer is required.
mod portable_package;
#[cfg(not(test))]
use std::{env, fs, io::Write, process::Command};
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};
#[cfg(not(test))]
const LOADER: &[u8] = include_bytes!("../WebView2Loader.dll");

fn same<R: Read>(file: &Path, source: &mut R, len: u64) -> io::Result<bool> {
    let Ok(mut current) = File::open(file) else {
        return Ok(false);
    };
    if current.metadata()?.len() != len {
        return Ok(false);
    }
    let mut incoming = [0; 65536];
    let mut existing = [0; 65536];
    let mut remaining = len;
    while remaining > 0 {
        let n = remaining.min(incoming.len() as u64) as usize;
        current.read_exact(&mut existing[..n])?;
        source.read_exact(&mut incoming[..n])?;
        if incoming[..n] != existing[..n] {
            return Ok(false);
        }
        remaining -= n as u64;
    }
    Ok(true)
}
#[test]
#[ignore = "requires a finished release package"]
fn verify_packaged_app() -> io::Result<()> {
    let mut file = File::open("dist/krkor-portable.exe")?;
    let (start, length) = portable_package::payload(&mut file)?;
    file.seek(SeekFrom::Start(start))?;
    assert!(same(Path::new("dist/krkor.exe"), &mut file, length)?);
    Ok(())
}

#[cfg(not(test))]
fn run() -> io::Result<()> {
    let name = env::current_exe()?;
    let root = name
        .parent()
        .ok_or_else(|| io::Error::other("Missing folder."))?;
    let mut file = File::open(&name)?;
    let (start, len) = portable_package::payload(&mut file)?;
    let dir = root.join(r"runtime\krkor-app");
    fs::create_dir_all(&dir)?;
    let exe = dir.join("krkor.exe");
    let dll = dir.join("WebView2Loader.dll");
    if !same(&dll, &mut &LOADER[..], LOADER.len() as u64)? {
        fs::write(&dll, LOADER)?;
    }
    file.seek(SeekFrom::Start(start))?;
    if !same(&exe, &mut file, len)? {
        file.seek(SeekFrom::Start(start))?;
        let tmp = dir.join(format!("krkor-{}.tmp", std::process::id()));
        let mut out = File::create(&tmp)?;
        if io::copy(&mut file.take(len), &mut out)? != len {
            return Err(io::Error::other("Short package."));
        }
        out.flush()?;
        drop(out);
        fs::rename(&tmp, &exe)?;
    }
    Command::new(exe).current_dir(root).spawn()?;
    Ok(())
}
#[cfg(not(test))]
fn main() {
    if let Err(error) = run() {
        let message:Vec<u16>=format!("Unable to start krkor.\n{error}\nClose any earlier portable copy and use a folder you can write to.\0").encode_utf16().collect();
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                std::ptr::null_mut(),
                message.as_ptr(),
                windows_sys::core::w!("krkor"),
                16,
            );
        }
    }
}
