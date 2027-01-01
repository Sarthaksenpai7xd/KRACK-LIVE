# Install KRACK 2.2.0

Builds without a trusted Authenticode signature are unsigned. Compare SHA-256
digests against SHA256SUMS.txt or package.json before installing.

## Install and use

1. Run `KRACK-2.2.0-Setup.exe` for the guided per-user installer, OR extract the
   pure native, script-free ZIP and launch `KRACK.exe` directly for portable
   use (keep `KRACK.Runtime.exe` beside it). No `.cmd`/`.ps1` scripts or
   administrator rights are required.
2. Add a local supported video (up to `4K / 3840×2160`), GIF, image, or Web/YouTube
   URL, pick your output & framing, and click **Apply**. Use **Auto-Rotate** in
   Library to cycle wallpapers automatically.
3. Close the window anytime to leave only the background runtime active (`0 MB`
   UI footprint). **Pause/Resume** preserves playback; **Restore** exits the
   runtime cleanly.

**Start with Windows** creates one per-user Task Scheduler logon task
(`"KRACK Startup"`) invoking `KRACK.Runtime.exe --autostart` with normal user
privileges and zero UI launch.

## Upgrade and uninstall

Updates are delivered directly from `Sarthaksenpai7xd/KRACK-LIVE` GitHub Releases via
`KRACK-*-Setup.exe --auto-update` with SHA-256 verification. Previous wallpaper
state, library, and settings under `%LOCALAPPDATA%\KRACK` are preserved
automatically. Uninstall from Windows Settings > Apps or `KRACK.exe --uninstall`.

## Package integrity

Every file listed in `package.json` includes a recorded SHA-256 digest (zero
bundled scripts). Verify the installer payload standalone with
`KRACK-2.2.0-Setup.exe --verify-payload`.
