# Security Policy — KRACK

## Authentic Releases & Verification

Official releases are published at **https://github.com/Sarthaksenpai7xd/KRACK-LIVE/releases** and built directly from tagged commits by `.github/workflows/release.yml` with SHA-256 digests published in `SHA256SUMS.txt`.

Before running downloaded binaries:
1. Verify SHA-256 digests of `KRACK-<version>-Setup.exe` and `KRACK-<version>-windows-x64.zip` against `SHA256SUMS.txt`.
2. Verify embedded Setup payload integrity with `.\KRACK-<version>-Setup.exe --verify-payload`.

## Reporting a Vulnerability

Do not post exploit details or credentials in public issues. Report security issues via [GitHub Security Advisories](https://github.com/Sarthaksenpai7xd/KRACK-LIVE/security/advisories/new) or open a minimal inquiry in [GitHub Issues](https://github.com/Sarthaksenpai7xd/KRACK-LIVE/issues).
