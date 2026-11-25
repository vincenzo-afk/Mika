# Decisions

## ADR-0001: Pin core Rust crate versions and toolchain targets
- **Date:** 2026-11-25  **Status:** accepted
- **Context:** `docs/02` and `docs/09` specify minimum versions (`Rust >= 1.80`, `UniFFI >= 0.28`), and Phase 0 verified `rustc 1.97.1`, `cactus-rs 0.3.0` (MSRV 1.85), and `uniffi 0.32.2` on crates.io.
- **Decision:** Pin `edition = "2021"`, `rust-version = "1.85"`, `uniffi = "0.32.2"`, `cactus-rs = "0.3.0"` (optional feature in `mika-models`), `serde = "1"`, `serde_json = "1"`, `schemars = "0.8"`, `thiserror = "2"`, `crossbeam-channel = "0.5"`.
- **Consequences:** All Rust crates compile cleanly on the host toolchain (`rustc 1.97.1`) and remain compatible with `cactus-rs`.
- **Alternatives considered:** Using `uniffi 0.28`; `0.32.2` is the current stable release on crates.io.

## ADR-0002: Proceed with PC-executable Phase 1–2 Rust core using trait + mock backends while T0.2–T0.4 await weights/device
- **Date:** 2026-11-25  **Status:** accepted
- **Context:** `T0.2`/`T0.3` require downloading model weights, and `T0.4` requires Android SDK/NDK and a physical arm64 phone (not present on this host). Per `AGENTS.md` §3 rule 3 and `docs/02` ("Phases 1–2 run on PC via `mika-cli` (Rust only) — no Android needed"), all Rust core crates (`mika-actions`, `mika-pruner`, `mika-models` traits + mock, `mika-core`, `mika-cli`) can be built and rigorously tested on PC without Cactus binaries or Android hardware.
- **Decision:** Build and test Phase 1 and Phase 2 Rust crates (`mika-actions`, `mika-models` traits + mock backend, `mika-pruner`, `mika-core`, `mika-cli`) behind `mika-models` traits, keeping `cactus` behind an optional Cargo feature until T0.2–T0.4 are completed on target hardware/with weights.
- **Consequences:** Zero fake data in release; clean separation of model traits from engine logic; full unit/integration test coverage on PC.
- **Alternatives considered:** Stalling all development until a physical Android phone and weights are attached. Rejected per `AGENTS.md` §2 ("Do not stall") and §5.

## ADR-0003: Default wake phrase and target device defaults
- **Date:** 2026-11-25  **Status:** accepted
- **Context:** `docs/16` lists open questions with recommended defaults (target arm64 >= 6 GB RAM, wake phrase "hey mika", sideload/F-Droid distribution, no on-device free-form text generator).
- **Decision:** Adopt all `docs/16` defaults: wake phrase `"hey mika"` (matching `schemas/engine-config.schema.json`), arm64 >= 6 GB RAM, offline-first sideload/F-Droid distribution, no free-form reply generation in v1.
- **Consequences:** Consistent with `schemas/engine-config.schema.json` and `AGENTS.md` §3 rules 5 and 12.
- **Alternatives considered:** Customizing wake phrase or adding an LLM; deferred to future ADRs if needed.

