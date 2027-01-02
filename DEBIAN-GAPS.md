# SigmaOS-draw — Gaps to Become a Complete Debian Linux Distribution Component

> **Component:** `SigmaOS-draw` · **Language:** `rust` · **Declared Status:** `Consolidated`
> **Description:** Simple raster drawing app

## Current Debian-Track Readiness Snapshot

- **`.deb` Builder (`scripts/build-deb.sh` / `debian/control`):** Present
- **Registered in `SigmaOS-pkgs-deb` (`trixie-sigmaos`):** Yes
- **`debian/` Packaging Metadata:** Present
- **Tests (`tests/` or inline):** Present
- **CI Workflows (`.github/workflows/`):** Present
- **Wiki Staging (`wiki/Home.md`):** Present
- **Rust Memory Safety:** Missing `#![forbid(unsafe_code)]`
- **Next Declared Milestone:** None declared

## Gaps to Fill for Full Debian Distribution Parity

- [ ] **Enforce `#![forbid(unsafe_code)]`:** Add `#![forbid(unsafe_code)]` to `src/lib.rs` and `src/main.rs`.
- [ ] **Clean-room `piuparts` & `autopkgtest` (DEP-8):** Verify install -> upgrade -> purge lifecycle in a clean `debian:trixie` chroot (`piuparts`) and add `debian/tests/control` smoke tests.
- [ ] **Reproducible build & multiarch parity:** Verify deterministic output with pinned `SOURCE_DATE_EPOCH` and cross-build parity for both `amd64` and `arm64`.

## References

- [SigmaOS Debian Edition & Packaging Guide](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Debian-Edition-And-Packaging-Guide)
- [SigmaOS Debian & Derivatives Gap Analysis](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Debian-And-Derivatives-Gap-Analysis)
- [SigmaOS-pkgs-deb Overlay](https://github.com/AaryanSinghChauhan09/SigmaOS-pkgs-deb)
- [SigmaOS-ISO Live & Installer](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO)
