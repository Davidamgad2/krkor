//! Serve byte ranges from the local media library to the authenticated TV.
use super::protocol::{error, h, header, send};

use crate::{media_list, Core};
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
use tiny_http::{Request, Response};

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

pub(super) fn serve(req: Request, c: &Core, id: &str) {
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
