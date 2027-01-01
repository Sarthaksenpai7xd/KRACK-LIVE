# KRACK 1.1.1 — Release Notes

Fixes Windows 11 system tray overflow and taskbar right-click `MenuFlyout`
styling so glass, blur, acrylic, clear, and obsidian themes apply cleanly to the
rounded popup cards with zero outer grey or black box.

## What Is Fixed

- **System Tray Overflow (`TAP_SHARED_VERSION = 52`):** Kept `Grid#OverflowRootGrid` and `TopLevelWindowForOverflowXamlIsland` transparent with zero border, and targeted the actual inner rounded card `Border#OverflowFlyoutBackgroundBorder` directly with the active taskbar `create_fill_brush` finish + crisp rim.
- **Taskbar Right-Click `MenuFlyout` (`TAP_SHARED_VERSION = 53`):** Added `MenuFlyoutPresenter` to the visual-tree subtree walk so its inner `Border` is always found, and kept `Xaml_WindowedPopupClass` clear (`DWMSBT_NONE` + `DWMWCP_DONOTROUND` + `SWCA(2, 2, 0)`) to remove the double-backdrop slab behind rounded XAML menus.

## What Is Included

- `KRACK.exe` — Minimalist `#0B0B0B` Direct2D studio app with `--uninstall`. Exits completely (`0 MB`) when closed.
- `KRACK.Runtime.exe` — Headless live wallpaper, Dynamic Island, Taskbar/Start/Explorer/Panels & Widgets runtime.
- `KRACK.TaskbarTap.dll` — Windows 11 Explorer XAML visual helper (`v53`).
- `KRACK-1.1.1-Setup.exe` — Per-user monochrome Setup Wizard embedding the SHA-256 verified script-free portable package.
