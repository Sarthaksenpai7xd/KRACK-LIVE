# Changelog

## 1.1.1 — System Tray Overflow & Right-Click Menu Fixes

- **System Tray Overflow (`TAP_SHARED_VERSION = 52`):** Kept `Grid#OverflowRootGrid` and `TopLevelWindowForOverflowXamlIsland` transparent with zero border, and targeted the actual inner rounded card `Border#OverflowFlyoutBackgroundBorder` directly with the active taskbar `create_fill_brush` finish and crisp rim (`03a0d41`).
- **Taskbar Right-Click `MenuFlyout` (`TAP_SHARED_VERSION = 53`):** Added `MenuFlyoutPresenter` to the Path B visual-tree subtree walk so its inner `Border` is always found, and kept `Xaml_WindowedPopupClass` clear (`DWMSBT_NONE`, `DWMWCP_DONOTROUND`, `SWCA(2, 2, 0)`) to avoid stacking a rectangular SWCA slab behind rounded XAML menus (`5ba0f91`).

## 1.1.0 — Security Hardening, Desktop Polish & Cleanup

- **Updater & Uninstall Safety:**
  - Consolidated WinHTTP GET handling into one shared helper in `krack-win/src/updates.rs` enforcing `WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP` across manifest, metadata, installer, and GitHub fetches.
  - Downloaded installers now land in a unique per-run temp subfolder under `%TEMP%\KRACK-Update\` and re-verify SHA-256 immediately before `ShellExecuteW` launch.
  - Restricted `KRACK_UPDATE_URL` local-HTTP overrides to debug builds only.
  - Hardened uninstall (`krack-win/src/uninstall.rs`) to fail closed on corrupt/unreadable `static-restore.json` and `EnumProcesses` failures, schedule locked files/DLLs for delete-on-reboot instead of ignoring errors, and leave `%LOCALAPPDATA%\KRACK` untouched on keep-data uninstalls.
  - Replaced command-line `/select,"..."` in Dynamic Island Shelf Reveal (`krack-win/src/top_bar.rs`) with `ILCreateFromPathW` + `SHOpenFolderAndSelectItems` (rejecting quotes and control characters).
- **Taskbar Tray Overflow & Context Menus:**
  - Stripped Windows 11's grey `DWMWA_SYSTEMBACKDROP_TYPE` (`DWMSBT_TRANSIENTWINDOW` → `DWMSBT_NONE`), enforced rounded corners (`DWMWCP_ROUND`), and applied mode-matched SWCA + direct translucent XAML fills across `TopLevelWindowForOverflowXamlIsland`, Explorer `MenuFlyout` popups, and `#32768` menus (`TAP_SHARED_VERSION = 51`), plus Windows 10 `NotifyIconOverflowWindow` SWCA sync and `RuntimeTray` owner-draw finishes.
- **Dark-Only UI, Crisp Controls & Smooth Nav:**
  - Removed the White/inverted theme switcher and locked monochrome Dark chrome across the app.
  - Unified ON/OFF switches with bright `#EAEAEA` ON tracks and sunken bordered OFF tracks, gave unselected buttons/segmented pills visible borders, eliminated the nav rail hover/selected collision, and deferred heavy D2D previews until after the `10ms` slide transition settles.
- **Widgets & Dead-Code Cleanup:**
  - Removed the duplicate preview stage on the Widgets page, synchronized active vs catalog previews, and removed the hardcoded GitHub username default from `#65 GitHub Contributions` (`normalize_github_username` accepts handles, `@user`, or GitHub profile URLs).
  - Removed ~1,200+ lines of dead v4 widget backends/parsers (`widget_providers_v4.rs`, `krack-core/src/widgets.rs`), duplicate WinHTTP loops, and the dead legacy `config.json` migration branch (`paths.rs`).

## 1.0.0 — Initial Release

- **Live Wallpaper Studio (`1440p / 2K`):** Hardware-accelerated MP4, MKV, MOV, WebM, AVI, WMV, animated GIF, still image, and WebView2 URL playback on Windows 10/11 x64 with smooth GPU crossfade, automatic occlusion/fullscreen pause, Library Auto-Rotate, and non-destructive Offline GPU Optimizer.
- **Desktop Customization Suite:** Frosted Dark Glass **Taskbar** (`Smooth`, `Notch`, `Shelf`, `Tiles`, `Clear`, `Unified`) with Win11 Overflow glass, **Start Menu** + Search webview styling, **Shell Panels** (Notification Center, Calendar, Quick Settings, Toasts), **File Explorer** glass/blur + Pill cards & Capsule drive bars, and **Dynamic Island / Notch** with custom color picker & Auto ambient glow.
- **Curated Desktop Widgets:** Native Direct2D + DirectWrite desktop widgets including `#1 Mond Clock` (`Anurati` bundled in-memory), `#2 Mond Vertical Clock`, `#8 Word Clock`, `#30 Sparkline`, `#32 Net Speed & Ping`, `#33 Hardware Specs`, `#36 System Stats`, `#64 Top Processes`, `#65 GitHub Contributions`, and `#66 CPU Core Matrix`.
- **Minimalist `#0A0A0A` Architecture:** Pure-Rust workspace (`krack-core`, `krack-win`, `krack-media`, `krack-runtime`, `krack-taskbar-tap`, `krack-ui`) engineered for low idle CPU/RAM footprint (`KRACK.exe` drops to `0 MB` UI memory on close while `KRACK.Runtime.exe` stays light in tray).
- **Automated Releases & Updates:** Tagged releases build `KRACK-X.Y.Z-Setup.exe`, portable ZIP, and `SHA256SUMS.txt` via `.github/workflows/release.yml` for SHA-256 verified in-app updates.
