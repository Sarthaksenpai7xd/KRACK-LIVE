# Known Limitations — KRACK

## Verification Scope

- Verified locally on Windows x64 (`cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, static-CRT release build, and Setup Wizard payload verification).
- Live Explorer desktop host parenting (`Progman`/`WorkerW`) requires an interactive desktop session with Windows Explorer running.

## Displays & Media

- Targets up to two unambiguous SDR displays up to `3840×2160` (`4K`). Higher-resolution videos exceeding `4K` can use static fallback or be downscaled via the Offline Optimizer (`Auto-Optimize`).
- If Windows Wallpaper fit is set to **Span**, static poster installation fails; **Apply** offers to switch Windows fit to **Fill**.
- Web / YouTube wallpapers require the system Microsoft Edge WebView2 Runtime.
- Releases without an Authenticode certificate remain unsigned; always compare SHA-256 digests against `SHA256SUMS.txt` or `.github/workflows/release.yml` logs.
