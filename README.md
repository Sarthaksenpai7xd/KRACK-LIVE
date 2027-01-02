<div align="center">

<br />

<img src="./logo.png" alt="KRACK Logo" width="160" />

# KRACK

**A minimalist, low-overhead Windows 10/11 desktop customization suite built in pure Rust.**  
*Live wallpapers · Glass Taskbar, Start, Panels & Explorer · Dynamic Island · 17 Desktop Widgets*

<p>
  <a href="https://github.com/Sarthaksenpai7xd/KRACK-LIVE/releases/latest">
    <img src="https://img.shields.io/github/v/release/Sarthaksenpai7xd/KRACK-LIVE?style=for-the-badge&label=Release&labelColor=0A0A0A&color=DBDBDB" alt="Latest Release" />
  </a>
  <a href="https://github.com/Sarthaksenpai7xd/KRACK-LIVE/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/Sarthaksenpai7xd/KRACK-LIVE/ci.yml?branch=main&style=for-the-badge&label=Windows%20CI&labelColor=0A0A0A&color=373839" alt="Windows CI" />
  </a>
  <a href="https://github.com/Sarthaksenpai7xd/KRACK-LIVE/releases">
    <img src="https://img.shields.io/github/downloads/Sarthaksenpai7xd/KRACK-LIVE/total?style=for-the-badge&label=Downloads&labelColor=0A0A0A&color=1F1F20" alt="Total Downloads" />
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-1F1F20?style=for-the-badge&labelColor=0A0A0A&color=1F1F20" alt="Windows 10/11 x64" />
  <img src="https://img.shields.io/badge/Built%20with-Pure%20Rust-373839?style=for-the-badge&labelColor=0A0A0A&color=373839" alt="Pure Rust" />
</p>

<p>
  <a href="#features">Features</a> ·
  <a href="#performance--footprint">Memory & Footprint</a> ·
  <a href="#showcase">Showcase</a> ·
  <a href="#install">Install</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#building-from-source">Build</a>
</p>

</div>

---

## Why KRACK?

| | |
| :--- | :--- |
| **`0 MB` UI when closed** | Closing `KRACK.exe` exits the Studio window completely — only the headless `KRACK.Runtime.exe` stays in the tray. |
| **Native & script-free** | Pure Rust (`Direct3D 11`, `Direct2D`, `DirectWrite`, `Media Foundation`) — no Electron, no browser UI shell, no `.ps1`/`.cmd` installer scripts. |
| **Private & monochrome** | Strict `#0A0A0A` dark interface, zero telemetry, zero accounts, and SHA-256 verified in-app updates from GitHub Releases. |

---

## Features

### Studio (Live Wallpapers)
- **Video, GIF, Image & Web:** Hardware-accelerated **MP4 / M4V / MOV / MKV / WebM / AVI / WMV**, animated **GIF**, static images, and **Web / YouTube** (system Edge WebView2) up to **`3840×2160` (`4K`)**.
- **Smooth & Smart Playback:** GPU crossfade, framing (`Fill / Fit / Center / Stretch`), speed control (`0.1×–4×`), FPS caps (`15 / 30 / 60 / Native`), and automatic pause when fullscreen apps or covered desktops take focus.
- **Audio Studio:** Mute/unmute, live volume slider, auto-mute on other app audio, and auto-mute in fullscreen.
- **Library Auto-Rotate:** Cycle favorite or pinned wallpapers directly inside the Library drawer (`1m`–`12h` schedule with shuffle).
- **Offline GPU Optimizer:** Non-destructive H.264 downscaling (`1080p / 1440p / 4K`) that keeps your original file untouched.
- **Security:** Local HTML wallpapers are isolated in `WebHost\LocalFile` with `DENY_CORS`, and metadata fetches block private/local networks and redirects.

### Desktop Suite
- **Taskbar:** Custom `Smooth`, `Notch`, `Shelf`, `Tiles`, `Clear`, and `Unified` styles, compact height, adaptive contrast, corner radius, rim glow, Windows 11 **System Tray Overflow** card styling, and taskbar right-click **`MenuFlyout`** styling (`TAP v55`). Works on Windows 10 (native acrylic) and Windows 11 (XAML TAP).
- **Start Menu & Search:** Translucent glass/clear styling with sizing and layout toggles.
- **Shell Panels:** Matching Frosted, Glass, and Obsidian styling for Notification Center, Calendar, Quick Settings (seamless split pills), and Toasts.
- **File Explorer:** Glass/clear blur, **Capsule** drive bars, **Pill** hover cards, compact tabs, clean scrollbars, and modern Win11 right-click context menu styling (`TAP v55`).
- **Dynamic Island:** Split/Island/Notch/Edge bar with **Media · Shelf · Focus · Controls**, live idle pill & `Edge` hover/click reveal, **Auto** wallpaper-matched ambient glow, or any custom `#RRGGBB` color via the native Windows color picker. Hides automatically on fullscreen apps or `hide_apps` and restores cleanly on exit.
- **One-Click Themes:** Apply one cohesive monochrome look across every desktop element, then override individual elements anytime.

### Desktop Widgets (`17` Curated Widgets)
Mouse-wheel desktop scaling with live HUD and instant Save/Lock, per-element color customization on Mond Clock, high-DPI previews, and independent multi-instance support.

| Category | Widgets |
| :--- | :--- |
| **Clocks (8)** | `#1 Mond Clock` (*Anurati* bundled) · `#2 Mond Vertical Clock` · `#3 N-Dot Matrix Clock` · `#4 World Timezones` · `#5 Glyph Analog Dial` · `#6 Typographic Word Clock` · `#7 Minimal Calendar` · `#14 Year & Day Progress` |
| **Stats & System (7)** | `#8 Now Playing` · `#10 Minimal Sparkline History Graph` · `#11 Network Speedometer & Ping` · `#12 System Stats & Bar Graph` · `#13 Drives & Storage` · `#15 Top Processes` · `#17 CPU Core Matrix` |
| **Feeds & GitHub (2)** | `#9 Weather & Wind` · `#16 GitHub Contributions` (connect any `@username` or GitHub URL) |

---

## Performance & Footprint

Designed to stay snappy on low-, mid-, and high-end Windows 10/11 PCs without Electron or heavy background runtimes:

| Component | Binary Size (Static-CRT Release) | RAM / CPU Profile |
| :--- | :---: | :--- |
| **`KRACK.exe`** (Studio UI) | `~2.1 MB` | **`0 MB` RAM / `0%` CPU** when closed — only runs while configuring. |
| **`KRACK.Runtime.exe`** (Background) | `~2.8 MB` | Designed for **`< 150 MB` RAM** and **`< 2.5%` average CPU** *(depends on wallpaper resolution, FPS cap, active widgets, and GPU decode)*. |
| **`KRACK.TaskbarTap.dll`** (Shell styling) | `~0.9 MB` | Lightweight WinUI/XAML styling library loaded only when desktop styling is enabled. |

> *Measured live Task Manager RAM / CPU benchmarks will be added alongside the showcase screenshots below.*

---

## Showcase

<!-- Add screenshots & GIFs to docs/media/ and replace this note with the gallery grid. -->
<img width="1917" height="1078" alt="image" src="https://github.com/user-attachments/assets/3344c8d7-a1e4-4cbd-86f2-e67a443072f3" />
<img width="1917" height="1078" alt="image" src="https://github.com/user-attachments/assets/846fb3bf-ae84-446b-aa52-2cf346d8c5e3" />




---

## Install

Download the latest release from [GitHub Releases](https://github.com/Sarthaksenpai7xd/KRACK-LIVE/releases/latest):

- **`KRACK-<version>-Setup.exe`** *(recommended)* — Guided per-user installer (`%LOCALAPPDATA%\Programs\KRACK`). Supports optional **Clean install** on upgrades.
- **`KRACK-<version>-windows-x64.zip`** — Standalone portable package (`KRACK.exe`, `KRACK.Runtime.exe`, `KRACK.TaskbarTap.dll`).
- **`SHA256SUMS.txt`** — Checksums generated by GitHub Actions for every tagged release.

Verify in PowerShell before installing:

```powershell
Get-FileHash .\KRACK-<version>-Setup.exe -Algorithm SHA256
.\KRACK-<version>-Setup.exe --verify-payload
```

**Requirements:** Windows 10 or 11 x64. Web/YouTube wallpapers use the system Microsoft Edge WebView2 Runtime (not bundled).

### SmartScreen & Antivirus Note
Releases without an Authenticode code-signing certificate are unsigned, so Windows SmartScreen ("Windows protected your PC") may prompt on first run. Some antivirus tools may also flag `KRACK.TaskbarTap.dll` heuristically because it attaches to `explorer.exe` to style the Taskbar, Tray Overflow, and File Explorer. You can verify checksums against `SHA256SUMS.txt` or build directly from source below.

### Updates & Uninstall
- **Auto-Updates:** Checks GitHub Releases at startup and every 6 hours, verifies SHA-256 checksums in-app, and preserves `%LOCALAPPDATA%\KRACK`.
- **Uninstall:** Use **Settings → Apps → KRACK**, or run `KRACK.exe --uninstall`. Choose **Uninstall (keep settings and library)** *(default)* or **Uninstall and delete all data**. Silent flags: `--quiet` (keep data) and `--purge` (delete data).

---

## Architecture

```mermaid
flowchart LR
    UI["KRACK.exe (Studio UI)<br/>Exits to 0 MB on close"] <-->|"Local Named Pipe IPC"| RT["KRACK.Runtime.exe<br/>Wallpapers · Widgets · Island · Tray"]
    RT <-->|"Shared Memory"| TAP["KRACK.TaskbarTap.dll<br/>Taskbar · Start · Panels · Explorer"]
```

| Crate | Responsibility |
| :--- | :--- |
| `crates/krack-core` | Platform-independent config, models, catalog, validation, topology, and update logic |
| `crates/krack-win` | Win32 APIs, Direct2D/DirectWrite widgets, Dynamic Island, IPC, paths, updates, WebView2, uninstall |
| `crates/krack-media` | Direct3D 11 video processor, Media Foundation decode, crossfade, GIF/image upload, WASAPI audio |
| `crates/krack-runtime` | Headless background engine (`KRACK.Runtime.exe`), hotkeys, tray icon, and session lifecycle |
| `crates/krack-taskbar-tap` | Windows 11 Explorer XAML/WinUI visual helper DLL (`KRACK.TaskbarTap.dll`) |
| `crates/krack-ui` | Minimalist `#0A0A0A` Direct2D Studio control app (`KRACK.exe`) |

---

## Building From Source

Requires Rust `1.85+` with the `x86_64-pc-windows-msvc` target and Windows SDK.

```powershell
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace -- --test-threads=4
./tools/krack/build-release.ps1
```

To build and verify the portable ZIP + Setup Wizard:

```powershell
./tools/krack/package-rust.ps1 -BinaryDirectory target/release -Destination target/pkg/KRACK-<version> -Version <version>
./tools/krack/build-setup.ps1 -PackageZip target/pkg/KRACK-<version>-windows-x64.zip -OutputExe target/pkg/KRACK-<version>-Setup.exe
./tools/krack/check-package.ps1 -PackageZip target/pkg/KRACK-<version>-windows-x64.zip -SetupExe target/pkg/KRACK-<version>-Setup.exe -ExpectCommit (git rev-parse HEAD).Trim() -ExpectVersion <version>
```

---

## Documentation

[Changelog](CHANGELOG.md) · [Install Guide](INSTALL.md) · [Features](FEATURES.md) · [Known Limitations](KNOWN_LIMITATIONS.md) · [Security](SECURITY.md) · [Privacy](PRIVACY.md) · [Contributing](CONTRIBUTING.md) · [License](LICENSE) · [Third-Party Notices](THIRD_PARTY_NOTICES.md) · [Issues](https://github.com/Sarthaksenpai7xd/KRACK-LIVE/issues)
