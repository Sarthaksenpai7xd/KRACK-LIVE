# Install KRACK

## Download & Verify

Download official release assets from [GitHub Releases](https://github.com/Sarthaksenpai7xd/KRACK-LIVE/releases/latest):

- **`KRACK-<version>-Setup.exe`** — Guided monochrome per-user Setup Wizard (`%LOCALAPPDATA%\Programs\KRACK`). Supports optional **Clean install** when an existing install or app data folder is present.
- **`KRACK-<version>-windows-x64.zip`** — Standalone portable ZIP (`KRACK.exe`, `KRACK.Runtime.exe`, `KRACK.TaskbarTap.dll`).
- **`SHA256SUMS.txt`** — Authoritative SHA-256 checksums for release assets.

Verify a download in PowerShell:

```powershell
Get-FileHash .\KRACK-<version>-Setup.exe -Algorithm SHA256
.\KRACK-<version>-Setup.exe --verify-payload
```

## Automatic Updates

KRACK checks `https://api.github.com/repos/Sarthaksenpai7xd/KRACK-LIVE/releases/latest` at startup and every 6 hours in the runtime/tray service. Pushing a matching GitHub Release tag (`vX.Y.Z`) builds `KRACK-X.Y.Z-Setup.exe` + `SHA256SUMS.txt` via `.github/workflows/release.yml`, allowing existing installs to download, SHA-256 verify, and run `--auto-update` in-place while preserving `%LOCALAPPDATA%\KRACK`.

## Uninstall

Use Windows **Settings > Apps > KRACK**, or run:

```powershell
KRACK.exe --uninstall
```

The uninstall dialog lets you keep your settings and library (default) or delete all data in `%LOCALAPPDATA%\KRACK`. Silent flags: `--quiet` (keep data) and `--purge` (delete data).
