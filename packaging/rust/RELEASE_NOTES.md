# KRACK 2.2.0 — Release Notes

Dynamic Island overhaul (`Edge` hover/click reveal, live idle state, fullscreen-only auto-hide),
native `4K` (`3840×2160`) wallpaper support, sequential widget numbering (`#1`–`#17`), and
Windows 11 File Explorer & Desktop modern right-click menu styling (`TAP_SHARED_VERSION = 55`).

## Highlights

- **Dynamic Island Overhaul:** Returns `IslandState::Idle` when nothing is active, reveals cleanly on hover or click across a `12 DIP` `Edge` trigger strip (with stronger translucent indicator), hides only on fullscreen apps or `hide_apps` instead of any normal desktop window, and fixes the expanded preview caption overlap in Studio.
- **4K Wallpaper Support:** Raises the live video, swapchain, still preloader, and optimizer budgets up to `3840×2160` (`4K`) and removes the terminal `"4k"` rejection in `krack-runtime` (while keeping `Modern` fallback tiers at `1440p` when needed).
- **Sequential Widget Numbering (`#1`–`#17`):** Renumbers the curated `WIDGET_CATALOG` cleanly from `1` through `17` while keeping every saved `slug` intact for upgrade-safe `widgets.json` compatibility.
- **Win11 Explorer & Desktop Context Menus (`TAP_SHARED_VERSION = 55`):** Classifies `MenuFlyoutPresenter`, `CommandBarFlyoutCommandBar`, `PopupBorder`, `OverflowPopupBackground`, `MenuFlyoutBorder`, `CommandBarFlyoutBackground`, and flyout-parented `BackgroundBorder` nodes in `crates/krack-taskbar-tap/src/explorer.rs` with legible translucent fills and rounded rims (even at `0%` window opacity).

## What Is Included

- `KRACK.exe` — Minimalist `#0B0B0B` Direct2D studio app with `--uninstall`. Exits completely (`0 MB`) when closed.
- `KRACK.Runtime.exe` — Headless live wallpaper, Dynamic Island, Taskbar/Start/Explorer/Panels & Widgets runtime.
- `KRACK.TaskbarTap.dll` — Windows 11 Explorer XAML visual helper (`v55`).
- `KRACK-2.2.0-Setup.exe` — Per-user monochrome Setup Wizard embedding the SHA-256 verified script-free portable package.
