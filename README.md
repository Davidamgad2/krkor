# krkor

krkor is a Windows x64 TV launcher for a PC connected to a monitor. It uses Rust and Tauri 2 for the desktop window, an embedded Microsoft WebView2 browser, a local web remote for your iPhone and UxPlay for AirPlay mirroring. Leave the PC on and awake while watching.

![krkor TV launcher with streaming apps, local files and AirPlay mirroring alongside the iPhone remote with navigation and playback controls](docs/images/krkor-features.png)

The source is available under the [krkor Community License 1.0](LICENSE). See [License](#license) for commercial use and distribution examples.

## Check the Windows download

Download `krkor-portable.exe` and `SHA256SUMS` from the [same official release](https://github.com/Davidamgad2/krkor/releases). **v0.1.0 is unsigned.** Windows SmartScreen may show **Windows protected your PC**. In PowerShell, open the download folder and run

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\krkor-portable.exe
```

Compare all 64 characters with the value in the release notes. A match confirms you have the published file. It cannot establish that the program is safe. If the hash differs or antivirus reports a threat, stop. For the SmartScreen reputation warning alone, choose **More info** and check the publisher. Choose **Run anyway** only if the hash matches, you trust the source and your device policy permits it. Leave Windows protection enabled.

See [Windows distribution](docs/windows.md) for Store packaging and publisher signing.

## Start watching

1. Close any earlier krkor window. Open **krkor-portable.exe** in a writable folder. This is the only file to copy to another Windows x64 PC. It extracts the application and WebView2 loader to a runtime subfolder and prepares the receiver on first use. Allow around 400 MB of free space plus space for browser profiles. The shared [Microsoft WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) must be installed. You can also use **krkor.exe** directly when WebView2Loader.dll is alongside it. Press F11 on the launcher to toggle full screen.
2. Connect your iPhone to the same trusted home Wi-Fi as the PC. The PC can also use Ethernet on the same subnet.
3. Scan the QR code on the TV screen with the iPhone camera. Alternatively, open the displayed address in Safari and enter the six-digit remote PIN. The code changes on each launch. You can use Share → Add to Home Screen for the remote.
4. Use **Home** on the remote to return to the launcher. Closing krkor stops the local remote and its AirPlay receiver. It also cancels a pending power countdown.

## App Store

Open **Store** on the TV or on a paired iPhone. Choose **Music** or **Video**, pick a service and select **Add to My Apps**. Use **Open on TV** on the phone or **Open** on the TV. The iPhone can also navigate the TV Store with the arrows, OK and Back. Use the phone touchpad to click controls on a service, then **Home** to return to krkor.

**My Apps** is shared by the TV and paired remotes. Adding a service saves a shortcut in `runtime/library.json`. The web catalog uses the embedded browser and the existing content filter. Adding an app starts no background web view. YouTube, Netflix, Prime Video and Disney+ stay available on the home screen. Removing a shortcut keeps your sign-in data and any separately installed software. Sign out in the service before removing it if needed. Some services require an account, limit playback in embedded browsers or block protected video. The catalog does not include subscriptions.

### Optional Windows player

**Store → Windows** recognizes desktop VLC in Program Files or a [portable Windows VLC distribution](https://www.videolan.org/vlc/download-windows.html) extracted so that `apps/VideoLAN/VLC/vlc.exe` sits beside the krkor installation with its DLLs and plugins. Use the official distribution. VLC is a separate process whose main window krkor hosts. Menus, file dialogs and VLC's own full-screen mode can leave the embedded view. Use the existing **Files** tile for playback without an extra player.

### Optional Android emulator

Leave Android disconnected on low-spec PCs. There is no bundled emulator. krkor runs no emulator or ADB discovery at startup.

1. Install a separate Android Studio emulator and the Android apps you want. Start one local virtual device. To keep the emulator's own screen hidden, run `emulator -avd YOUR_AVD_NAME -no-window` from your Android SDK emulator directory. [Android emulator options](https://developer.android.com/studio/run/emulator-commandline)
2. Extract the [official Windows scrcpy package](https://github.com/Genymobile/scrcpy/releases) version 3 or later to `android` beside krkor. Keep `scrcpy.exe`, `adb.exe`, the server and supporting files together. Only use trusted binaries. krkor expects one authorized local device named `emulator-<number>` in `adb devices`.
3. On the TV, choose **Store → Android → Connect emulator**. This shares launchable emulator apps and control with paired remotes for this krkor session. Use **Refresh apps** after installing apps in the emulator. Add the ones you want to My Apps. Some app names appear as package IDs. Android apps that need a certified device or protected video may refuse playback. Compatibility and remote control depend on the app and emulator.
4. **Home** closes the mirror. **Disconnect** in the TV's Android section stops sharing apps with krkor. Stop the separately managed emulator when finished to release its memory. Previously added Android apps remain in My Apps and require reconnection next time.

Keep the krkor folder, its optional tools and your network private. Any paired controller can operate connected apps. Store operations accept catalog IDs only.

## Choose a source

- **Browser** opens inside krkor. Search with Brave Search, or enter a public web address on the TV or phone. Use the touchpad to move the pointer, tap to click, scroll with two fingers and use the keyboard button to type into a focused field.
- **YouTube, Netflix, Prime Video and Disney+** open with full-screen TV menus. Use the D-pad and OK to select cards or search. Available titles come from the service page loaded on this PC. If no titles are available, the TV menu offers topics instead. Account, consent, details and playback screens can use the provider's own layout. Use the touchpad for custom controls. Home on the phone always returns to krkor. On the TV, select krkor at the upper right. In Browser mode the expand control hides the toolbar and Escape brings it back.
- The Windows pointer is hidden inside krkor. The phone touchpad displays a temporary blue pointer. Paired phones use a persistent local WebSocket on the same port as the remote. If unavailable, the touchpad falls back to HTTP.
- Touch the pad to reveal the pointer, move it over a player control and tap to select. The marker sits above embedded players, lets clicks through and disappears after 2.6 seconds of inactivity.
- **YouTube search** loads more videos as you near the bottom. Use the D-pad or scroll with two fingers on the touchpad. The TV renders the visible rows and a small buffer, keeping earlier results available as you scroll back. Loading stops when YouTube runs out of results. If a batch stalls, press Down at the end or select Load more videos to retry.
- **YouTube playback.** Search with the phone keyboard, select a result and press OK. During video playback, choose **Quality** on the phone or press Up on the D-pad. Choose an available resolution or Auto with Up and Down, then press OK. The options depend on the video, device and account. Back dismisses the quality menu or returns to your results. During playback, OK toggles play and pause and the left and right arrows skip ten seconds. YouTube controls ads, restrictions and available formats.
- **Shield** blocks known ad and tracker domains by default using a local snapshot of [HaGeZi Multi LIGHT](https://github.com/hagezi/dns-blocklists). The counter shows blocked requests. Click the shield on the PC to toggle it and reload the page. It resets to on when a new app opens. Videos and ads served from the same domain can both get through. This list does not update automatically. See filters/LICENSE for the GPLv3 license.
- Sign in on the PC. Your usual browser sessions are separate. Availability, subscription requirements, sign-in flows and protected video playback vary by provider. Some links, pop-ups and downloads are restricted. Use the PC keyboard for passwords.
- **Files** lists supported files directly inside the Media folder. You can also choose a file on the PC from the TV screen. H.264 video with AAC audio in MP4, WebM, WAV and MP3 are good starting points. Codec support depends on Windows and WebView2. Streaming or playing a local file happens on the PC.
- **AirPlay** starts a receiver named **krkor**. Open iPhone Control Center, tap **Screen Mirroring**, choose **krkor** and enter the four-digit AirPlay PIN shown on the PC if prompted. These digits are separate from the remote PIN. Stop mirroring in Control Center before switching back to the Safari remote. Anything visible on the phone can appear on the monitor. Protected video may be black. [Netflix does not support AirPlay](https://help.netflix.com/en/node/49).
- **Power** on the phone can shut down the entire PC. Save open work first. Confirm the shutdown, then use **Cancel shutdown** on the phone or PC within 30 seconds if needed. Windows may delay shutdown for unsaved files. The app does not force other programs closed. Powering off also ends the remote connection. It cannot wake the PC.

## Privacy and troubleshooting

Use krkor on a trusted private network. Remote traffic uses local HTTP without encryption. Anyone with the pairing details on your local network can control this session, including requesting shutdown. Restart krkor to revoke access. Keep the QR code private and do not forward any ports on your router.

If the remote cannot connect, check guest Wi-Fi isolation, VPN settings and the address on screen. If Windows prompts for access, allow private networks only. The remote normally uses TCP 8787 and displays its actual port. AirPlay uses UDP 5353 for discovery and TCP/UDP 19000–19002 for the receiver. Give the receiver a few seconds to appear. A working remote confirms ordinary HTTP access while AirPlay discovery also needs multicast traffic on the home network. If krkor is missing, confirm that the AirPlay screen is still open and only one copy of krkor is running. If the monitor is silent, choose the desired output in Windows sound settings.

The runtime folder holds local browser profiles, extracted components and receiver diagnostics. It can contain sign-in data. Do not share it. Windows Task Manager will show WebView2 helpers and, while mirroring, uxplay.exe. The browser stays inside krkor's window. The program attempts to dock the video surface once the iPhone connects. Close the launcher when you are done so the PC can use its normal sleep settings.

## License

The [krkor Community License 1.0](LICENSE) covers krkor's original code, documentation and artwork. It is a custom source-available license.

| Example | Allowed under this license? |
| --- | --- |
| Use krkor at home or inside a business | Yes |
| Share a free copy or host it noncommercially | Yes |
| Charge for genuine setup, customization, training or support | Yes |
| Sell or host a substantially different product built with krkor | Yes |
| Sell the same launcher after changing the name, logo or installer | Separate written permission required |
| Offer unchanged or lightly modified krkor as a paid or ad-supported hosted service | Separate written permission required |

Include the copyright notice and license with distributed copies. Third-party components keep their own terms. The resale and hosting limits do not apply to the [HaGeZi filter data](filters/LICENSE) or the [UxPlay renderer and patch](receiver-source/LICENSE). Review the applicable component licenses before distributing a build.

## Source and components

For the module map, build inputs, testing instructions and packaging workflow, see the [krkor developer guide](agent.md).

The desktop and phone pages, filter list and receiver are compiled into the executable. The source files, Cargo lockfile, Tauri configuration and icon are included. The x64 build uses Rust with MinGW-w64, windres and the installed WebView2 runtime. Run `cargo build --locked --profile tv` in this directory, then `.\package.ps1` in PowerShell. If you set a custom Cargo target folder, pass its tv subdirectory as the -Bin argument. The result in this folder includes the packaged portable file. The raw launcher in the Cargo build folder does not include the appended application.

The bundled [UxPlay](https://github.com/FDH2/UxPlay/tree/d9e4269a9b1c7597ae53046e62ab97f70fdc97b1) receiver runs locally. The modified video renderer is in receiver-source, including a patch against the linked revision. The live H.264 path prefers Direct3D 11 with a software fallback if that decoder is absent. It requests 1080p at 60 Hz, skips timestamp synchronization and keeps the newest decoded frame when video rendering falls behind. The phone controls the actual frame rate and resolution. This prioritizes responsiveness and can affect audio synchronization. It cannot eliminate network or iPhone encoding delay. See airplay/LICENSE, airplay/components.txt and airplay/share for component information and licenses. No service is installed.
