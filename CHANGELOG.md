# Changelog

## 2.2.1 — Clean Install Full Wipe & Shell WinUI 3 Attach

- **True Clean Install (`tools/krack/SetupWizard.cs`):** Removed the `Library` and `posters` skip from `ClearAppDataForCleanInstall` so Clean Install wipes everything under `%LOCALAPPDATA%\KRACK` (matching Clean Uninstall), and updated the checkbox description accordingly.
- **Win11 Shell WinUI 3 Attach (`crates/krack-win/src/explorer.rs`):** Included `shell_pid` in `open_pids` via `merge_explorer_target_pids` so the WinUI 3 Explorer helper attaches to the shell `explorer.exe` host (`Progman` / `XamlExplorerHostIslandWindow_WASDK` / `Microsoft.UI.Content.PopupWindowSiteBridge`) even when no `CabinetWClass` File Explorer window is open.

## 2.2.0 — Dynamic Island Overhaul, 4K Wallpapers, `#1–#17` Widgets & Win11 Context Menus

- **Dynamic Island Overhaul (`krack-win/src/top_bar.rs`, `krack-ui/src/render.rs`):**
  - Returned `IslandState::Idle` instead of `IslandState::Hidden` when no content is active so the idle pill and `Edge` (`auto-reveal`) mode render properly.
  - Raised `AUTO_REVEAL_STRIP_H_DIP` to `12.0`, bumped the Edge pill indicator alpha (`0.28 → 0.38`), and enabled hover/click reveal on the Edge strip even while idle.
  - Removed the `external_app_active` hide check so the Island hides automatically on fullscreen apps (`hidden_for_fs`) or user-listed `hide_apps` rather than whenever a normal window has focus.
  - Hidden the `"Hover or click top center to glide open"` preview caption while the expanded preview card is shown to fix text overlap.
- **4K (`3840×2160`) Wallpaper Support (`krack-media`, `krack-core`, `krack-runtime`):**
  - Raised `video_within_live_budget`, `adaptive` `Quality` / `Modern lvl == 0` swapchain caps, `optimizer` non-efficient tier, and `preloader::read_still` to `3840×2160` (`4K`) and removed the terminal `"4k"` rejection in `controller.rs`.
- **Sequential Widget Numbering (`krack-core/src/widgets.rs`, `krack-win/src/widget_providers_v4.rs`):**
  - Renumbered the 17 curated desktop widgets sequentially (`#1`–`#17`), preserving every `slug` unchanged for upgrade-safe `widgets.json` configs.
- **Win11 File Explorer & Desktop Modern Context Menus (`TAP_SHARED_VERSION = 55`):**
  - Added `ContextMenuControl` and `ContextMenuBorder` classification in `crates/krack-taskbar-tap/src/explorer.rs` for `MenuFlyoutPresenter`, `CommandBarFlyoutCommandBar`, `PopupBorder`, `OverflowPopupBackground`, `MenuFlyoutBorder`, `CommandBarFlyoutBackground`, and flyout-parented `BackgroundBorder` nodes, with legible translucent fills (`explorer_context_menu_colors`) and rounded corners even when Explorer opacity is `0%`.

## 2.1.0 — Security Hardening, Uninstall/TAP Reliability & Dead-Code Cleanup

- **CI, Packaging & Installer Safety:**
  - Passed workflow inputs and versions via `env:` variables in `.github/workflows/release.yml` instead of inline PowerShell `${{ ... }}` interpolation.
  - Enforced strict semver and safe root validation before `SetupWizard.cs` token substitution (`tools/krack/build-setup.ps1`) and made forbidden-file scanning recursive (`tools/krack/package-rust.ps1`).
  - Hardened `SetupWizard.cs` to fail closed on unreadable `static-restore.json`, check reparse points on custom install paths, and use atomic `File.Replace` / `File.Move` in `WriteAtomicUtf8`.
- **Uninstall & Startup Migrations (`os error 5` Fix):**
  - Updated `krack-win/src/uninstall.rs` so `purge_user_data_dir` clears read-only attributes via `SetFileAttributesW`, retries transient locks, moves locked `TapCache` / `WebView2Data` files to `%TEMP%`, handles remaining explorer-held DLL locks without half-uninstalled aborts, checks `MoveFileExW` return values before promising reboot cleanup, and moves the running `KRACK.exe` out to `%TEMP%` so unelevated install folders clean up cleanly.
  - Moved `ensure_startup_migrations()` (`krack-win/src/paths.rs`) out of `data_directory()` into explicit app/runtime launch paths protected by `Local\KRACK-Startup-Migrations`, stopped silently swallowing write failures or resetting corrupt `migration-state.json`, and added `data_directory_existing()` for uninstall.
- **WebView2 & URL Fetch Security:**
  - Isolated local `.html` wallpapers into `WebHost\LocalFile` with `COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_DENY_CORS` and cleared virtual host mappings when switching modes (`krack-win/src/webview.rs`).
  - Passed WebView2 autoplay flags via `ICoreWebView2EnvironmentOptions` without mutating process env vars concurrently or disabling `msSmartScreenProtection`.
  - Blocked loopback, private, link-local, `.localhost`/`.local`/`.internal`, non-443 ports, and HTTP redirects (`WINHTTP_OPTION_REDIRECT_POLICY_NEVER`) in `fetch_https_bytes` / `parse_https_fetch_url` (`krack-win/src/updates.rs`).
- **Explorer TAP & Shell Reliability (`TAP_SHARED_VERSION = 54`):**
  - Added `SharedAddrGuard` reader refcounting + wait barrier around `EXPLORER_SHARED_ADDR` unmap and atomic IAT slot updates in `crates/krack-taskbar-tap/src/explorer.rs`, plus `stride > 0 && stride >= w_px` bounds checking in `hook_ext_text_out`.
  - Made `WM_INITMENUPOPUP` / `WM_ENTERMENULOOP` reachable in `tray_subclass_proc`, cleared `applied_sig` on Smooth tray capsule toggle, keyed `build_smooth_backdrop_brush` factories by compositor pointer (`lib.rs`), cleared effect factories on `shell_panels.rs` cleanup, and added an odd/even seqlock on `TapBarMetricsSlot` (`taskbar.rs`).
- **Runtime, Audio, UI & Widgets:**
  - Fixed `WM_QUERYENDSESSION` / cancelled `WM_ENDSESSION` (`controller.rs`), deleted redundant `playlists::save_playlists` writes, signaled `swap_done` on session teardown, aborted swaps cleanly if `release_gpu` stays busy (`session.rs`), and restarted stopped audio workers with a 3 s cooldown (`audio.rs`).
  - Merged desktop `scale_pct`, `locked`, and `param` updates in Studio (`app.rs`), backed up corrupt desktop/widget JSON files instead of silently overwriting, and checked `ok == false` on all 6 `*-restore` IPC actions.
  - Isolated multi-instance `weather_card`, `github_heatmap`, and `process_monitor` widgets (`widgets.rs`, `widget_providers_v4.rs`), and removed ~1,800 lines of retired-widget dead code across `krack-core/src/widgets.rs`, `krack-win/src/widget_providers.rs`, and `shell_icons.rs`.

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
