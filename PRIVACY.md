# Privacy

No accounts, analytics, telemetry, or automatic crash-report uploads. Playback, settings, library metadata, cached stills, and diagnostics stay local under `%LOCALAPPDATA%\KRACK`.

## Outbound Network Requests

- **Update checks (automatic):** Queries `https://api.github.com/repos/Sarthaksenpai7xd/KRACK-LIVE/releases/latest` at startup and every 6 hours to check for newer releases and verify `SHA256SUMS.txt`.
- **Optional widgets (only when added):**
  - `#9 Weather & Wind` queries `geocoding-api.open-meteo.com` and `api.open-meteo.com` for the configured location.
  - `#16 GitHub Contributions` queries `https://github.com/users/<username>/contributions` for the configured username.
- **Optional Web / YouTube wallpapers & links:** Loaded only when explicitly configured or clicked, using the system Microsoft Edge WebView2 Runtime or default browser. Explicitly selected network/UNC media paths may trigger standard Windows network access.

## Data Inspection & Removal

Window policies inspect window identities, geometry, visibility, and foreground state only; KRACK does not capture typed text or record the screen. Diagnostics may contain local paths, monitor identifiers, and process/window/hardware metadata — review before sharing publicly.

Closing the UI exits `KRACK.exe` completely while `KRACK.Runtime.exe` stays in the tray until **Restore** or exit. Uninstall lets you either keep your settings and library (default) or delete all data under `%LOCALAPPDATA%\KRACK`; Setup **Clean install** also deletes all data under `%LOCALAPPDATA%\KRACK`.
