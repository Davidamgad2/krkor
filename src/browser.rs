//! The content view is a child of the existing TV window. No browser executable,
//! debugging socket or other top-level browser window is started.
use super::*;
use std::{
    collections::HashSet,
    sync::{atomic::AtomicUsize, OnceLock},
};
use tauri::webview::NewWindowResponse;
use tauri::{Manager, PhysicalPosition, PhysicalSize, Webview, WebviewBuilder};
use url::Url;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
};
use webview2_com::{
    CallDevToolsProtocolMethodCompletedHandler, CoTaskMemPWSTR, WebResourceRequestedEventHandler,
};
use windows::core::{w, HSTRING, PWSTR};

const HEIGHT: f64 = 56.;
static LIST: OnceLock<HashSet<&'static str>> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(true);
static BLOCKED: AtomicUsize = AtomicUsize::new(0);
static EXPANDED: AtomicBool = AtomicBool::new(false);
static TV_MODE: AtomicBool = AtomicBool::new(false);
static RESTORE_WINDOW: AtomicBool = AtomicBool::new(false);
static WIDTH: AtomicUsize = AtomicUsize::new(1280);
static VIEW_HEIGHT: AtomicUsize = AtomicUsize::new(720);
fn blocked(host: &str) -> bool {
    let domains = LIST.get_or_init(|| {
        include_str!("../filters/light.txt")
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
fn safe(url: &Url) -> bool {
    if url.as_str() == "about:blank" {
        return true;
    }
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    match url.host() {
        Some(url::Host::Ipv4(ip)) => {
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.is_multicast())
        }
        Some(url::Host::Ipv6(ip)) => {
            !(ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_unique_local()
                || ip.is_unicast_link_local()
                || ip.to_ipv4().is_some())
        }
        Some(url::Host::Domain(d)) => {
            d.contains('.')
                && !d.ends_with(".local")
                && !d.ends_with(".localhost")
                && !d.ends_with(".internal")
        }
        _ => false,
    }
}
fn destination(raw: &str) -> Result<Url, String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 2000 {
        return Err("Enter an address or a search.".into());
    }
    let url = if raw.contains("://") {
        Url::parse(raw)
    } else if raw.contains('.') && !raw.contains(char::is_whitespace) {
        Url::parse(&format!("https://{raw}"))
    } else {
        Url::parse_with_params("https://search.brave.com/search", &[("q", raw)])
    };
    url.ok()
        .filter(|u| safe(u) && u.scheme() != "about")
        .ok_or("Use a public web address.".into())
}
fn attach_filter(view: &Webview) -> Cmd {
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
                if !ENABLED.load(Ordering::Relaxed) {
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
fn protocol(core: &ICoreWebView2, name: &str, params: Value) {
    unsafe {
        let done = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
        let _ = core.CallDevToolsProtocolMethod(
            &HSTRING::from(name),
            &HSTRING::from(params.to_string()),
            &done,
        );
    }
}
fn send<F: FnOnce(ICoreWebView2) + Send + 'static>(view: &Webview, action: F) -> Cmd {
    view.with_webview(move |p| unsafe {
        if let Ok(c) = p.controller().CoreWebView2() {
            action(c)
        }
    })
    .map_err(|e| e.to_string())
}
fn offset(factor: f64) -> u32 {
    if EXPANDED.load(Ordering::Relaxed) {
        0
    } else {
        (HEIGHT * factor).round() as u32
    }
}
pub fn resize(window: &tauri::Window) {
    if let (Some(v), Ok(s), Ok(f)) = (
        window.get_webview("content"),
        window.inner_size(),
        window.scale_factor(),
    ) {
        let top = offset(f);
        WIDTH.store((s.width as f64 / f).round() as usize, Ordering::Relaxed);
        VIEW_HEIGHT.store(
            (s.height.saturating_sub(top) as f64 / f).round() as usize,
            Ordering::Relaxed,
        );
        if s.width > 0 && s.height > top {
            let _ = v.set_bounds(tauri::Rect {
                position: PhysicalPosition::new(0, top as i32).into(),
                size: PhysicalSize::new(s.width, s.height - top).into(),
            });
        }
    }
}
pub fn toolbar() -> &'static str {
    include_str!("toolbar.js")
}
pub struct Embedded {
    owner: usize,
    view: Option<Webview>,
    dir: PathBuf,
    x: f64,
    y: f64,
}
impl Embedded {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            owner: 0,
            view: None,
            dir,
            x: 300.,
            y: 240.,
        }
    }
    pub fn alive(&self) -> bool {
        self.view.is_some()
    }
    pub fn close(&mut self) {
        if let Some(view) = self.view.take() {
            let _ = view.window().run_on_main_thread(crate::pointer::clear);
            if RESTORE_WINDOW.swap(false, Ordering::Relaxed) {
                let _ = view.window().set_fullscreen(false);
            }
            TV_MODE.store(false, Ordering::Relaxed);
            if let Some(tv) = view.get_webview("main") {
                let _ = tv.eval("window.krkorBar?.hide()");
            }
            let _ = view.close();
        }
        EXPANDED.store(false, Ordering::Relaxed);
    }
    pub fn open(&mut self, app: &str, tv: &WebviewWindow) -> Cmd {
        let url = match app {
            "youtube" => "https://www.youtube.com/",
            "netflix" => "https://www.netflix.com/",
            "prime" => "https://www.primevideo.com/",
            "disney" => "https://www.disneyplus.com/",
            "browser" => "https://search.brave.com/",
            _ => crate::store::web(app).ok_or("Unknown app.")?,
        };
        let window = tv.get_window("main").ok_or("Missing TV window.")?;
        self.owner = window.hwnd().map_err(|e| e.to_string())?.0 as usize;
        let _ = blocked("example.org");
        ENABLED.store(true, Ordering::Relaxed);
        BLOCKED.store(0, Ordering::Relaxed);
        EXPANDED.store(false, Ordering::Relaxed);
        let extra = crate::store::web(app).is_some();
        let is_site = app != "browser" && !extra;
        TV_MODE.store(is_site, Ordering::Relaxed);
        EXPANDED.store(is_site, Ordering::Relaxed);
        let host = window.clone();
        let mut builder = WebviewBuilder::new(
            "content",
            WebviewUrl::External("about:blank".parse().unwrap()),
        )
        .data_directory(self.dir.clone())
        .disable_drag_drop_handler()
        .additional_browser_args(
            "--autoplay-policy=no-user-gesture-required --disable-features=msWebOOUI,msPdfOOUI",
        )
        .on_download(|_, _| false)
        .on_navigation(move |u| {
            if u.as_str()=="https://krkor.invalid/home" {
                if let Some(tv)=host.get_webview("main"){let _=tv.eval(r#"void fetch('/tv-action',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({action:'open',app:'home'})})"#);}
                return false
            }
            if u.as_str() == "https://krkor.invalid/toolbar" && !is_site {
                EXPANDED.store(false, Ordering::Relaxed);
                let w = host.clone();
                thread::spawn(move || resize(&w));
                return false;
            }
            safe(u)
        })
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .initialization_script_for_all_frames(include_str!("page.js"));
        if extra {
            builder = builder.initialization_script(include_str!("focus.js"));
        }
        if app == "youtube" {
            builder = builder.initialization_script(concat!(
                include_str!("youtube.js"),
                "\n",
                include_str!("yt-grid.js")
            ));
        }
        if is_site {
            builder = builder
                .initialization_script(format!(
                    "window.krkorService={};\n{}",
                    json!(app),
                    include_str!("tv-mode.js")
                ))
                .initialization_script(include_str!("focus.js"));
        }
        let top = offset(window.scale_factor().unwrap_or(1.));
        let size = window.inner_size().map_err(|e| e.to_string())?;
        let view = window
            .add_child(
                builder,
                PhysicalPosition::new(0, top as i32),
                PhysicalSize::new(size.width, size.height.saturating_sub(top).max(10)),
            )
            .map_err(|e| format!("Cannot open the embedded browser. {e}"))?;
        if let Err(e) = attach_filter(&view) {
            let _ = view.close();
            return Err(e);
        }
        self.view = Some(view.clone());
        if is_site {
            if !window.is_fullscreen().unwrap_or(false) && window.set_fullscreen(true).is_ok() {
                RESTORE_WINDOW.store(true, Ordering::Relaxed);
            }
        } else {
            tv.eval(format!(
                "window.krkorBar.show({},{})",
                json!(app),
                json!(crate::store::title(app))
            ))
            .map_err(|e| e.to_string())?;
        }
        resize(&window);
        view.navigate(Url::parse(url).unwrap())
            .map_err(|e| e.to_string())?;
        let _ = view.set_focus();
        Ok(())
    }
    pub fn info(&self) -> Value {
        let url = self
            .view
            .as_ref()
            .and_then(|w| w.url().ok())
            .map(|mut u| {
                u.set_fragment(None);
                u.set_query(None);
                u.to_string()
            })
            .unwrap_or_default();
        json!({"url":url,"blocked":BLOCKED.load(Ordering::Relaxed),"shield":ENABLED.load(Ordering::Relaxed)})
    }
    pub fn action(&mut self, b: &Value) -> Cmd {
        let view = self.view.as_ref().ok_or("Open an app first.")?;
        let kind = b["action"].as_str().unwrap_or("");
        let key = b["key"].as_str().unwrap_or("");
        let eval = |s: &str| view.eval(s).map_err(|e| e.to_string());
        match kind {
            "navigate" => {
                view.navigate(destination(b["text"].as_str().unwrap_or(""))?)
                    .map_err(|e| e.to_string())?;
                let _ = view.set_focus();
                Ok(())
            }
            "text" => {
                let t = b["text"]
                    .as_str()
                    .filter(|s| s.chars().count() <= 300)
                    .ok_or("Shorten the text.")?
                    .to_owned();
                if TV_MODE.load(Ordering::Relaxed) {
                    if view.url().ok().is_some_and(|u| {
                        u.host_str() == Some("www.youtube.com")
                            && matches!(u.path(), "/" | "/results")
                    }) {
                        return eval(&format!("window.krkorTVText?.({})", json!(t)));
                    }
                    eval("window.krkorTVText?.()")?;
                }
                send(view, move |core| {
                    protocol(&core, "Input.insertText", json!({"text":t}))
                })
            }
            "pointer" | "click" | "scroll" => {
                let bound = |s: &str| b[s].as_f64().unwrap_or(0.).clamp(-330., 330.);
                let factor = 1.0;
                let size = PhysicalSize::new(
                    WIDTH.load(Ordering::Relaxed),
                    VIEW_HEIGHT.load(Ordering::Relaxed),
                );
                if kind == "pointer" {
                    self.x = (self.x + bound("dx") * 1.45)
                        .clamp(1., (size.width as f64 / factor - 2.).max(1.));
                    self.y = (self.y + bound("dy") * 1.45)
                        .clamp(1., (size.height as f64 / factor - 2.).max(1.));
                }
                let (x, y, dy) = (self.x, self.y, bound("dy"));
                let click = kind == "click";
                let scroll = kind == "scroll";
                if click {
                    let _ = view.set_focus();
                }
                let owner = self.owner;
                send(view, move |core| {
                    crate::pointer::show(
                        owner,
                        x,
                        y,
                        WIDTH.load(Ordering::Relaxed),
                        VIEW_HEIGHT.load(Ordering::Relaxed),
                    );
                    let mouse = |args| protocol(&core, "Input.dispatchMouseEvent", args);
                    if click {
                        mouse(json!({"type":"mouseMoved","x":x,"y":y}));
                        for ty in ["mousePressed", "mouseReleased"] {
                            mouse(json!({"type":ty,"x":x,"y":y,"button":"left","clickCount":1}));
                        }
                    } else if scroll {
                        mouse(json!({"type":"mouseWheel","x":x,"y":y,"deltaX":0,"deltaY":dy}))
                    } else {
                        mouse(json!({"type":"mouseMoved","x":x,"y":y}))
                    }
                })
            }
            "key" => match key {
                "shield" => {
                    ENABLED.fetch_xor(true, Ordering::Relaxed);
                    view.reload().map_err(|e| e.to_string())
                }
                "reload" => view.reload().map_err(|e| e.to_string()),
                "quality" => eval("window.krkorYT?.quality()"),
                "back" if TV_MODE.load(Ordering::Relaxed) => {
                    eval("window.krkorYT ? window.krkorYT.back() : window.krkorTVBack?.()")
                }
                "back" | "forward" => {
                    let fwd = key == "forward";
                    send(view, move |c| unsafe {
                        if fwd {
                            let _ = c.GoForward();
                        } else {
                            let _ = c.GoBack();
                        }
                    })
                }
                "fullscreen" if TV_MODE.load(Ordering::Relaxed) => eval("window.krkorTVExpand?.()"),
                "fullscreen" => {
                    EXPANDED.fetch_xor(true, Ordering::Relaxed);
                    resize(&view.window());
                    Ok(())
                }
                "play" | "prev" | "next" => eval(&format!("window.krkorPlay?.({})", json!(key))),
                "up" | "down" | "left" | "right" | "enter" => {
                    let (key, code) = match key {
                        "up" => ("ArrowUp", 38),
                        "down" => ("ArrowDown", 40),
                        "left" => ("ArrowLeft", 37),
                        "right" => ("ArrowRight", 39),
                        _ => ("Enter", 13),
                    };
                    let _ = view.set_focus();
                    send(view, move |c| {
                        for t in ["keyDown", "keyUp"] {
                            protocol(
                                &c,
                                "Input.dispatchKeyEvent",
                                json!({"type":t,"key":key,"code":key,"windowsVirtualKeyCode":code,"nativeVirtualKeyCode":code}),
                            )
                        }
                    })
                }
                _ => Err("Unsupported button.".into()),
            },
            _ => Err("Unknown browser action.".into()),
        }
    }
}

#[test]
fn host_rules() {
    assert!(blocked("ads.doubleclick.net"));
    assert!(!blocked("notdoubleclick.net"));
    assert!(destination("https://127.0.0.1/").is_err());
    assert!(destination("file:///x").is_err());
    assert_eq!(
        destination("test search").unwrap().host_str(),
        Some("search.brave.com")
    );
    assert!(LIST.get().unwrap().len() > 60_000);
}
