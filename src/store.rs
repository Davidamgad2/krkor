//! Only this catalog can supply URLs, executable names or emulator package IDs.
//! Requests from the remote carry opaque IDs, never command lines.
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

type Entry = (&'static str, &'static str, &'static str, &'static str);
const BUILTIN: &[Entry] = &[
    ("youtube", "YouTube", "Video", ""),
    ("netflix", "Netflix", "Video", ""),
    ("prime", "Prime Video", "Video", ""),
    ("disney", "Disney+", "Video", ""),
];
const SERVICES: &[Entry] = &[
    ("spotify", "Spotify", "Music", "https://open.spotify.com/"),
    (
        "ytmusic",
        "YouTube Music",
        "Music",
        "https://music.youtube.com/",
    ),
    ("twitch", "Twitch", "Video", "https://www.twitch.tv/"),
    (
        "soundcloud",
        "SoundCloud",
        "Music",
        "https://soundcloud.com/",
    ),
    ("anghami", "Anghami", "Music", "https://play.anghami.com/"),
    ("shahid", "Shahid", "Video", "https://shahid.mbc.net/"),
    (
        "applemusic",
        "Apple Music",
        "Music",
        "https://music.apple.com/",
    ),
    ("plex", "Plex", "Video", "https://app.plex.tv/"),
    ("vimeo", "Vimeo", "Video", "https://vimeo.com/"),
    ("deezer", "Deezer", "Music", "https://www.deezer.com/"),
    ("bandcamp", "Bandcamp", "Music", "https://bandcamp.com/"),
    ("mixcloud", "Mixcloud", "Music", "https://www.mixcloud.com/"),
];
const PC: &[Entry] = &[("vlc", "VLC", "Windows", "VideoLAN\\VLC\\vlc.exe")];
pub fn web(id: &str) -> Option<&'static str> {
    SERVICES.iter().find(|e| e.0 == id).map(|e| e.3)
}
pub fn title(id: &str) -> Option<&'static str> {
    SERVICES
        .iter()
        .chain(BUILTIN)
        .chain(PC)
        .find(|e| e.0 == id)
        .map(|e| e.1)
}
fn pc_path(root: &Path, relative: &str) -> Option<PathBuf> {
    let portable = root.join("apps").join(relative);
    if portable.is_absolute() && portable.is_file() {
        return Some(portable);
    }
    ["ProgramFiles", "ProgramFiles(x86)"]
        .iter()
        .filter_map(|key| std::env::var_os(key))
        .map(|base| PathBuf::from(base).join(relative))
        .find(|p| p.is_absolute() && p.is_file())
}
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && name.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
}
#[derive(Default)]
pub struct Android {
    serial: String,
    apps: BTreeMap<String, String>,
}
pub struct Library {
    path: PathBuf,
    installed: BTreeSet<String>,
    android: Android,
    root: PathBuf,
    tools: PathBuf,
}
pub enum Target {
    Web,
    Native(Command, String, bool),
}
impl Library {
    pub fn load(root: &Path) -> Self {
        let path = root.join("runtime").join("library.json");
        let installed = fs::read(&path)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        Self {
            installed,
            path,
            android: Android::default(),
            root: root.to_owned(),
            tools: root.join("android"),
        }
    }
    pub fn title(&self, id: &str) -> Option<&str> {
        title(id).or_else(|| self.android.apps.get(id).map(String::as_str))
    }
    pub fn catalog(&self, desktop: bool) -> Value {
        let mut items = Vec::new();
        let mut push = |id: &str, name: &str, kind: &str, fixed: bool, available: bool| {
            items.push(
                json!({"id":id,"name":name,"kind":kind,"fixed":fixed,"available":available,
     "installed":fixed||self.installed.contains(id)}),
            );
        };
        for &(id, name, kind, _) in SERVICES {
            push(id, name, kind, false, true)
        }
        for &(id, name, kind, _) in BUILTIN {
            push(id, name, kind, true, true)
        }
        for &(id, name, kind, bin) in PC {
            push(id, name, kind, false, pc_path(&self.root, bin).is_some())
        }
        for (id, name) in &self.android.apps {
            push(id, name, "Android", false, true)
        }
        for id in &self.installed {
            if let Some(pkg) = id.strip_prefix("android.") {
                if !self.android.apps.contains_key(id) && valid_name(pkg) {
                    push(id, pkg, "Android", false, false)
                }
            }
        }
        json!({"items":items,"desktop":desktop,"android":!self.android.serial.is_empty()})
    }
    pub fn change(&mut self, id: &str, install: bool) -> Result<(), String> {
        let item = self.catalog(false)["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["id"] == id)
            .cloned()
            .ok_or("Unknown app.")?;
        if item["fixed"] == true {
            return Err("Included with krkor.".into());
        }
        if install && item["available"] != true {
            return Err("Set up this app on the PC first.".into());
        }
        let mut updated = self.installed.clone();
        if install {
            updated.insert(id.to_owned());
        } else {
            updated.remove(id);
        }
        let data = serde_json::to_vec(&updated).map_err(|e| e.to_string())?;
        let temp = self.path.with_extension("tmp");
        fs::write(&temp, data)
            .and_then(|_| fs::rename(temp, &self.path))
            .map_err(|e| format!("Cannot save library. {e}"))?;
        self.installed = updated;
        Ok(())
    }
    pub fn resolve(&self, id: &str) -> Result<Target, String> {
        if !self.installed.contains(id) {
            return Err("Add this app in the Store first.".into());
        }
        if web(id).is_some() {
            return Ok(Target::Web);
        }
        if let Some(&(_, name, _, path)) = PC.iter().find(|e| e.0 == id) {
            let mut cmd =
                Command::new(pc_path(&self.root, path).ok_or("Install the Windows app first.")?);

            cmd.args([
                "--intf=qt",
                "--ignore-config",
                "--no-media-library",
                "--no-one-instance",
                "--no-qt-privacy-ask",
                "--no-qt-updates-notif",
                "--no-qt-system-tray",
                "--no-video-title-show",
            ]);
            return Ok(Target::Native(cmd, name.to_string(), false));
        }
        if let Some(pkg) = id.strip_prefix("android.") {
            let name = self
                .android
                .apps
                .get(id)
                .ok_or("Connect the emulator from the TV Store.")?;
            let mut cmd = Command::new(self.tools.join("scrcpy.exe"));
            cmd.current_dir(&self.tools)
                .env("ADB", self.tools.join("adb.exe"))
                .args([
                    "--serial",
                    &self.android.serial,
                    "--window-title=krkor Android",
                    "--window-borderless",
                    "--max-size=1280",
                    "--max-fps=30",
                    "--video-bit-rate=4M",
                ])
                .arg(format!("--start-app={pkg}"));
            return Ok(Target::Native(cmd, name.to_string(), true));
        }
        Err("Unknown app.".into())
    }
    pub fn set_android(&mut self, device: Android) {
        self.android = device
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistent_allowlist() {
        let root = std::env::temp_dir().join(crate::secret());
        fs::create_dir_all(root.join("runtime")).unwrap();
        let mut lib = Library::load(&root);
        assert!(lib.change("youtube", false).is_err());
        assert!(lib.change("file:///test", true).is_err());
        assert!(lib.resolve("spotify").is_err());
        assert!(lib.change("spotify", true).is_ok());
        let mut next = Library::load(&root);
        assert!(matches!(next.resolve("spotify"), Ok(Target::Web)));
        assert!(!next.catalog(true)["android"].as_bool().unwrap());
        next.change("spotify", false).unwrap();
        assert!(Library::load(&root).resolve("spotify").is_err());
        fs::remove_file(next.path).unwrap();
        fs::remove_dir(root.join("runtime")).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn emulator_choices_are_scoped_to_the_connected_session() {
        let root = std::env::temp_dir().join(crate::secret());
        fs::create_dir_all(root.join("runtime")).unwrap();
        let mut lib = Library::load(&root);
        let id = "android.com.spotify.music";
        assert!(lib.change(id, true).is_err());
        lib.set_android(Android {
            serial: "emulator-5554".to_owned(),
            apps: BTreeMap::from([(id.to_owned(), "Spotify".to_owned())]),
        });
        lib.change(id, true).unwrap();
        let Target::Native(cmd, _, true) = lib.resolve(id).unwrap() else {
            panic!("Expected a mirror for the selected package");
        };
        assert_eq!(
            Path::new(cmd.get_program()),
            root.join("android/scrcpy.exe")
        );
        assert!(cmd
            .get_args()
            .any(|arg| arg == "--start-app=com.spotify.music"));
        assert!(cmd.get_args().any(|arg| arg == "emulator-5554"));
        assert!(lib.resolve("android.other.package").is_err());
        lib.set_android(Android::default());
        assert!(lib.resolve(id).is_err());
        let mut restarted = Library::load(&root);
        assert!(restarted.resolve(id).is_err());
        restarted.change(id, false).unwrap();
        fs::remove_file(restarted.path).unwrap();
        fs::remove_dir(root.join("runtime")).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn package_names() {
        assert!(valid_name("com.spotify.music"));
        for bad in ["", "foo..bar", "--help", "x;y", "a/b", "a b"] {
            assert!(!valid_name(bad))
        }
    }
}
