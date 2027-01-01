# KRACK 2.2.1 — Release Notes

Patch release fixing Setup Wizard Clean Install full wipe and attaching the WinUI 3 Explorer
helper to the shell `explorer.exe` process so Windows 11 Desktop modern right-click menus are
covered even when no File Explorer window is open.

## Highlights

- **True Clean Install (`tools/krack/SetupWizard.cs`):** `ClearAppDataForCleanInstall` now wipes everything under `%LOCALAPPDATA%\KRACK` (including `Library/` and `posters/`), matching Clean Uninstall, with updated checkbox warning text.
- **Shell `explorer.exe` WinUI 3 Attach (`crates/krack-win/src/explorer.rs`):** Keeps `KRACK.TaskbarTap.dll`'s WinUI 3 helper attached to `shell_pid` (the host owning `Progman`, `XamlExplorerHostIslandWindow_WASDK`, and `Microsoft.UI.Content.PopupWindowSiteBridge` on Win11 Build 26300) even when no `CabinetWClass` window is open.

## What Is Included

- `KRACK.exe` — Minimalist `#0B0B0B` Direct2D studio app with `--uninstall`. Exits completely (`0 MB`) when closed.
- `KRACK.Runtime.exe` — Headless live wallpaper, Dynamic Island, Taskbar/Start/Explorer/Panels & Widgets runtime.
- `KRACK.TaskbarTap.dll` — Windows 11 Explorer XAML visual helper (`v55`).
- `KRACK-2.2.1-Setup.exe` — Per-user monochrome Setup Wizard embedding the SHA-256 verified script-free portable package.
