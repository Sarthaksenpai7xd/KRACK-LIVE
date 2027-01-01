# Contributing to KRACK

## Prerequisites (Windows x64)

- **Windows 10 / 11 (x64)** with Direct3D 11 & Media Foundation
- **Rust toolchain** (`1.85+`, MSVC target — see [`rust-toolchain.toml`](rust-toolchain.toml))
- **Visual Studio Build Tools / Windows 11 SDK** and **.NET Framework 4** (`csc.exe` for `SetupWizard.cs`)

## Verification Gate

```powershell
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace -- --test-threads=4
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --release --workspace
```

When changing packaging or setup wizard code, run the end-to-end packaging check:

```powershell
$head = (git rev-parse HEAD).Trim()
$ver = '2.2.1'
./tools/krack/package-rust.ps1 -BinaryDirectory target\release -Destination "dist\dev\KRACK-$ver" -Version $ver
./tools/krack/build-setup.ps1 -PackageZip "dist\dev\KRACK-$ver-windows-x64.zip" -OutputExe "dist\dev\KRACK-$ver-Setup.exe"
./tools/krack/check-package.ps1 -PackageZip "dist\dev\KRACK-$ver-windows-x64.zip" -SetupExe "dist\dev\KRACK-$ver-Setup.exe" -ExpectCommit $head -ExpectVersion $ver
```

## Guidelines

- Keep `krack-core` free of direct Win32/COM calls so policy, widget, and optimizer logic remain unit-testable.
- Never commit build artifacts (`/target/`, `/dist/`), large media binaries, or signing credentials.
