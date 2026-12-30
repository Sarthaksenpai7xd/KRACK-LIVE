<div align="center">

<br />

<img src="./logo.png" alt="KRACK Logo" width="200" />

# KRACK

**Low-overhead Windows x64 live wallpaper, desktop customization, System Stats & Mond widget suite in pure Rust (`Direct3D 11`, `Direct2D`, `Media Foundation`).**

<p>
  <a href="https://github.com/Sarthaksenpai7xd/KRACK-LIVE/releases/latest">
    <img src="https://img.shields.io/badge/Release-v1.0.0-DBDBDB?style=for-the-badge&labelColor=0A0A0A&color=DBDBDB" alt="Release v1.0.0" />
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-1F1F20?style=for-the-badge&labelColor=0A0A0A&color=1F1F20" alt="Windows 10/11 x64" />
  <img src="https://img.shields.io/badge/Max%20Video-1440p%20%2F%202K-373839?style=for-the-badge&labelColor=0A0A0A&color=373839" alt="Max 1440p / 2K" />
  <a href="https://github.com/Sarthaksenpai7xd/KRACK-LIVE/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/Sarthaksenpai7xd/KRACK-LIVE/ci.yml?branch=main&style=for-the-badge&label=Windows%20CI&labelColor=0A0A0A&color=373839" alt="Windows CI" />
  </a>
</p>

</div>

---

## Highlights

- **Live Wallpapers (up to `1440p / 2K`):** Hardware-accelerated MP4 / MKV / MOV / WebM / AVI videos, animated GIFs, static images, and Browser / YouTube WebView2 wallpapers with smooth GPU crossfade and automatic occlusion pause.
- **Inline Library Auto-Rotate:** Cycle favorite/pinned wallpapers on a `1m`–`12h` schedule with shuffle directly from the Library drawer.
- **Curated Desktop Widgets:** Includes `#1 Mond Clock`, `#2 Mond Vertical Clock`, `#8 Word Clock`, `#36 System Stats` (`CPU %` & `GHz`, `RAM`, `GPU`, `Disk active + R/W`, `Net IO`, histogram), `#30 Sparkline`, `#32 Net Speed & Ping`, `#33 Hardware Specs`, `#64 Top Processes`, `#65 GitHub Contributions`, and `#66 CPU Core Matrix`.
- **Minimalist `#0A0A0A` Theme:** Monochrome Studio UI (`KRACK.exe`) that drops to `0 MB` UI memory when closed, leaving only `KRACK.Runtime.exe` and the tray icon active.
- **In-Place Auto-Updates:** Releases tagged on [GitHub Releases](https://github.com/Sarthaksenpai7xd/KRACK-LIVE/releases) are built by `.github/workflows/release.yml` with `KRACK-<version>-Setup.exe` and `SHA256SUMS.txt` and installed in-app with streaming SHA-256 verification.

---

## Docs & Source Layout

- [Install Guide](INSTALL.md) · [Features](FEATURES.md) · [Known Limitations](KNOWN_LIMITATIONS.md) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md)
- **Workspace crates:** `crates/krack-core`, `crates/krack-win`, `crates/krack-media`, `crates/krack-runtime`, `crates/krack-taskbar-tap`, `crates/krack-ui`

## Quick Build

```powershell
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace -- --test-threads=4
cargo build --workspace
```
