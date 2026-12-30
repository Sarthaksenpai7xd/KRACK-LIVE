# Changelog

## 1.0.0 — Initial Release

- **Live Wallpaper Studio (`1440p / 2K`):** Hardware-accelerated MP4, MKV, MOV, WebM, AVI, WMV, animated GIF, still image, and WebView2 URL playback on Windows 10/11 x64 with smooth GPU crossfade, automatic occlusion/fullscreen pause, Library Auto-Rotate, and non-destructive Offline GPU Optimizer.
- **Desktop Customization Suite:** Frosted Dark Glass **Taskbar** (`Smooth`, `Notch`, `Shelf`, `Tiles`, `Clear`, `Unified`) with Win11 Overflow glass, **Start Menu** + Search webview styling, **Shell Panels** (Notification Center, Calendar, Quick Settings, Toasts), **File Explorer** glass/blur + Pill cards & Capsule drive bars, and **Dynamic Island / Notch** with custom color picker & Auto ambient glow.
- **Curated Desktop Widgets:** Native Direct2D + DirectWrite desktop widgets including `#1 Mond Clock` (`Anurati` bundled in-memory), `#2 Mond Vertical Clock`, `#8 Word Clock`, `#30 Sparkline`, `#32 Net Speed & Ping`, `#33 Hardware Specs`, `#36 System Stats`, `#64 Top Processes`, `#65 GitHub Contributions`, and `#66 CPU Core Matrix`.
- **Minimalist `#0A0A0A` Architecture:** Pure-Rust workspace (`krack-core`, `krack-win`, `krack-media`, `krack-runtime`, `krack-taskbar-tap`, `krack-ui`) engineered for low idle CPU/RAM footprint (`KRACK.exe` drops to `0 MB` UI memory on close while `KRACK.Runtime.exe` stays light in tray).
- **Automated Releases & Updates:** Tagged releases build `KRACK-X.Y.Z-Setup.exe`, portable ZIP, and `SHA256SUMS.txt` via `.github/workflows/release.yml` for SHA-256 verified in-app updates.
