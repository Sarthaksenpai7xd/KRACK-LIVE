# KRACK 1.1.0 — Release Notes

Hardened updater & uninstaller safety, tray overflow & right-click menu styling,
dark-only high-contrast UI, single widget preview stage with customizable GitHub
Contributions profile, and ~1,400 lines of dead code removed.

## Highlights

- **Safety & Updater Hardening:** Blocks HTTPS → HTTP redirects on all WinHTTP requests via a shared client helper, downloads installers into a fresh per-run temp subfolder and re-verifies SHA-256 right before launch, restricts `KRACK_UPDATE_URL` HTTP overrides to debug builds, fails closed on corrupt `static-restore.json` and `EnumProcesses` failures during uninstall, schedules locked DLLs for delete-on-reboot, preserves `welcome-state.json` on keep-data uninstall, and replaces command-line `/select,"..."` in Shelf Reveal with `SHOpenFolderAndSelectItems`.
- **Desktop & UI Polish:** Styles Windows 11 tray overflow and `MenuFlyout` context menus (plus Win10 `NotifyIconOverflowWindow` and `#32768` menus) to match the active Taskbar finish, locks monochrome Dark UI with crisp high-contrast ON/OFF switches and bordered buttons, eliminates nav slide stutter and double-pill hover collisions.
- **Widgets:** Removes the duplicate preview window, syncs active/catalog previews cleanly, and removes the hardcoded GitHub profile default so each user connects their own `@username` or GitHub URL (`#65`).
- **Cleanup:** Deleted ~1,200+ lines of unused v4 widget backends/parsers, duplicate WinHTTP loops, and a dead legacy config migration branch.

## What Is Included

- `KRACK.exe` — Minimalist `#0B0B0B` Direct2D studio app with `--uninstall`. Exits completely (`0 MB`) when closed.
- `KRACK.Runtime.exe` — Headless live wallpaper, Dynamic Island, Taskbar/Start/Explorer/Panels & Widgets runtime.
- `KRACK.TaskbarTap.dll` — Windows 11 Explorer XAML visual helper.
- `KRACK-1.1.0-Setup.exe` — Per-user monochrome Setup Wizard embedding the SHA-256 verified script-free portable package.
