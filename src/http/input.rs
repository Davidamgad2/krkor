//! The touchpad WebSocket authenticates during the upgrade and accepts only
//! pointer, scroll and click events.
use super::protocol::{error, h, header};

use crate::Core;
use serde_json::Value;
use std::{sync::Arc, thread};
use tiny_http::{Request, Response};

pub(super) fn upgrade(req: Request, c: &Arc<Core>) {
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
