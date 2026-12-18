//! Explicit session-only access to an attached local emulator.
use super::NativeLaunch;
use std::{
    collections::BTreeMap,
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub(super) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && name.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
}
#[derive(Default)]
pub struct Android {
    pub(super) serial: String,
    pub(super) apps: BTreeMap<String, String>,
}

impl Android {
    pub(super) fn launch(&self, tools: &Path, id: &str) -> Result<NativeLaunch, String> {
        let pkg = id.strip_prefix("android.").ok_or("Unknown app.")?;
        let name = self
            .apps
            .get(id)
            .ok_or("Connect the emulator from the TV Store.")?;
        let mut cmd = Command::new(tools.join("scrcpy.exe"));
        cmd.current_dir(tools)
            .env("ADB", tools.join("adb.exe"))
            .args([
                "--serial",
                &self.serial,
                "--window-title=krkor Android",
                "--window-borderless",
                "--max-size=1280",
                "--max-fps=30",
                "--video-bit-rate=4M",
            ])
            .arg(format!("--start-app={pkg}"));
        Ok(NativeLaunch {
            cmd,
            title: name.to_owned(),
            android: true,
        })
    }
}

fn adb(tools: &Path, args: &[&str]) -> Result<String, String> {
    let mut child = Command::new(tools.join("adb.exe"))
        .current_dir(tools)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut pipe = child.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut data = String::new();
        let _ = std::io::Read::read_to_string(&mut pipe, &mut data);
        data
    });
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            if !status.success() {
                return Err("Emulator unavailable. Check ADB and reconnect.".into());
            }
            return reader
                .join()
                .map_err(|_| "Cannot read the emulator app list.".into());
        }
        if start.elapsed() > Duration::from_secs(10) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("The emulator did not respond.".into());
        }
        thread::sleep(Duration::from_millis(60));
    }
}
pub fn connect(root: &Path) -> Result<Android, String> {
    let tools = root.join("android");
    if !tools.join("scrcpy.exe").is_file() || !tools.join("adb.exe").is_file() {
        return Err("Extract scrcpy for Windows 3 or newer, including adb.exe, into the android folder next to krkor. Start your emulator and try again.".into());
    }
    let devices = adb(&tools, &["devices"])?;
    let mut locals = devices.lines().filter_map(|line| {
        let mut words = line.split_whitespace();
        let id = words.next()?;
        id.strip_prefix("emulator-")?.parse::<u16>().ok()?;
        (words.next() == Some("device")).then_some(id)
    });
    let serial = locals.next().ok_or(
        "Start a local Android Studio emulator. It must appear as emulator-… in adb devices.",
    )?;
    if locals.next().is_some() {
        return Err("Leave just one local emulator running.".into());
    }
    let mut apps = BTreeMap::new();
    for category in [
        "android.intent.category.LEANBACK_LAUNCHER",
        "android.intent.category.LAUNCHER",
    ] {
        let listing = adb(
            &tools,
            &[
                "-s",
                serial,
                "shell",
                "cmd",
                "package",
                "query-activities",
                "--brief",
                "--components",
                "-a",
                "android.intent.action.MAIN",
                "-c",
                category,
            ],
        )?;
        for line in listing.lines() {
            if let Some((pkg, _)) = line.trim().split_once('/') {
                if !valid_name(pkg) {
                    continue;
                }
                let label = match pkg {
                    "com.android.vending" => "Google Play",
                    "com.spotify.music" | "com.spotify.tv.android" => "Spotify",
                    "com.google.android.youtube.tv" | "com.google.android.youtube" => "YouTube",
                    "com.google.android.apps.youtube.music" => "YouTube Music",
                    "com.netflix.ninja" | "com.netflix.mediaclient" => "Netflix",
                    _ => pkg,
                };
                apps.insert(format!("android.{pkg}"), label.to_string());
            }
        }
    }
    if apps.is_empty() {
        return Err("No launchable apps found on this emulator.".into());
    }
    Ok(Android {
        serial: serial.to_string(),
        apps,
    })
}
