//! LAN and loopback listeners. A request must pass the network, Host, and
//! Origin checks here before either set of routes can run.

mod commands;
mod input;
mod media;
mod protocol;
mod routes;

pub use media::mime;

use crate::{Core, Fail};
use base64::{engine::general_purpose::STANDARD, Engine};
use protocol::{error, header};
use qrcode::{render::svg, QrCode};
use std::{
    net::{Ipv4Addr, SocketAddr},
    sync::Arc,
    thread,
};
use tauri::WebviewWindow;
use tiny_http::Server;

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
                        routes::handle(req, &core, &w, net.is_none());
                    }
                });
            }
        }
    }
}
