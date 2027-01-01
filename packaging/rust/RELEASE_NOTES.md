# KRACK 2.1.0 — Release Notes

Hardening, reliability, and cleanup release fixing uninstall lock errors (`os error 5`),
WebView2 & URL security, Explorer TAP thread-safety, runtime shutdown handling, and
removing ~1,800 lines of retired-widget dead code.

## Highlights

- **Uninstall & Setup Safety:** Best-effort purge clears read-only attributes, moves locked `TapCache` / `WebView2` files aside, avoids half-uninstalled aborts, supports unelevated install-folder cleanup, and fixes atomic writes & fail-closed restore-journal checks in `SetupWizard.cs`.
- **WebView2 & SSRF Hardening:** Isolates local HTML wallpapers in `WebHost\LocalFile` with `DENY_CORS`, clears stale virtual host mappings, preserves SmartScreen via `ICoreWebView2EnvironmentOptions`, and blocks private/loopback/link-local hosts + redirects in `fetch_https_bytes`.
- **CI & Packaging:** Eliminates GitHub Actions PowerShell interpolation and Setup Wizard template injection risks, plus recursive archive checks in `package-rust.ps1`.
- **Explorer TAP & Runtime Reliability (`TAP_SHARED_VERSION = 54`):** Guards `EXPLORER_SHARED_ADDR` unmap and `stride`, routes tray `WM_INITMENUPOPUP`/`WM_ENTERMENULOOP`, invalidates Smooth tray toggle, protects `TapBarMetricsSlot` with a seqlock, handles cancelled `WM_QUERYENDSESSION`/`WM_ENDSESSION`, completes `swap_media` signaling, and restarts failed audio workers after device switches.
- **Widgets, Config & Lean Cleanup:** Syncs desktop `scale_pct`/`locked`/`param` back into Studio, isolates multi-instance weather/GitHub/process widgets, backs up corrupt JSON configs, and drops ~1,800 lines of dead retired-widget code.

## What Is Included

- `KRACK.exe` — Minimalist `#0B0B0B` Direct2D studio app with `--uninstall`. Exits completely (`0 MB`) when closed.
- `KRACK.Runtime.exe` — Headless live wallpaper, Dynamic Island, Taskbar/Start/Explorer/Panels & Widgets runtime.
- `KRACK.TaskbarTap.dll` — Windows 11 Explorer XAML visual helper (`v54`).
- `KRACK-2.1.0-Setup.exe` — Per-user monochrome Setup Wizard embedding the SHA-256 verified script-free portable package.
