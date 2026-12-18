# krkor developer guide

krkor turns a Windows x64 PC into a TV launcher. The Tauri window hosts the TV interface, streaming services, local playback and optional native players. A paired phone controls that window over the local network. See [README.md](README.md) for end-user setup.

## Start with the change you want to make

| Task | Start here | What belongs there |
| --- | --- | --- |
| Change startup or the main window | [app.rs](src/app.rs) | Resolve the portable root, create session state and start the Tauri window, HTTP listeners and power watcher. |
| Change a command | [commands.rs](src/commands.rs) and [player.rs](src/player.rs) | Dispatch authenticated actions and manage the lifetime of the active player. |
| Change pairing or a route | [http.rs](src/http.rs) and [http/](src/http/) | Listeners, request checks, TV and phone routes, commands, WebSocket input and media streaming. |
| Change the home screen | [tv.html](tv.html) and [ui/tv/](ui/tv/) | TV markup, styles, navigation, playback and shutdown UI. |
| Change the phone remote | [remote.html](remote.html) and [ui/remote/](ui/remote/) | Session handling, controls, dialogs, quality, touchpad, shutdown and startup. |
| Add a service | [store/catalog.rs](src/store/catalog.rs) | Stable app IDs, names, categories and trusted destinations. |
| Change installation or discovery | [store.rs](src/store.rs), [store/android.rs](src/store/android.rs) and [store-ui.js](src/store-ui.js) | Library persistence, emulator discovery and the shared Store interface. |
| Change embedded browsing | [browser.rs](src/browser.rs) and [browser/](src/browser/) | WebView lifecycle, allowed navigation, content blocking, window geometry and input. |
| Change streaming controls | [tv-mode.js](src/tv-mode.js), [youtube.js](src/youtube.js) and [yt-grid.js](src/yt-grid.js) | Service-specific navigation, YouTube playback and result rendering. |
| Change local files | [media.rs](src/media.rs) and [http/media.rs](src/http/media.rs) | The shared sorted media index, content types and byte ranges used for seeking. |
| Change Windows integrations | [native.rs](src/native.rs), [pointer.rs](src/pointer.rs), [receiver.rs](src/receiver.rs) and [power.rs](src/power.rs) | Hosted windows, pointer overlay, AirPlay and shutdown. |
| Change distribution | [build.rs](build.rs), [portable.rs](src/portable.rs) and [package.ps1](package.ps1) | Embed the receiver, extract the runtime and create the portable executable. |

## How a command reaches the TV

1. [main.rs](src/main.rs) delegates startup to `app::run`. A new session gets fresh pairing credentials. The TV loads from a loopback listener. The phone uses the LAN listener.
2. The TV uses its local cookie for `/tv-action`. The paired phone uses a bearer token for `/action` and `/state`. [HTTP routes](src/http/routes.rs) keep these trust boundaries separate. [HTTP commands](src/http/commands.rs) handle catalog requests and pass playback commands to the dispatcher.
3. The dispatcher resolves the chosen ID, stops the previous player and starts the new one. Slow native launches release the player lock while waiting. Home can cancel a pending launch. Check the cancellation flag before attaching the resulting window.
4. The phone reads state updates and sends frequent touchpad events through [the input socket](src/http/input.rs). Keep its accepted message types limited to pointer movement, clicks and scrolling.

## Editing the interfaces

[ui.rs](src/ui.rs) embeds the templates, CSS and JavaScript in the executable and caches the assembled pages. The scripts for each page share a browser scope. When adding a file, include it in the appropriate sequence in `ui.rs`, before the code that uses it. Rebuild to see changes. No separate JavaScript bundler is required.

The Store runs in the trusted TV and phone pages. Scripts injected into third-party sites live separately in `src/`. Keep pairing tokens, local paths and privileged controls out of those scripts. Store requests carry app IDs. Resolve the URL, executable and arguments in Rust.

## Build on Windows

Use a Windows x64 Rust toolchain, MinGW-w64 with `gcc` and `windres`, PowerShell and the WebView2 runtime. Cargo uses the checked-in lockfile. A fresh clone needs two external build inputs from a trusted matching build of krkor.

| Input at the repository root | Purpose |
| --- | --- |
| `airplay/` | The complete Windows UxPlay and GStreamer bundle, including `bin/uxplay.exe`, plugins, scanner, dependencies and licenses. The [receiver changes](receiver-source/) describe the local renderer modifications. |
| `WebView2Loader.dll` | The x64 WebView2 loader embedded by the portable launcher. |

These inputs are present in the original working folder and excluded from Git. The optional `android/` and `apps/` directories are only used at runtime. Neither an Android emulator nor VLC is needed to build.

From the folder containing `Cargo.toml`, run the checks and build with a configured toolchain.

```powershell
cargo fmt --check
cargo test --locked --bin krkor
cargo build --locked --profile tv
if ($LASTEXITCODE -ne 0) { throw "Build failed" }
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
.\package.ps1 -Bin (Join-Path $target "tv")
```

The original development workspace keeps Cargo, rustup, build outputs and the MSYS2 UCRT64 tools under the sibling `../work/` folder. With that local cache configured, Cargo also accepts `--offline`. Packaging writes `krkor.exe` and `krkor-portable.exe` at the project root. Launch the portable executable in a writable folder. It extracts the app into `runtime/krkor-app/`.

## Verification and local data

- For a smoke test, copy the portable executable into a separate writable folder. Set `$env:KRKOR_NO_POWER = '1'` for the test process to suppress actual PC shutdown. Use disposable media and a fresh pairing session.
- For remote or Store changes, pair a phone, open Store, add an app, launch it, move the pointer, tap, return Home and remove the app. Test arrow navigation and the phone touchpad separately.
- For media changes, check playback and seeking. For native changes, cancel a launch and verify that its window cannot take over after Home. Test AirPlay and optional Android on the relevant devices before claiming hardware compatibility.
- Keep `runtime/` private. It includes local profiles, sign-in data, logs and `library.json`. Keep personal media outside tracked source. Review the staged paths with `git diff --cached --stat` before committing.
