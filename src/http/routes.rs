//! Keep local TV cookie authentication separate from phone pairing and bearer tokens.
use super::protocol::{error, h, header, json_body, reply, send};

use super::{commands, input, media};
use crate::{media_list, ui, Core, NAME};
use serde_json::json;
use std::{
    sync::{atomic::Ordering, Arc},
    time::{Duration, Instant},
};
use tauri::WebviewWindow;
use tiny_http::{Method, Request};

pub(super) fn handle(req: Request, c: &Arc<Core>, win: &WebviewWindow, desktop: bool) {
    let path = req.url().split('?').next().unwrap_or("").to_string();
    if desktop {
        tv(req, &path, c, win)
    } else {
        phone(req, &path, c, win)
    }
}

fn tv(req: Request, path: &str, c: &Core, win: &WebviewWindow) {
    let get = req.method() == &Method::Get;
    let post = req.method() == &Method::Post;
    if get && path == format!("/start/{}", c.local) {
        return send(
            req,
            200,
            "text/html; charset=utf-8",
            ui::tv(),
            Some(h(
                "Set-Cookie",
                &format!(
                    "krkor_{}={}; HttpOnly; SameSite=Strict; Path=/",
                    &c.local[..8],
                    c.local
                ),
            )),
        );
    }
    let expected = format!("krkor_{}={}", &c.local[..8], c.local);
    if !header(&req, "Cookie")
        .split(';')
        .any(|s| s.trim() == expected)
    {
        return error(req, 403, "Local only.");
    }
    if get && path == "/tv-config" {
        return reply(
            req,
            200,
            json!({
            "qr":if c.phone.is_empty(){""}else{&c.qr},
            "pin":c.pin,
            "airpin":c.airpin,
            "url":c.phone,
            "paired":c.paired.load(Ordering::Relaxed),
            "name":NAME, "airplay":true,
            }),
        );
    }
    if get || req.method() == &Method::Head {
        if let Some(id) = path.strip_prefix("/media/") {
            return media::serve(req, c, id);
        }
    }
    if !post || path != "/tv-action" {
        return error(req, 404, "Unavailable.");
    }
    commands::handle(req, c, win, true)
}

fn phone(req: Request, path: &str, c: &Arc<Core>, win: &WebviewWindow) {
    let get = req.method() == &Method::Get;
    let post = req.method() == &Method::Post;
    if get && path == "/pad" {
        return input::upgrade(req, c);
    }
    if get && path == "/" {
        return send(req, 200, "text/html; charset=utf-8", ui::remote(), None);
    }
    if post && path == "/pair" {
        return pair(req, c);
    }
    if header(&req, "Authorization") != format!("Bearer {}", c.token) {
        return error(req, 401, "Scan the new QR code.");
    }
    c.paired.store(true, Ordering::Relaxed);
    if get && path == "/state" {
        return phone_state(req, c);
    }
    if !post || path != "/action" {
        return error(req, 404, "Unavailable.");
    }
    commands::handle(req, c, win, false)
}

fn pair(mut req: Request, c: &Core) {
    let Some(body) = json_body(&mut req) else {
        return error(req, 400, "Invalid request.");
    };
    let mut tries = c.failures.lock().unwrap();
    tries.retain(|t| t.elapsed() < Duration::from_secs(60));
    if tries.len() >= 6 {
        return error(req, 429, "Wait a minute or scan the QR code.");
    }
    if body["pin"].as_str() != Some(c.pin.as_str()) {
        tries.push(Instant::now());
        return error(req, 401, "Check the PIN on the TV.");
    }
    tries.clear();
    c.paired.store(true, Ordering::Relaxed);
    reply(req, 200, json!({"token":c.token}))
}

fn phone_state(req: Request, c: &Core) {
    let (app, message) = {
        let mut p = c.player.lock().unwrap();
        p.update();
        (p.app.clone(), p.message.clone())
    };
    let files: Vec<_> = media_list(&c.root)
        .iter()
        .enumerate()
        .map(|(i, (t, _))| json!({"id":i.to_string(),"title":t}))
        .collect();
    reply(
        req,
        200,
        json!({
        "app":app,
        "appTitle":c.library.lock().unwrap().title(&app),
        "message":message,
        "airplay":true,
        "name":NAME,
        "connected":true,
        "files":files,
        "shutdown":c.shutdown.seconds(),
        }),
    )
}
