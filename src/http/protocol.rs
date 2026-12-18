//! Request parsing and response headers shared by both listeners.
use serde_json::{json, Value};
use std::io::Read;
use tiny_http::{Header, Request, Response};

pub(super) fn header<'a>(req: &'a Request, name: &'static str) -> &'a str {
    req.headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str())
        .unwrap_or("")
}

pub(super) fn h(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).unwrap()
}

pub(super) fn send(req: Request, code: u16, mime: &str, body: &str, extra: Option<Header>) {
    let mut reply = Response::from_data(body.as_bytes().to_vec())
        .with_status_code(code)
        .with_header(h("Content-Type", mime))
        .with_header(h("Cache-Control", "no-store"))
        .with_header(h("Referrer-Policy", "no-referrer"))
        .with_header(h("X-Content-Type-Options", "nosniff"))
        .with_header(h("X-Frame-Options", "DENY"))
        .with_header(h(
            "Content-Security-Policy",
            concat!(
                "default-src 'self'; ",
                "img-src 'self' data:; ",
                "media-src 'self' blob:; ",
                "style-src 'self' 'unsafe-inline'; ",
                "script-src 'self' 'unsafe-inline'; ",
                "frame-ancestors 'none'; ",
                "base-uri 'none'; ",
                "form-action 'none'",
            ),
        ));
    if let Some(head) = extra {
        reply.add_header(head)
    }
    let _ = req.respond(reply);
}

pub(super) fn reply(req: Request, status: u16, value: Value) {
    send(
        req,
        status,
        "application/json; charset=utf-8",
        &value.to_string(),
        None,
    )
}

pub(super) fn error(req: Request, status: u16, msg: &str) {
    reply(req, status, json!({"error":msg}))
}

pub(super) fn json_body(req: &mut Request) -> Option<Value> {
    if !header(req, "Content-Type").starts_with("application/json")
        || req.body_length().unwrap_or(9000) > 8192
    {
        return None;
    }
    serde_json::from_reader(req.as_reader().take(8192)).ok()
}
