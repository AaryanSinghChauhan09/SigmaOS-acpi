# SigmaOS-acpi — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Kernel, Bootloader & Hardware Abstraction · **Maturity:** `Implemented`

## 1. Current State & Contract

- **Description:** ACPI table parsing primitives for SigmaOS.
- **Language / Scope:** `Rust` (2 source files, 536 non-empty LOC, 1 test files)
- **Provides:** `acpi-events`, `acpi-power-states`, `acpi-battery-telemetry`, `acpi-thermal-zones`, `power-management-model`
- **Depends On:** None declared
- **Test Evidence:** GitHub Actions CI workflow present (.github/workflows)

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-acpi` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** Arch/Linux LTS & hardened kernels, FreeBSD/OpenBSD kernel isolation, Redox/seL4 capability microkernel & Tock capsule patterns, systemd-boot/GRUB/Limine.
- **Debian / Stable Baseline:** Debian `linux-image` / `initramfs-tools` / GRUB2 `trixie` packaging & `usrmerge` layout
- **Cross-Distro Inspiration:** Arch `mkinitcpio`/UKI, CachyOS BORE/LTO scheduler tuning, Mint `mintdrivers`, Pop!_OS `kernelstub`/`system76-power`, and Gentoo `dist-kernel`
- **Domain Engineering Rule:** Validate partition UUIDs, kernel cmdlines, and initramfs hooks fail-fast; support swappable boot entries and power/GPU/scheduler profiles.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- Maintain test parity and close open OS parity gaps

### Phase 2 — Open-Source OS Parity & Hardening
- Verify swappable kernel/bootloader contract in `COMPONENT.toml` and `tools-sigmaos.sh`.
- Add deterministic parser/config validation tests (including malformed boot entries and failure paths).
- Document hardware/QEMU boot verification evidence in `STATUS.md` and `wiki/`.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
