use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use qrcode::{render::svg, QrCode};
use std::{
    io::{Read, Seek, SeekFrom},
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};
use tiny_http::{Header, Method, Request, Response, Server};

pub struct Servers {
    local: Server,
    phone: Option<(Server, Ipv4Addr, Ipv4Addr)>,
    pub address: String,
    pub port: u16,
}
fn network() -> Option<(Ipv4Addr, Ipv4Addr)> {
    let mut list = Vec::new();
    for dev in if_addrs::get_if_addrs().ok()? {
        let name = dev.name.to_lowercase();
        if [
            "vethernet",
            "hyper-v",
            "wsl",
            "loopback",
            "virtualbox",
            "vpn",
            "vmware",
            "tailscale",
            "wireguard",
        ]
        .iter()
        .any(|n| name.contains(n))
        {
            continue;
        }
        if let if_addrs::IfAddr::V4(addr) = dev.addr {
            if addr.ip.is_private() {
                let wifi =
                    name.contains("wi-fi") || name.contains("wireless") || name.contains("wlan");
                list.push((!wifi, addr.ip, addr.netmask));
            }
        }
    }
    list.sort();
    list.first().map(|(_, ip, mask)| (*ip, *mask))
}
pub fn qr(link: &str) -> String {
    let raw = QrCode::new(link.as_bytes())
        .expect("Short QR link")
        .render::<svg::Color>()
        .min_dimensions(480, 480)
        .build();
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(raw))
}
impl Servers {
    pub fn bind() -> Result<Self, Fail> {
        let local = Server::http(("127.0.0.1", 0)).map_err(|e| e.to_string())?;
        let port = local.server_addr().to_ip().unwrap().port();
        let phone = network().and_then(|(ip, mask)| {
            let server = Server::http((ip, 8787))
                .or_else(|_| Server::http((ip, 0)))
                .ok()?;
            Some((server, ip, mask))
        });
        let address = phone
            .as_ref()
            .map(|(s, _, _)| format!("http://{}", s.server_addr()))
            .unwrap_or_default();
        Ok(Self {
            local,
            phone,
            port,
            address,
        })
    }
    pub fn serve(self, core: Arc<Core>, win: WebviewWindow) {
        for (server, net) in
            std::iter::once((self.local, None)).chain(self.phone.map(|(s, i, m)| (s, Some((i, m)))))
        {
            let server = Arc::new(server);
            for _ in 0..4 {
                let (s, core, w) = (server.clone(), core.clone(), win.clone());
                thread::spawn(move || {
                    for req in s.incoming_requests() {
                        let allowed = match (net, req.remote_addr()) {
                            (Some((ip, mask)), Some(SocketAddr::V4(src))) => {
                                (u32::from(*src.ip()) & u32::from(mask))
                                    == (u32::from(ip) & u32::from(mask))
                            }
                            (None, Some(addr)) => addr.ip().is_loopback(),
                            _ => false,
                        };
                        let host = s.server_addr().to_string();
                        if !allowed
                            || header(&req, "Host") != host
                            || (!header(&req, "Origin").is_empty()
                                && header(&req, "Origin") != format!("http://{host}"))
                        {
                            error(req, 403, "Use the address on the TV.");
                            continue;
                        }
                        handle(req, &core, &w, net.is_none());
                    }
                });
            }
        }
    }
}
fn header<'a>(req: &'a Request, name: &'static str) -> &'a str {
    req.headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str())
        .unwrap_or("")
}
fn h(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).unwrap()
}
fn send(req: Request, code: u16, mime: &str, body: &str, extra: Option<Header>) {
    let mut reply=Response::from_data(body.as_bytes().to_vec()).with_status_code(code)
        .with_header(h("Content-Type",mime))
        .with_header(h("Cache-Control","no-store"))
        .with_header(h("Referrer-Policy","no-referrer"))
        .with_header(h("X-Content-Type-Options","nosniff"))
        .with_header(h("X-Frame-Options","DENY"))
        .with_header(h("Content-Security-Policy","default-src 'self'; img-src 'self' data:; media-src 'self' blob:; style-src 'self' 'unsafe-inline'; script-src 'self' 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"));
    if let Some(head) = extra {
        reply.add_header(head)
    }
    let _ = req.respond(reply);
}
fn reply(req: Request, status: u16, value: Value) {
    send(
        req,
        status,
        "application/json; charset=utf-8",
        &value.to_string(),
        None,
    )
}
fn error(req: Request, status: u16, msg: &str) {
    reply(req, status, json!({"error":msg}))
}
fn json_body(req: &mut Request) -> Option<Value> {
    if !header(req, "Content-Type").starts_with("application/json")
        || req.body_length().unwrap_or(9000) > 8192
    {
        return None;
    }
    serde_json::from_reader(req.as_reader().take(8192)).ok()
}
fn input_socket(req: Request, c: &Arc<Core>) {
    use tungstenite::{
        handshake::derive_accept_key,
        protocol::{Role, WebSocketConfig},
        Message, WebSocket,
    };
    let auth = format!("key-{}", c.token);
    let key = header(&req, "Sec-WebSocket-Key");
    let protocols = header(&req, "Sec-WebSocket-Protocol");
    if !header(&req, "Upgrade").eq_ignore_ascii_case("websocket")
        || header(&req, "Sec-WebSocket-Version") != "13"
        || header(&req, "Origin") != c.phone
        || key.len() != 24
        || !protocols.split(',').any(|s| s.trim() == auth)
        || !protocols.split(',').any(|s| s.trim() == "krkor-pad")
    {
        return error(req, 403, "Pair before using the touchpad.");
    }
    let response = Response::empty(101)
        .with_header(h(
            "Sec-WebSocket-Accept",
            &derive_accept_key(key.as_bytes()),
        ))
        .with_header(h("Sec-WebSocket-Protocol", "krkor-pad"));
    let stream = req.upgrade("websocket", response);
    let core = c.clone();
    thread::spawn(move || {
        let cfg = WebSocketConfig::default()
            .max_frame_size(Some(1200))
            .max_message_size(Some(1200))
            .write_buffer_size(0);
        let mut socket = WebSocket::from_raw_socket(stream, Role::Server, Some(cfg));
        while let Ok(msg) = socket.read() {
            match msg {
                Message::Text(text) if text == "ping" => {
                    if socket.send(Message::Text("pong".into())).is_err() {
                        break;
                    }
                }
                Message::Text(text) => {
                    let Ok(v) = serde_json::from_str::<Value>(&text) else {
                        break;
                    };
                    if !matches!(v["action"].as_str(), Some("pointer" | "click" | "scroll")) {
                        break;
                    }
                    if core.shutdown.seconds() > 0 {
                        continue;
                    }
                    let Ok(mut p) = core.player.lock() else { break };
                    if let Some(host) = p.host.as_mut() {
                        let _ = host.input(&v);
                    } else if p.edge.alive() {
                        let _ = p.edge.action(&v);
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
        let _ = socket.close(None);
    });
}
fn handle(mut req: Request, c: &Arc<Core>, win: &WebviewWindow, desktop: bool) {
    let path = req.url().split('?').next().unwrap_or("").to_string();
    let get = req.method() == &Method::Get;
    let post = req.method() == &Method::Post;
    if desktop {
        if get && path == format!("/start/{}", c.local) {
            return send(
                req,
                200,
                "text/html; charset=utf-8",
                &include_str!("../tv.html").replace(
                    "</body>",
                    concat!("<script>", include_str!("store-ui.js"), "</script></body>"),
                ),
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
                json!({"qr":if c.phone.is_empty(){""}else{&c.qr},"pin":c.pin,"airpin":c.airpin,"url":c.phone,"paired":c.paired.load(Ordering::Relaxed),"name":NAME,"airplay":true}),
            );
        }
        if (get || req.method() == &Method::Head) && path.starts_with("/media/") {
            return serve_media(req, c, &path[7..]);
        }
        if !post || path != "/tv-action" {
            return error(req, 404, "Unavailable.");
        }
    } else {
        if get && path == "/pad" {
            return input_socket(req, c);
        }
        if get && path == "/" {
            return send(
                req,
                200,
                "text/html; charset=utf-8",
                &include_str!("../remote.html").replace(
                    "</body>",
                    concat!("<script>", include_str!("store-ui.js"), "</script></body>"),
                ),
                None,
            );
        }
        if post && path == "/pair" {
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
            return reply(req, 200, json!({"token":c.token}));
        }
        if header(&req, "Authorization") != format!("Bearer {}", c.token) {
            return error(req, 401, "Scan the new QR code.");
        }
        c.paired.store(true, Ordering::Relaxed);
        if get && path == "/state" {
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
            return reply(
                req,
                200,
                json!({"app":app,"appTitle":c.library.lock().unwrap().title(&app),"message":message,"airplay":true,"name":NAME,"connected":true,"files":files,"shutdown":c.shutdown.seconds()}),
            );
        }
        if !post || path != "/action" {
            return error(req, 404, "Unavailable.");
        }
    }
    let Some(body) = json_body(&mut req) else {
        return error(req, 400, "Invalid command.");
    };
    let command = body["action"].as_str().unwrap_or_default();
    if matches!(
        command,
        "catalog" | "install" | "remove" | "android-on" | "android-off"
    ) {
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
            if player.app.starts_with("android.")
                || player.host.as_ref().is_some_and(|h| h.android())
            {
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
        return reply(req, 200, lib.catalog(desktop));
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
pub fn mime(path: &Path) -> Option<&'static str> {
    Some(match path.extension()?.to_str()?.to_lowercase().as_str() {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "ogg" | "oga" => "audio/ogg",
        "flac" => "audio/flac",
        "aac" => "audio/aac",
        "m4a" => "audio/mp4",
        _ => return None,
    })
}
fn parse_range(s: &str, n: u64) -> Option<(u64, u64)> {
    if n == 0 {
        return None;
    }
    if s.is_empty() {
        return Some((0, n - 1));
    }
    let (a, b) = s.strip_prefix("bytes=")?.split_once('-')?;
    if a.is_empty() {
        let count = b.parse::<u64>().ok()?;
        return (count > 0).then(|| (n.saturating_sub(count), n - 1));
    }
    let first = a.parse::<u64>().ok()?;
    let last = if b.is_empty() {
        n - 1
    } else {
        b.parse::<u64>().ok()?.min(n - 1)
    };
    (first <= last).then_some((first, last))
}
fn serve_media(req: Request, c: &Core, id: &str) {
    let list = media_list(&c.root);
    let Some((_, path)) = id.parse::<usize>().ok().and_then(|i| list.get(i)) else {
        return error(req, 404, "No such file.");
    };
    let Ok(mut file) = fs::File::open(path) else {
        return error(req, 404, "Not available.");
    };
    let n = file.metadata().map(|m| m.len()).unwrap_or(0);
    let range = header(&req, "Range");
    let Some((first, last)) = parse_range(range, n) else {
        return send(
            req,
            416,
            "text/plain",
            "",
            Some(h("Content-Range", &format!("bytes */{n}"))),
        );
    };
    if file.seek(SeekFrom::Start(first)).is_err() {
        return error(req, 500, "Cannot seek.");
    }
    let mut headers = vec![
        h("Content-Type", mime(path).unwrap()),
        h("Accept-Ranges", "bytes"),
        h("Cache-Control", "private, no-store"),
    ];
    if !range.is_empty() {
        headers.push(h("Content-Range", &format!("bytes {first}-{last}/{n}")))
    }
    let len = last - first + 1;
    let resp = Response::new(
        tiny_http::StatusCode(if range.is_empty() { 200 } else { 206 }),
        headers,
        file.take(len),
        Some(len as usize),
        None,
    );
    let _ = req.respond(resp);
}
#[test]
fn range_edges() {
    assert_eq!(parse_range("bytes=100-", 500), Some((100, 499)));
    assert_eq!(parse_range("bytes=-10", 500), Some((490, 499)));
    assert_eq!(parse_range("bytes=0-600", 500), Some((0, 499)));
    assert_eq!(parse_range("bytes=0-", 0), None);
    assert_eq!(parse_range("bytes=5-4", 10), None);
}
