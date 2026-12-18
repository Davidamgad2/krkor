//! The same sorted file index is used by both the remote and media requests.
use crate::http;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(crate) fn media_list(root: &Path) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    if let Ok(dir) = fs::read_dir(root.join("Media")) {
        for entry in dir.flatten().take(3000) {
            if !entry.file_type().is_ok_and(|x| x.is_file()) {
                continue;
            }
            let path = entry.path();
            if http::mime(&path).is_none() {
                continue;
            }
            let title = entry.file_name().to_string_lossy().to_string();
            files.push((title, path));
        }
    }
    files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    files
}
