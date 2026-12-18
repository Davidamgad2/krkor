//! WebView2 request filtering, per-page shield state and block counts.
use crate::Cmd;
use std::{
    collections::HashSet,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        OnceLock,
    },
};
use tauri::Webview;
use url::Url;
use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
use webview2_com::{CoTaskMemPWSTR, WebResourceRequestedEventHandler};
use windows::core::{w, PWSTR};

static LIST: OnceLock<HashSet<&'static str>> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(true);
static BLOCKED: AtomicUsize = AtomicUsize::new(0);

pub(super) fn reset() {
    ENABLED.store(true, Ordering::Relaxed);
    BLOCKED.store(0, Ordering::Relaxed);
}

pub(super) fn toggle() {
    ENABLED.fetch_xor(true, Ordering::Relaxed);
}

pub(super) fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub(super) fn count() -> usize {
    BLOCKED.load(Ordering::Relaxed)
}

pub(super) fn blocked(host: &str) -> bool {
    let domains = LIST.get_or_init(|| {
        include_str!("../../filters/light.txt")
            .lines()
            .filter_map(|s| s.trim().strip_prefix("||")?.strip_suffix('^'))
            .chain([
                "doubleclick.net",
                "googlesyndication.com",
                "adservice.google.com",
                "ads.example.invalid",
            ])
            .collect()
    });
    let mut name = host.trim_end_matches('.');
    loop {
        if domains.contains(name) {
            return true;
        }
        match name.split_once('.') {
            Some((_, parent)) => name = parent,
            None => return false,
        }
    }
}

pub(super) fn attach(view: &Webview) -> Cmd {
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    view.with_webview(move |platform| unsafe {
        let result = (|| -> windows::core::Result<()> {
            let env = platform.environment();
            let core = platform.controller().CoreWebView2()?;
            let settings = core.Settings()?;
            settings.SetIsStatusBarEnabled(false)?;
            settings.SetAreDefaultContextMenusEnabled(false)?;
            settings.SetAreDevToolsEnabled(false)?;
            core.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
            let handler = WebResourceRequestedEventHandler::create(Box::new(move |_, arg| {
                if !enabled() {
                    return Ok(());
                }
                if let Some(req) = arg {
                    let mut p = PWSTR::null();
                    req.Request()?.Uri(&mut p)?;
                    let addr = CoTaskMemPWSTR::from(p).to_string();
                    if addr.starts_with("http")
                        && Url::parse(&addr)
                            .ok()
                            .is_some_and(|u| u.host_str().is_some_and(blocked))
                    {
                        let resp = env.CreateWebResourceResponse(
                            None,
                            403,
                            w!("Blocked by krkor"),
                            w!("Cache-Control: no-store"),
                        )?;
                        req.SetResponse(&resp)?;
                        BLOCKED.fetch_add(1, Ordering::Relaxed);
                    }
                }
                Ok(())
            }));
            let mut token = 0;
            core.add_WebResourceRequested(&handler, &mut token)?;
            Ok(())
        })();
        let _ = tx.send(result.map_err(|e| e.to_string()));
    })
    .map_err(|e| e.to_string())?;
    rx.recv_timeout(std::time::Duration::from_secs(8))
        .map_err(|_| "Browser initialization timed out.")?
}

#[test]
fn matches_domains_at_label_boundaries() {
    assert!(blocked("ads.doubleclick.net"));
    assert!(!blocked("notdoubleclick.net"));
    assert!(LIST.get().unwrap().len() > 60_000);
}
