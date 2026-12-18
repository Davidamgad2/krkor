//! Only this catalog can supply URLs, executable names or emulator package IDs.
//! Requests from the remote carry opaque IDs, never command lines.
mod android;
mod catalog;

use android::valid_name;
pub use android::{connect, Android};
pub(crate) use catalog::{included, title, web};
use catalog::{pc_path, BUILTIN, PC, SERVICES};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct Listing<'a> {
    id: &'a str,
    name: &'a str,
    kind: &'a str,
    fixed: bool,
    available: bool,
}

pub(crate) struct NativeLaunch {
    pub cmd: Command,
    pub title: String,
    pub android: bool,
}

pub struct Library {
    path: PathBuf,
    installed: BTreeSet<String>,
    android: Android,
    root: PathBuf,
    tools: PathBuf,
}
pub enum Target {
    Web,
    Native(NativeLaunch),
}
impl Library {
    pub fn load(root: &Path) -> Self {
        let path = root.join("runtime").join("library.json");
        let installed = fs::read(&path)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        Self {
            installed,
            path,
            android: Android::default(),
            root: root.to_owned(),
            tools: root.join("android"),
        }
    }
    pub fn title(&self, id: &str) -> Option<&str> {
        title(id).or_else(|| self.android.apps.get(id).map(String::as_str))
    }

    // Catalog rendering and install validation use the same availability rules.
    fn listings(&self) -> Vec<Listing<'_>> {
        let mut items = Vec::new();
        let mut push = |id, name, kind, fixed, available| {
            items.push(Listing {
                id,
                name,
                kind,
                fixed,
                available,
            });
        };
        for &(id, name, kind, _) in SERVICES {
            push(id, name, kind, false, true)
        }
        for &(id, name, kind, _) in BUILTIN {
            push(id, name, kind, true, true)
        }
        for &(id, name, kind, bin) in PC {
            push(id, name, kind, false, pc_path(&self.root, bin).is_some())
        }
        for (id, name) in &self.android.apps {
            push(id, name, "Android", false, true)
        }
        for id in &self.installed {
            if let Some(pkg) = id.strip_prefix("android.") {
                if !self.android.apps.contains_key(id) && valid_name(pkg) {
                    push(id, pkg, "Android", false, false)
                }
            }
        }
        items
    }

    pub fn catalog(&self, desktop: bool) -> Value {
        let items: Vec<Value> = self
            .listings()
            .into_iter()
            .map(|item| {
                json!({
                    "id":item.id, "name":item.name, "kind":item.kind,
                    "fixed":item.fixed, "available":item.available,
                    "installed":item.fixed || self.installed.contains(item.id)
                })
            })
            .collect();
        json!({"items":items, "desktop":desktop, "android":!self.android.serial.is_empty()})
    }
    pub fn change(&mut self, id: &str, install: bool) -> Result<(), String> {
        let item = self
            .listings()
            .into_iter()
            .find(|entry| entry.id == id)
            .ok_or("Unknown app.")?;
        if item.fixed {
            return Err("Included with krkor.".into());
        }
        if install && !item.available {
            return Err("Set up this app on the PC first.".into());
        }
        let mut updated = self.installed.clone();
        if install {
            updated.insert(id.to_owned());
        } else {
            updated.remove(id);
        }
        let data = serde_json::to_vec(&updated).map_err(|e| e.to_string())?;
        let temp = self.path.with_extension("tmp");
        fs::write(&temp, data)
            .and_then(|_| fs::rename(temp, &self.path))
            .map_err(|e| format!("Cannot save library. {e}"))?;
        self.installed = updated;
        Ok(())
    }
    pub fn resolve(&self, id: &str) -> Result<Target, String> {
        if !self.installed.contains(id) {
            return Err("Add this app in the Store first.".into());
        }
        if web(id).is_some() {
            return Ok(Target::Web);
        }
        if let Some(launch) = catalog::desktop(&self.root, id)? {
            return Ok(Target::Native(launch));
        }
        self.android.launch(&self.tools, id).map(Target::Native)
    }
    pub fn set_android(&mut self, device: Android) {
        self.android = device
    }
}

#[cfg(test)]
mod tests;
