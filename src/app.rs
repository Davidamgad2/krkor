//! Local session initialization, portable path resolution and Tauri lifecycle.
use crate::{browser, http, native, player::Player, power, store, Fail};
use rand::{Rng, RngCore};
use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::{atomic::AtomicBool, Arc, Mutex},
    time::Instant,
};
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows_sys::Win32::System::Power::{
    SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
};

pub(crate) fn secret() -> String {
    let mut raw = [0; 24];
    rand::rngs::OsRng.fill_bytes(&mut raw);
    raw.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) struct Core {
    pub(crate) library: Mutex<store::Library>,
    pub(crate) root: PathBuf,
    pub(crate) player: Mutex<Player>,
    pub(crate) pin: String,
    pub(crate) airpin: String,
    pub(crate) token: String,
    pub(crate) local: String,
    pub(crate) paired: AtomicBool,
    pub(crate) failures: Mutex<Vec<Instant>>,
    pub(crate) phone: String,
    pub(crate) qr: String,
    pub(crate) shutdown: power::Countdown,
}

impl Core {
    fn new(root: PathBuf, url: String) -> Self {
        let local = secret();
        let token = secret();
        let player = Mutex::new(Player::new(&root.join("runtime")));
        Self {
            player,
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
        }
    }
}

// The portable launcher runs runtime/krkor-app/krkor.exe. Media and state
// belong beside the portable executable, even when its working directory differs.
fn project_root(executable: &Path) -> Result<PathBuf, Fail> {
    let dir = executable.parent().ok_or("Missing app path.")?;
    if dir.ends_with(Path::new("runtime").join("krkor-app")) {
        let root = dir
            .parent()
            .and_then(Path::parent)
            .ok_or("Invalid portable folder.")?;
        return Ok(root.to_path_buf());
    }
    Ok(dir.to_path_buf())
}

pub(crate) fn run() -> Result<(), Fail> {
    let root = match crate::package_data::local_state()? {
        Some(state) => state,
        None => project_root(&env::current_exe()?)?,
    };
    let runtime = root.join("runtime");
    fs::create_dir_all(&runtime)?;
    fs::create_dir_all(root.join("Media"))?;
    let api = http::Servers::bind()?;
    let core = Arc::new(Core::new(root, api.address.clone()));
    let state = core.clone();
    let app = tauri::Builder::default()
        .setup(move |app| {
            let window = create_window(app, &state, api.port, &runtime)?;
            observe_size(&window);
            power::watch(state.clone(), window.clone());
            api.serve(state, window);
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED);
            }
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

fn create_window(
    app: &tauri::App,
    state: &Core,
    port: u16,
    runtime: &Path,
) -> Result<WebviewWindow, Fail> {
    const WEBVIEW_ARGS: &str =
        "--autoplay-policy=no-user-gesture-required --disable-features=msWebOOUI,msPdfOOUI";
    let base = format!("http://127.0.0.1:{port}/");
    let url = WebviewUrl::External(format!("{base}start/{}", state.local).parse()?);
    let window = WebviewWindowBuilder::new(app, "main", url)
        .initialization_script(browser::toolbar())
        .title(crate::NAME)
        .inner_size(1280., 760.)
        .min_inner_size(860., 540.)
        .center()
        .data_directory(runtime.join("WebView"))
        .additional_browser_args(WEBVIEW_ARGS)
        .on_navigation(move |url| url.as_str().starts_with(&base) || url.as_str() == "about:blank")
        .build()?;
    let _ = window.set_cursor_visible(false);
    Ok(window)
}

fn observe_size(window: &WebviewWindow) {
    if let Some(frame) = window.get_window("main") {
        let host = frame.clone();
        frame.on_window_event(move |event| {
            if matches!(
                event,
                tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. }
            ) {
                browser::resize(&host);
                native::resize();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::project_root;
    use std::path::Path;
    #[test]
    fn resolves_portable_and_regular_executable_roots() {
        let root = Path::new("krkor");
        assert_eq!(
            project_root(&root.join("runtime/krkor-app/krkor.exe")).unwrap(),
            root
        );
        for dir in [
            root.to_owned(),
            root.join("runtime"),
            root.join("tools/krkor-app"),
        ] {
            assert_eq!(project_root(&dir.join("krkor.exe")).unwrap(), dir);
        }
    }
}
