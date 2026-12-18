//! Shared command dispatcher for authenticated TV and phone requests.
use crate::{media_list, native, player::Player, receiver, store, Cmd, Core};
use serde_json::{json, Value};
use std::{
    process::Command,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, MutexGuard,
    },
};
use tauri::WebviewWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetShellWindow, PostMessageW};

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

fn home(win: &WebviewWindow) -> Cmd {
    let _ = win.unminimize();
    let _ = win.set_focus();
    win.eval("window.krkor.home()").map_err(|e| e.to_string())
}

fn lock_player(core: &Core) -> Result<MutexGuard<'_, Player>, String> {
    core.player.lock().map_err(|_| "Restart krkor.".into())
}

fn launch_native(
    core: &Core,
    win: &WebviewWindow,
    mut player: MutexGuard<'_, Player>,
    id: &str,
    cmd: Command,
    title: String,
    android: bool,
) -> Cmd {
    let cancel = Arc::new(AtomicBool::new(false));
    player.starting = Some(cancel.clone());
    player.app = id.into();
    let _ = win.eval(format!("window.storeUI.loading({})", json!(title)));
    // Never hold the player lock while waiting for a window. Home can cancel
    // this launch, and a canceled result must never replace the newer player.
    drop(player);
    let pending = native::Pending::wait(cmd, &title, &cancel);
    let mut player = lock_player(core)?;
    if cancel.load(Ordering::Acquire) {
        return Ok(());
    }
    player.starting = None;
    let _ = win.eval("window.storeUI.loading(null)");
    player.app = "home".into();
    player.host = Some(pending?.attach(win, &title, android)?);
    player.app = id.into();
    Ok(())
}

fn open(core: &Core, win: &WebviewWindow, mut player: MutexGuard<'_, Player>, id: &str) -> Cmd {
    // Resolve before stopping the current app so a rejected ID leaves it playing.
    let built_in = matches!(
        id,
        "home" | "airplay" | "youtube" | "netflix" | "disney" | "prime" | "browser"
    );
    let target = if built_in {
        None
    } else {
        Some(
            core.library
                .lock()
                .map_err(|_| "Library unavailable.")?
                .resolve(id)?,
        )
    };
    player.stop();
    home(win)?;
    match target {
        Some(store::Target::Native(cmd, title, android)) => {
            return launch_native(core, win, player, id, cmd, title, android)
        }
        Some(store::Target::Web) => player.edge.open(id, win)?,
        None if id == "airplay" => {
            player.air = Some(receiver::start(core)?);
            if let (Some(child), Ok(hwnd)) = (player.air.as_ref(), win.hwnd()) {
                receiver::dock(child.id(), hwnd.0 as usize);
            }
            win.eval("window.krkor.airplay()")
                .map_err(|e| e.to_string())?;
        }
        None if id == "home" => {}
        None => {
            let _ = win.eval(format!("window.krkor.launch({})", json!(id)));
            let result = player.edge.open(id, win);
            let _ = win.eval("window.krkor.launch('')");
            result?;
        }
    }
    player.app = id.into();
    Ok(())
}

pub(crate) fn action(core: &Core, win: &WebviewWindow, body: Value, desktop: bool) -> Cmd {
    let kind = body["action"].as_str().unwrap_or("");
    let arg = body["app"].as_str().unwrap_or("");
    let key = body["key"].as_str().unwrap_or("");
    let eval = |s: &str| win.eval(s).map_err(|e| e.to_string());
    if kind == "cancelShutdown" {
        core.shutdown.cancel();
        return eval("window.krkor.shutdown(0)");
    }
    if kind == "shutdown" && !desktop && body["confirm"] == "SHUT DOWN PC" {
        if core.shutdown.seconds() > 0 {
            return Err("Already scheduled.".into());
        }
        let mut p = lock_player(core)?;
        p.stop();
        home(win)?;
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
    let mut p = lock_player(core)?;
    p.update();
    match kind {
        "open" => open(core, win, p, arg),
        "file" => {
            let id = body["id"]
                .as_str()
                .and_then(|i| i.parse::<usize>().ok())
                .ok_or("Select a file.")?;
            let list = media_list(&core.root);
            let (title, _) = list.get(id).ok_or("File unavailable.")?;
            p.stop();
            home(win)?;
            p.app = "local".into();
            eval(&format!(
                "window.krkor.playLocal('/media/{}',{})",
                id,
                json!(title)
            ))
        }
        "key" if p.air.is_some() && key == "back" => {
            p.stop();
            home(win)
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
