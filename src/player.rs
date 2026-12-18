//! Lifetime of the one active player, including pending native launches.
use crate::{browser::Embedded, native, store};
use std::{
    path::Path,
    process::Child,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

pub(crate) struct Player {
    pub(crate) starting: Option<Arc<AtomicBool>>,
    pub(crate) host: Option<native::Host>,
    pub(crate) edge: Embedded,
    pub(crate) air: Option<Child>,
    pub(crate) app: String,
    pub(crate) message: String,
}
impl Player {
    pub(crate) fn new(runtime: &Path) -> Self {
        Self {
            edge: Embedded::new(runtime.join("Browser")),
            starting: None,
            host: None,
            air: None,
            app: "home".into(),
            message: String::new(),
        }
    }

    pub(crate) fn stop(&mut self) {
        if let Some(flag) = self.starting.take() {
            flag.store(true, Ordering::Release);
        }
        self.host.take();
        self.edge.close();
        if let Some(mut p) = self.air.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
        self.app = "home".into();
        self.message.clear();
    }
    pub(crate) fn update(&mut self) {
        if self
            .air
            .as_mut()
            .is_some_and(|a| !matches!(a.try_wait(), Ok(None)))
        {
            self.air = None;
            self.app = "home".into();
            self.message = "AirPlay stopped. Check runtime/airplay.log on your PC.".into();
        } else if self.host.as_mut().is_some_and(|h| !h.alive()) {
            self.host.take();
            self.app = "home".into();
        } else if (store::web(&self.app).is_some()
            || matches!(
                self.app.as_str(),
                "netflix" | "youtube" | "prime" | "disney" | "browser"
            ))
            && !self.edge.alive()
        {
            self.app = "home".into();
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        self.stop()
    }
}
