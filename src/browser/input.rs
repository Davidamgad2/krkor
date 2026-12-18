//! Translate TV remote commands to WebView2 and page-specific controls.
use super::{filter, layout, navigation::destination, Embedded, TV_MODE};
use crate::Cmd;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use tauri::Webview;
use webview2_com::CallDevToolsProtocolMethodCompletedHandler;
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2;
use windows::core::HSTRING;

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

impl Embedded {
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
                let (width, height) = layout::dimensions();
                if kind == "pointer" {
                    self.x = (self.x + bound("dx") * 1.45).clamp(1., (width as f64 - 2.).max(1.));
                    self.y = (self.y + bound("dy") * 1.45).clamp(1., (height as f64 - 2.).max(1.));
                }
                let (x, y, dy) = (self.x, self.y, bound("dy"));
                let click = kind == "click";
                let scroll = kind == "scroll";
                if click {
                    let _ = view.set_focus();
                }
                let owner = self.owner;
                send(view, move |core| {
                    let (width, height) = layout::dimensions();
                    crate::pointer::show(owner, x, y, width, height);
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
                    filter::toggle();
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
                    layout::toggle_expanded(&view.window());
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
