//! Command dispatch for authenticated POST requests.
use super::protocol::{error, json_body, reply};

use crate::{action, Core};
use serde_json::{json, Value};
use tauri::WebviewWindow;
use tiny_http::Request;

pub(super) fn handle(mut req: Request, c: &Core, win: &WebviewWindow, desktop: bool) {
    let Some(body) = json_body(&mut req) else {
        return error(req, 400, "Invalid command.");
    };
    let command = body["action"].as_str().unwrap_or_default();
    if matches!(
        command,
        "catalog" | "install" | "remove" | "android-on" | "android-off"
    ) {
        return library(req, c, desktop, command, &body);
    }
    if desktop && body["action"] == "info" {
        let info = c.player.lock().unwrap().edge.info();
        return reply(req, 200, info);
    }
    match action(c, win, body, desktop) {
        Ok(()) => reply(req, 200, json!({"ok":true})),
        Err(e) => error(req, 400, &e),
    }
}

fn library(req: Request, c: &Core, desktop: bool, command: &str, body: &Value) {
    if command.starts_with("android-") {
        if !desktop {
            return error(req, 403, "Manage the emulator on the PC.");
        }
        let device = if command == "android-on" {
            match crate::store::connect(&c.root) {
                Ok(device) => device,
                Err(e) => return error(req, 400, &e),
            }
        } else {
            crate::store::Android::default()
        };
        let mut player = c.player.lock().unwrap();
        if player.app.starts_with("android.") || player.host.as_ref().is_some_and(|h| h.android()) {
            player.stop();
        }
        c.library.lock().unwrap().set_android(device);
    }
    let mut lib = c.library.lock().unwrap();
    if matches!(command, "install" | "remove") {
        if let Err(e) = lib.change(
            body["app"].as_str().unwrap_or_default(),
            command == "install",
        ) {
            return error(req, 400, &e);
        }
    }
    reply(req, 200, lib.catalog(desktop))
}
