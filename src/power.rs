use crate::Core;
use std::time::Duration;
use std::{
    env,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
    thread,
    time::Instant,
};
use tauri::WebviewWindow;

#[derive(Default)]
pub struct Countdown(Mutex<Option<Instant>>);
impl Countdown {
    pub fn arm(&self) {
        *self.0.lock().unwrap() = Some(Instant::now() + Duration::from_secs(30));
    }
    pub fn cancel(&self) {
        *self.0.lock().unwrap() = None;
    }
    pub fn seconds(&self) -> u64 {
        self.0
            .lock()
            .unwrap()
            .map(|deadline| deadline.saturating_duration_since(Instant::now()).as_secs() + 1)
            .unwrap_or(0)
            .min(30)
    }
    // A PC resuming from sleep after the deadline must not turn itself off.
    fn due(&self, now: Instant) -> bool {
        let mut lock = self.0.lock().unwrap();
        match *lock {
            Some(time) if now >= time => {
                *lock = None;
                now.duration_since(time) < Duration::from_secs(2)
            }
            _ => false,
        }
    }
}
pub fn watch(c: Arc<Core>, w: WebviewWindow) {
    thread::spawn(move || {
        let mut last = 0;
        loop {
            thread::sleep(Duration::from_millis(200));
            if c.shutdown.due(Instant::now()) {
                // Countdown runs in krkor. A nonzero Windows timeout would imply /f.
                // Use the OS shutdown command without forcing unsaved apps to close.
                if env::var_os("KRKOR_NO_POWER").is_none() && !cfg!(test) {
                    let status = Command::new(
                        PathBuf::from(
                            env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()),
                        )
                        .join(r"System32\shutdown.exe"),
                    )
                    .args(["/s", "/t", "0"])
                    .creation_flags(0x08000000)
                    .status();
                    if !status.is_ok_and(|s| s.success()) {
                        if let Ok(mut p) = c.player.lock() {
                            p.message = "Windows declined the shutdown request.".into();
                        }
                    }
                }
            }
            let next = c.shutdown.seconds();
            if next != last {
                let _ = w.eval(format!("window.krkor.shutdown({next})"));
                last = next;
            }
        }
    });
}
#[test]
fn countdown_only_fires_once_and_does_not_survive_sleep() {
    let c = Countdown::default();
    let later = || Instant::now() + Duration::from_secs(30);
    assert_eq!(c.seconds(), 0);
    c.arm();
    assert_eq!(c.seconds(), 30);
    c.cancel();
    assert!(!c.due(later()));
    c.arm();
    assert!(!c.due(Instant::now()));
    assert!(c.due(later()));
    assert!(!c.due(later()));
    c.arm();
    assert!(!c.due(later() + Duration::from_secs(400)));
    assert_eq!(c.seconds(), 0);
}
