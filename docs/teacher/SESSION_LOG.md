# Session Log

This file is append-only. Use `SESSION_TEMPLATE.md` for new entries.

## 2026-07-11 — Scaffold generator — S00

- **Objective:** Create a learning-first Rust repository that Claude and Codex can share.
- **Nick implemented:** No emulator code yet.
- **Teacher covered:** Repository structure, teaching boundary, vertical-slice roadmap, state and handoff protocol.
- **Files changed:** Initial scaffold.
- **Verification:** File and shell-script checks completed. Rust build was not run because Rust was unavailable in the scaffold-generation environment.
- **Demo/evidence:** The repository and ZIP were generated; source remains intentionally minimal.
- **Decisions:** Rust host is recorded as proposed/accepted-for-scaffold. The 65C02-compatible guest architecture remains proposed until Nick reviews S00.
- **Bugs or debt:** Local `cargo` verification remains outstanding.
- **Blockers:** None known.
- **Learning check:** Not yet performed.
- **Exact next action:** Nick opens S00, reviews the proposed ADRs, and runs `./scripts/verify.sh` locally.

## 2026-07-11 — Claude (teacher) — S00 close-out

- **Objective:** Verify the scaffold on Nick's machine, accept the baseline ADRs, and land the first commit to complete S00.
- **Nick implemented:** No emulator code (S00 is verification + decisions). Ran `./scripts/verify.sh`; initialized git and created initial commit `0d99d74`.
- **Teacher covered:** Evidence-over-prose discipline, the teacher/source-editing boundary, ADR tradeoffs (65C02 vs 8086 vs custom CPU), and why a green baseline should precede the first commit.
- **Files changed:** ADR-0001 + ADR-0002 status → Accepted; `PROJECT_STATE.md` (evidence, slice board, frontmatter, active slice → S01); this log.
- **Verification:** `./scripts/verify.sh` PASS — fmt + clippy clean, `scaffold_exposes_project_identity` ok, cargo 1.95.0. `git status --short` clean at `0d99d74`.
- **Demo/evidence:** Gate green; baseline commit `0d99d74` recorded.
- **Decisions:** ADR-0001 (Rust host) accepted. ADR-0002 (65C02-compatible baseline) accepted. Memory map (S02) and guest-firmware origin (S03) remain open.
- **Bugs or debt:** None.
- **Blockers:** None.
- **Learning check:** Nick correctly stated the boundary — the teacher may not edit `crates/`/`guest/`/`tools/` without explicit permission to implement.
- **Exact next action:** Begin S01 — Nick predicts the minimal `Machine` heartbeat state, then defines the struct plus a single `step` operation in `crates/rb65-core`.

## 2026-07-12 — Claude (teacher) — S01 Deterministic machine heartbeat

- **Objective:** Build a deterministic `Machine` heartbeat: minimal state, one explicit `step`, proven-identical replay, deliberate overflow behavior, and a runner demo.
- **Nick implemented:** `Machine` struct (`steps: u64`, `overflowed: bool`, private fields), `new`, `step`, `steps()`/`overflowed()` accessors, saturate-and-latch overflow with **exceed** semantics, `///` doc comment + doctest, 7 unit tests; `rb65-runner` deterministic step-count demo.
- **Teacher covered:** test-first ordering (red/green), doc-comment anatomy + doctests, doc-vs-code drift, boundary-pair tests, reach-vs-exceed overflow contract, core-vs-host-adapter boundary; plus a rust-analyzer `inactive-code` tooling detour.
- **Files changed:** `crates/rb65-core/src/machine/mod.rs`, `crates/rb65-runner/src/main.rs`.
- **Verification:** `./scripts/verify.sh` PASS — fmt + clippy clean; 7 unit + 1 integration + 1 doctest green. `cargo run -p rb65-runner` → `Steps: 100, Overflowed?: false`.
- **Demo/evidence:** Deterministic runner output; overflow latch + saturation tested on both sides of the ceiling.
- **Decisions:** Overflow policy = Flag (saturate value + latched bool) with **exceed** semantics — the latch trips only when a step is requested at `u64::MAX`. Recorded in the `step()` doc comment.
- **Bugs or debt:** S01 work not yet committed. First `step()` `overflowed` guard is technically redundant (kept for explicit intent).
- **Blockers:** None.
- **Learning check:** PASS — Nick explained that host-facing concerns (I/O, graphics, filesystem, clock cadence) belong in adapters; leaking them into the core breaks the determinism invariant.
- **Exact next action:** Begin S02 — decide and document the memory map, then represent RAM + ROM explicitly and test region boundaries.

## 2026-07-12 — Claude (teacher) — S02 RAM, ROM, and address bus

- **Objective:** Model a 16-bit address bus over fixed RAM and ROM with correct region decoding, a documented ROM-write policy, and boundary coverage.
- **Nick implemented:** `Bus` struct (`ram`/`rom` arrays sized from `ROM_BASE`), `new`/`Default`, `read`/`write` with single-threshold decode, silent-ignore ROM writes; boundary tests at all four region edges, all-byte-values round-trip, ROM image-load test; `rb65-runner` bus diagnostic.
- **Teacher covered:** memory-map constraints (zero/stack pages, vectors), ROM-write policy tradeoffs, clippy catching a real always-true decode bug, unsigned lower bounds / absurd comparisons, magic-number → named constant (associated vs module-level const scope), u16/usize typing and the `u16::MAX` boundary, a stale-observation bug in the diagnostic (`#[must_use]` connection), boundary-value analysis + equivalence partitioning.
- **Files changed:** `crates/rb65-core/src/bus/mod.rs`, `crates/rb65-runner/src/main.rs`, `docs/decisions/ADR-0004-initial-memory-map.md`.
- **Verification:** `./scripts/verify.sh` PASS — fmt + clippy clean, workspace tests green. `cargo run -p rb65-runner` shows RAM round-trip (67), ROM read (`0xEA`), ROM write refused (`0xEA` after).
- **Demo/evidence:** Runner diagnostic proves RAM mutability, ROM immutability, and correct decode via real (re-read) observations.
- **Decisions:** ADR-0004 accepted — RAM `0x0000–0x7FFF`, ROM `0x8000–0xFFFF`, silent-ignore ROM writes, fully mapped (no MMIO hole yet).
- **Bugs or debt:** S02 work not yet committed/merged (branch `slice/S02-ram-rom-and-address-bus`). Minor: `new` param type still literal `[u8; 0x8000]`. Deferred MMIO addressing reopens the fully-mapped layout in S03.
- **Blockers:** None.
- **Learning check:** PASS — Nick explained boundary-value testing and why uniform decode logic makes boundary coverage sufficient (mid-region special cases would need their own tests).
- **Exact next action:** Begin S03 — decide the UART MMIO address (reopening the reserved-region question), then define CPU reset state and the minimal opcode subset for the one-byte ROM.
