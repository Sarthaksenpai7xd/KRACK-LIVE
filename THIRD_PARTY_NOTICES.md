# Third-Party Notices — KRACK

KRACK source code is licensed under the [MIT License](LICENSE).

## Rust & Runtime Dependencies

Release binaries are compiled on `x86_64-pc-windows-msvc` with the static C runtime (`+crt-static`) and do not bundle `msvcp140.dll`, `vcruntime140.dll`, or `WebView2Loader.dll`. Linked Rust crates (including `windows-rs`) retain their own licenses, listed in [packaging/rust/RUST_THIRD_PARTY_NOTICES.md](packaging/rust/RUST_THIRD_PARTY_NOTICES.md).

## Operating-System Components

Direct3D 11, Direct2D, DirectWrite, DXGI, Media Foundation, Windows Imaging Component (WIC), and the optional Microsoft Edge WebView2 Runtime are operating-system components and are not bundled with KRACK.

## Bundled Font Asset

- `crates/krack-win/assets/Anurati.otf` — Anurati font by Emmeran Richard, used for `#1 Mond Clock` / `#2 Mond Vertical Clock`. This asset retains its original author's font terms and is not relicensed under the MIT License; commercial redistribution requires permission or a license from the font author.
