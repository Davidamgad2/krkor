#![windows_subsystem = "windows"]

mod browser;
mod http;
mod native;
mod pointer;
mod power;
mod receiver;
mod store;
mod ui;
use browser::Embedded;
use rand::{Rng, RngCore};
use serde_json::{json, Value};
use std::{
    env, fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Instant,
};
use tauri::Manager;
use tauri::{WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows_sys::Win32::{System::Power::*, UI::WindowsAndMessaging::*};

const NAME: &str = "krkor";
type Cmd = Result<(), String>;
type Fail = Box<dyn std::error::Error>;
fn secret() -> String {
    let mut raw = [0; 24];
    rand::rngs::OsRng.fill_bytes(&mut raw);
    raw.iter().map(|b| format!("{b:02x}")).collect()
}
struct Player {
    starting: Option<Arc<AtomicBool>>,
    host: Option<native::Host>,
    edge: Embedded,
    air: Option<Child>,
    app: String,
    message: String,
}
impl Player {
    fn stop(&mut self) {
        if let Some(flag) = self.starting.take() {
            flag.store(true, Ordering::Release);
        }
        self.host.take();
        self.edge.close();
        if let Some(mut p) = self.air.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
        self.app = "home".into();
        self.message.clear();
    }
    fn update(&mut self) {
        if self
            .air
            .as_mut()
            .is_some_and(|a| !matches!(a.try_wait(), Ok(None)))
        {
            self.air = None;
            self.app = "home".into();
            self.message = "AirPlay stopped. Check runtime/airplay.log on your PC.".into();
        } else if self.host.as_mut().is_some_and(|h| !h.alive()) {
            self.host.take();
            self.app = "home".into();
        } else if (store::web(&self.app).is_some()
            || matches!(
                self.app.as_str(),
                "netflix" | "youtube" | "prime" | "disney" | "browser"
            ))
            && !self.edge.alive()
        {
            self.app = "home".into();
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        self.stop()
    }
}

struct Core {
    library: Mutex<store::Library>,
    root: PathBuf,
    player: Mutex<Player>,
    pin: String,
    airpin: String,
    token: String,
    local: String,
    paired: AtomicBool,
    failures: Mutex<Vec<Instant>>,
    phone: String,
    qr: String,
    shutdown: power::Countdown,
}
fn start_air(core: &Core) -> Result<Child, String> {
    let dir = receiver::directory(&core.root)
        .map_err(|e| format!("AirPlay files could not be prepared. {e}"))?;
    let runtime = core.root.join("runtime");
    let exe = dir.join("bin/uxplay.exe");
    if !exe.is_file() {
        return Err("The AirPlay receiver is missing from the krkor folder.".into());
    }
    let log = fs::File::create(runtime.join("airplay.log")).map_err(|e| e.to_string())?;
    let mut cmd = Command::new(exe);
    cmd.current_dir(&dir)
        .env("KRKOR_AIRPLAY_MODE", "live")
        .env("HOME", &runtime)
        .env("USERPROFILE", &runtime)
        .args([
            "-n",
            NAME,
            "-nh",
            "-pin",
            &core.airpin,
            "-p",
            "19000",
            "-s",
            "1920x1080@60",
            "-vsync",
            "no",
            "-vs",
            "d3d11videosink",
        ])
        .env(
            "PATH",
            env::join_paths(
                std::iter::once(dir.join("bin"))
                    .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default())),
            )
            .map_err(|e| e.to_string())?,
        )
        .env("GST_PLUGIN_SYSTEM_PATH_1_0", dir.join(r"lib\gstreamer-1.0"))
        .env(
            "GST_PLUGIN_SCANNER",
            dir.join(r"libexec\gstreamer-1.0\gst-plugin-scanner.exe"),
        )
        .env("GST_REGISTRY", runtime.join("gst-registry.bin"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log)
        .creation_flags(0x08000000);
    let mut p = cmd
        .spawn()
        .map_err(|e| format!("Couldn't start AirPlay. {e}"))?;
    thread::sleep(std::time::Duration::from_millis(350));
    if let Ok(Some(_)) = p.try_wait() {
        return Err("AirPlay exited. Check runtime/airplay.log.".into());
    }
    Ok(p)
}

fn media_list(root: &Path) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    if let Ok(dir) = fs::read_dir(root.join("Media")) {
        for entry in dir.flatten().take(3000) {
            if !entry.file_type().is_ok_and(|x| x.is_file()) {
                continue;
            }
            let path = entry.path();
            if http::mime(&path).is_none() {
                continue;
            }
            let title = entry.file_name().to_string_lossy().to_string();
            files.push((title, path));
        }
    }
    files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    files
}

fn system_audio(key: &str) -> bool {
    let command = match key {
        "mute" => 8,
        "quieter" => 9,
        "louder" => 10,
        _ => return false,
    };
    unsafe {
        let shell = GetShellWindow();
        if !shell.is_null() {
            PostMessageW(shell, 0x0319, shell as usize, command << 16);
        }
    }
    true
}
fn action(core: &Core, win: &WebviewWindow, body: Value, desktop: bool) -> Cmd {
    let kind = body["action"].as_str().unwrap_or("");
    let arg = body["app"].as_str().unwrap_or("");
    let key = body["key"].as_str().unwrap_or("");
    let eval = |s: &str| win.eval(s).map_err(|e| e.to_string());
    let home = || {
        let _ = win.unminimize();
        let _ = win.set_focus();
        eval("window.krkor.home()")
    };
    if kind == "cancelShutdown" {
        core.shutdown.cancel();
        return eval("window.krkor.shutdown(0)");
    }
    if kind == "shutdown" && !desktop && body["confirm"] == "SHUT DOWN PC" {
        if core.shutdown.seconds() > 0 {
            return Err("Already scheduled.".into());
        }
        let mut p = core.player.lock().map_err(|_| "Restart krkor.")?;
        p.stop();
        home()?;
        eval("window.krkor.shutdown(30)")?;
        core.shutdown.arm();
        return Ok(());
    }
    if core.shutdown.seconds() > 0 && kind != "window" {
        return Err("Cancel the pending shutdown first.".into());
    }
    if kind == "window" && desktop {
        return match body["mode"].as_str() {
            Some("fullscreen") => win
                .set_fullscreen(!win.is_fullscreen().unwrap_or(false))
                .map_err(|e| e.to_string()),
            Some("close") => win.close().map_err(|e| e.to_string()),
            _ => Err("Unknown window action".into()),
        };
    }
    if kind == "key" && system_audio(key) {
        return Ok(());
    }
    let mut p = core.player.lock().map_err(|_| "Restart krkor.")?;
    p.update();
    match kind {
        "open"
            if !matches!(
                arg,
                "home" | "airplay" | "youtube" | "netflix" | "disney" | "prime" | "browser"
            ) =>
        {
            let target = core
                .library
                .lock()
                .map_err(|_| "Library unavailable.")?
                .resolve(arg)?;
            p.stop();
            home()?;
            match target {
                store::Target::Web => p.edge.open(arg, win)?,
                store::Target::Native(cmd, title, android) => {
                    let cancel = Arc::new(AtomicBool::new(false));
                    p.starting = Some(cancel.clone());
                    p.app = arg.into();
                    let _ = eval(&format!("window.storeUI.loading({})", json!(title)));
                    drop(p);
                    // Let Home cancel a slow player launch and keep /state responsive.
                    let pending = native::Pending::wait(cmd, &title, &cancel);
                    p = core.player.lock().map_err(|_| "Restart krkor.")?;
                    if cancel.load(Ordering::Acquire) {
                        return Ok(());
                    }
                    p.starting = None;
                    let _ = eval("window.storeUI.loading(null)");
                    p.app = "home".into();
                    p.host = Some(pending?.attach(win, &title, android)?);
                }
            }
            p.app = arg.into();
            Ok(())
        }
        "open"
            if arg == "home"
                || arg == "airplay"
                || matches!(arg, "youtube" | "netflix" | "disney" | "prime" | "browser") =>
        {
            p.stop();
            home()?;
            if arg == "airplay" {
                p.air = Some(start_air(core)?);
                if let (Some(child), Ok(hwnd)) = (p.air.as_ref(), win.hwnd()) {
                    receiver::dock(child.id(), hwnd.0 as usize)
                }
                eval("window.krkor.airplay()")?;
            } else if arg != "home" {
                let _ = eval(&format!("window.krkor.launch({})", json!(arg)));
                let result = p.edge.open(arg, win);
                let _ = eval("window.krkor.launch('')");
                result?;
            }
            p.app = arg.into();
            Ok(())
        }
        "file" => {
            let id = body["id"]
                .as_str()
                .and_then(|i| i.parse::<usize>().ok())
                .ok_or("Select a file.")?;
            let list = media_list(&core.root);
            let (title, _) = list.get(id).ok_or("File unavailable.")?;
            p.stop();
            home()?;
            p.app = "local".into();
            eval(&format!(
                "window.krkor.playLocal('/media/{}',{})",
                id,
                json!(title)
            ))
        }
        "key" if p.air.is_some() && key == "back" => {
            p.stop();
            home()
        }
        _ if p.host.is_some() => p.host.as_mut().unwrap().input(&body),
        _ if p.edge.alive() => p.edge.action(&body),
        "key"
            if matches!(
                key,
                "up" | "down"
                    | "left"
                    | "right"
                    | "enter"
                    | "back"
                    | "play"
                    | "prev"
                    | "next"
                    | "fullscreen"
            ) =>
        {
            if p.air.is_some() {
                return Err("Control mirrored playback on your iPhone.".into());
            }
            if key == "back" {
                p.app = "home".into()
            }
            eval(&format!("window.krkor.key({})", json!(key)))
        }
        _ => Err("Open a streaming app to use the touchpad.".into()),
    }
}

fn run() -> Result<(), Fail> {
    let root = env::current_exe()?
        .parent()
        .ok_or("Missing app path.")?
        .to_path_buf();
    let root = if root.file_name().is_some_and(|f| f == "krkor-app")
        && root
            .parent()
            .and_then(|d| d.file_name())
            .is_some_and(|f| f == "runtime")
    {
        root.parent()
            .unwrap()
            .parent()
            .ok_or("Invalid portable folder.")?
            .to_path_buf()
    } else {
        root
    };
    let runtime = root.join("runtime");
    fs::create_dir_all(&runtime)?;
    fs::create_dir_all(root.join("Media"))?;
    let local = secret();
    let token = secret();
    let api = http::Servers::bind()?;

    let url = api.address.clone();
    let core = Arc::new(Core {
        player: Mutex::new(Player {
            edge: Embedded::new(runtime.join("Browser")),
            starting: None,
            host: None,
            air: None,
            app: "home".into(),
            message: String::new(),
        }),
        pin: format!("{:06}", rand::rngs::OsRng.gen_range(0..1000000)),
        airpin: rand::rngs::OsRng.gen_range(1000..10000).to_string(),
        paired: AtomicBool::new(false),
        failures: Mutex::new(Vec::new()),
        shutdown: power::Countdown::default(),
        qr: http::qr(&format!("{url}/#token={token}")),
        token,
        local,
        library: Mutex::new(store::Library::load(&root)),
        root,
        phone: url,
    });
    let state = core.clone();
    let app=tauri::Builder::default()
        .setup(move |app| {
            let base=format!("http://127.0.0.1:{}/",api.port);
            let url=WebviewUrl::External(format!("{base}start/{}",state.local).parse()?);
            let window=WebviewWindowBuilder::new(app,"main",url)
                .initialization_script(browser::toolbar()).title("krkor").inner_size(1280.,760.).min_inner_size(860.,540.).center()
                .data_directory(runtime.join("WebView"))
                .additional_browser_args("--autoplay-policy=no-user-gesture-required --disable-features=msWebOOUI,msPdfOOUI")
                .on_navigation(move |url|url.as_str().starts_with(&base) || url.as_str()=="about:blank")
                .build()?;
            let _=window.set_cursor_visible(false);
            if let Some(frame)=window.get_window("main"){let h=frame.clone();frame.on_window_event(move|e|{if matches!(e,tauri::WindowEvent::Resized(_)|tauri::WindowEvent::ScaleFactorChanged{..}){browser::resize(&h);native::resize()}});}
power::watch(state.clone(),window.clone());
            api.serve(state,window);
            unsafe { SetThreadExecutionState(ES_CONTINUOUS|ES_SYSTEM_REQUIRED|ES_DISPLAY_REQUIRED); }
            Ok(())
        })
        .build(tauri::generate_context!())?;
    app.run(move |_app, event| {
        if let tauri::RunEvent::Exit = event {
            core.shutdown.cancel();
            if let Ok(mut p) = core.player.try_lock() {
                p.stop()
            }
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
        }
    });
    Ok(())
}
fn main() {
    if let Err(err) = run() {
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
