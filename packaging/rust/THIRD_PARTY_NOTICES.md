# Packaged dependencies

This Rust release build does not ship Microsoft Visual C++ runtime DLLs or
installation scripts. The Rust MSVC targets are linked with the static C runtime
(`+crt-static`), and the package contains `KRACK.exe`, `KRACK.Runtime.exe`,
`KRACK.TaskbarTap.dll`, documentation, and package metadata.

Windows, Media Foundation, Direct3D 11, Direct2D, DirectWrite, Windows Imaging
Component, DXGI, and WebView2 Runtime are operating-system components, not
bundled codecs or runtimes. No original video wallpapers or media samples are
packaged.

Rust crates linked by the product are listed with their Cargo metadata licenses
in `RUST_THIRD_PARTY_NOTICES.md`. Those components retain their own terms.

KRACK source code is licensed under the MIT License (`LICENSE`). Bundled font
asset `Anurati.otf` (by Emmeran Richard) retains its original author's terms.
