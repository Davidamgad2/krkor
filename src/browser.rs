//! The content view is a child of the existing TV window. No browser executable,
//! debugging socket or other top-level browser window is started.

mod filter;
mod input;
mod layout;
mod navigation;

pub use layout::resize;

use crate::Cmd;
use filter::blocked;
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    thread,
};
use tauri::webview::NewWindowResponse;
use tauri::{
    Manager, PhysicalPosition, PhysicalSize, Webview, WebviewBuilder, WebviewUrl, WebviewWindow,
};
use url::Url;

static TV_MODE: AtomicBool = AtomicBool::new(false);
static RESTORE_WINDOW: AtomicBool = AtomicBool::new(false);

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
        layout::set_expanded(false);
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
        filter::reset();
        layout::set_expanded(false);
        let extra = crate::store::web(app).is_some();
        let is_site = app != "browser" && !extra;
        TV_MODE.store(is_site, Ordering::Relaxed);
        layout::set_expanded(is_site);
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
                layout::set_expanded(false);
                let w = host.clone();
                thread::spawn(move || resize(&w));
                return false;
            }
            navigation::safe(u)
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
        let top = layout::offset(window.scale_factor().unwrap_or(1.));
        let size = window.inner_size().map_err(|e| e.to_string())?;
        let view = window
            .add_child(
                builder,
                PhysicalPosition::new(0, top as i32),
                PhysicalSize::new(size.width, size.height.saturating_sub(top).max(10)),
            )
            .map_err(|e| format!("Cannot open the embedded browser. {e}"))?;
        if let Err(e) = filter::attach(&view) {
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
        json!({"url":url,"blocked":filter::count(),"shield":filter::enabled()})
    }
}
