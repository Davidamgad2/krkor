//! Reviewed app IDs, service URLs and desktop player locations.
use super::NativeLaunch;
use std::path::{Path, PathBuf};
use std::process::Command;

type Entry = (&'static str, &'static str, &'static str, &'static str);
pub(super) const BUILTIN: &[Entry] = &[
    ("youtube", "YouTube", "Video", ""),
    ("netflix", "Netflix", "Video", ""),
    ("prime", "Prime Video", "Video", ""),
    ("disney", "Disney+", "Video", ""),
];
pub(super) const SERVICES: &[Entry] = &[
    ("spotify", "Spotify", "Music", "https://open.spotify.com/"),
    (
        "ytmusic",
        "YouTube Music",
        "Music",
        "https://music.youtube.com/",
    ),
    ("twitch", "Twitch", "Video", "https://www.twitch.tv/"),
    (
        "soundcloud",
        "SoundCloud",
        "Music",
        "https://soundcloud.com/",
    ),
    ("anghami", "Anghami", "Music", "https://play.anghami.com/"),
    ("shahid", "Shahid", "Video", "https://shahid.mbc.net/"),
    (
        "applemusic",
        "Apple Music",
        "Music",
        "https://music.apple.com/",
    ),
    ("plex", "Plex", "Video", "https://app.plex.tv/"),
    ("vimeo", "Vimeo", "Video", "https://vimeo.com/"),
    ("deezer", "Deezer", "Music", "https://www.deezer.com/"),
    ("bandcamp", "Bandcamp", "Music", "https://bandcamp.com/"),
    ("mixcloud", "Mixcloud", "Music", "https://www.mixcloud.com/"),
];
pub(super) const PC: &[Entry] = &[("vlc", "VLC", "Windows", "VideoLAN\\VLC\\vlc.exe")];
pub fn web(id: &str) -> Option<&'static str> {
    SERVICES
        .iter()
        .find(|(key, ..)| *key == id)
        .map(|(.., url)| *url)
}
pub fn title(id: &str) -> Option<&'static str> {
    SERVICES
        .iter()
        .chain(BUILTIN)
        .chain(PC)
        .find(|(key, ..)| *key == id)
        .map(|(_, name, ..)| *name)
}
pub(super) fn pc_path(root: &Path, relative: &str) -> Option<PathBuf> {
    let portable = root.join("apps").join(relative);
    if portable.is_absolute() && portable.is_file() {
        return Some(portable);
    }
    ["ProgramFiles", "ProgramFiles(x86)"]
        .iter()
        .filter_map(|key| std::env::var_os(key))
        .map(|base| PathBuf::from(base).join(relative))
        .find(|p| p.is_absolute() && p.is_file())
}

pub(crate) fn included(id: &str) -> bool {
    BUILTIN.iter().any(|(key, ..)| *key == id)
}

pub(super) fn desktop(root: &Path, id: &str) -> Result<Option<NativeLaunch>, String> {
    let Some(&(_, name, _, path)) = PC.iter().find(|(key, ..)| *key == id) else {
        return Ok(None);
    };
    let mut cmd = Command::new(pc_path(root, path).ok_or("Install the Windows app first.")?);
    cmd.args([
        "--intf=qt",
        "--ignore-config",
        "--no-media-library",
        "--no-one-instance",
        "--no-qt-privacy-ask",
        "--no-qt-updates-notif",
        "--no-qt-system-tray",
        "--no-video-title-show",
    ]);
    Ok(Some(NativeLaunch {
        cmd,
        title: name.into(),
        android: false,
    }))
}
