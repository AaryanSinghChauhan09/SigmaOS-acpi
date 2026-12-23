# SigmaOS-acpi

ACPI table parsing primitives for SigmaOS.

## Overview

`SigmaOS-acpi` — ACPI table parsing primitives for SigmaOS. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-acpi` parses ACPI tables used by Debian-track hardware detection:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-acpi`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] ACPI table parsing matches Debian `acpitool`/`acpidump` output formats on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `acpidump`/`iasl`/`acpica` stable releases and backport safe table-parsing semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every ACPI table type vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run acpi parsing tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible ACPI table output for deterministic hardware-profile fixtures.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
