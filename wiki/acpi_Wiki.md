# SigmaOS-acpi Component Wiki

ACPI table parsing primitives for SigmaOS

## Component contract

- See `COMPONENT.toml` for the machine-readable contract (`provides`, `depends_on`, maturity).

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

- Run the build/test/lint gates documented in `AGENTS.md` and `README.md`
  before committing (e.g. `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` for Rust crates).
- Agents must read `.agents/skills/sigmaos-acpi-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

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

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
