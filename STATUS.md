# SigmaOS-acpi — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-acpi` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** ACPI table parsing primitives for SigmaOS.
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-acpi` · Version `0.1.0` · Kind `common_lib` · Category `Developer Tools`
- **Declared Maturity:** `Unspecified` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** Yes
- **Test Evidence:** 1 dedicated test file(s) under tests/
- **Next Milestone:** Tracked under `## What's next` below
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 4 source file(s), 614 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **CI Workflows:** `ci.yml`, `rust-validation.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-acpi.git` · Last Commit: `cae3222 (2026-12-08) docs: add AI-AGENT-STATUS.md (generated working/connection status + agent rules)` · Dirty Paths: 1

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** None declared
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (1, 0 unresolved):**
- `SigmaOS-system` -> Resolved to sibling `SigmaOS-system` (Maturity: `Implemented`, LOC: 535)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Bootloader, Kernel & Hardware Abstraction)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** systemd-boot & GRUB2 (boot slot & loader contracts); RAUC & Mender (atomic A/B rootfs & rollback counters); Redox OS & TockOS (safe-Rust OS/driver isolation).

- Enforce atomic state transitions (write-temp + fsync + rename) for boot slot metadata, BCD/BLS entries, and rollback counters.
- Never panic or unwrap on hardware/firmware/ACPI/PCI probe inputs; return explicit typed errors and degrade gracefully.
- Keep `#![forbid(unsafe_code)]` wherever possible; if hardware MMIO/FFI is ever required in isolated crates, document safety invariants.
- Include deterministic failure-path tests simulating power loss, corrupted slot headers, and automatic rollback.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Maintain `cargo test` / CI green status and keep `COMPONENT.toml` & `wiki/` synced with fleet changes.

### 4.2 Architecture & Feature Roadmap (Bootloader, Kernel & Hardware Abstraction)

1. Harden atomic boot-slot/state persistence with fsync barriers, checksummed headers, and deterministic rollback counters (RAUC/systemd-boot pattern).
2. Add QEMU/OVMF hardware-in-the-loop and fault-injection tests covering corrupted metadata and partial-write recovery.
3. Integrate cleanly with `SigmaOS-system` and `SigmaOS-ISO` boot profiles for end-to-end verified boot.

### 4.3 Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-acpi` parses ACPI tables used by Debian-track hardware detection:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-acpi`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] ACPI table parsing matches Debian `acpitool`/`acpidump` output formats on trixie.

### 4.4 Maintenance & R&D (Debian-like stability)

- Track Debian `acpidump`/`iasl`/`acpica` stable releases and backport safe table-parsing semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every ACPI table type vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run acpi parsing tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible ACPI table output for deterministic hardware-profile fixtures.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Test evidence:** GitHub Actions CI workflow present (.github/workflows)
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
