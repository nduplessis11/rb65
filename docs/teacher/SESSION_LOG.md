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

## 2026-08-16 — Claude (teacher) — S03 memory map decision

- **Objective:** Resolve the blocking S03 question — where the UART serial data register lives — and settle the conflict between accepted ADR-0004 and `MEMORY_MAP.md` Draft 0.1.
- **Nick implemented:** No new code this session. Prior S03 work reviewed: `Serial` device (`transmit`/`transmitted` + 3 unit tests, commit `f4820a3`), built leaf-first and not yet wired to the bus.
- **Teacher covered:** Why YAGNI applies to internal abstractions but not to published contracts — an address map binds firmware link addresses, ROM image size, `Bus::new`'s type, and every future device offset, so its change cost is at a global minimum while `guest/` is empty and rises monotonically. Options weighed: freeze the Draft 0.1 skeleton vs. minimal carve-out vs. decode-priority overlay; `$00` vs. open bus vs. fault for unmapped reads.
- **Files changed:** `docs/decisions/ADR-0005-frozen-memory-map-with-mmio.md` (new), `docs/decisions/ADR-0004-initial-memory-map.md` (→ Superseded), `docs/decisions/README.md` (index), `docs/architecture/MEMORY_MAP.md` (Draft 0.1 → Frozen 1.0), `PROJECT_STATE.md`, this log.
- **Verification:** `./scripts/verify.sh` PASS — fmt + clippy clean, workspace tests green including the 3 `Serial` tests. Working tree clean at `f4820a3` before doc edits.
- **Demo/evidence:** No new observable demo. S03's demo still requires bus decode, CPU reset, and the runner.
- **Decisions:** ADR-0005 accepted — RAM `$0000–$BFFF`, MMIO `$C000–$CFFF`, unmapped `$D000–$DFFF`, ROM `$E000–$FFFF`; serial data register at `$C500`; unmapped/reserved reads return `$00` and writes are discarded; devices receive page offsets, not raw addresses; region boundaries frozen. Supersedes ADR-0004, whose own revisit trigger fired.
- **Bugs or debt:** `PROJECT_STATE.md` had drifted (said `READY_FOR_STUDENT` after S03 code landed) — corrected to `IN_PROGRESS` with a step-by-step progress table. Unmapped reads returning `$00` silently absorb a class of guest bug until S09 can trap them. Guest-firmware origin (assembly vs. byte array) still open; recommendation recorded for S03, decision due at S04.
- **Blockers:** None.
- **Learning check:** Not performed this session — S03's checkpoint (trace every state transition from reset to the host-visible byte) is not yet answerable, since reset and the CPU do not exist.
- **Exact next action:** Nick reworks `crates/rb65-core/src/bus/mod.rs` to the ADR-0005 map, routes `$C500` writes into an owned `Serial` device by page offset, returns `$00` for unmapped reads, and adds boundary tests at the three new decode seams plus `$C500`.

## 2026-08-16 — Codex (teacher) — S03 lecture

- **Objective:** Create a student-facing lecture for the active S03 lesson and place it in an appropriate documentation path.
- **Nick implemented:** No implementation changes this session.
- **Teacher covered:** The complete reset-to-output data path; little-endian reset-vector assembly; a five-byte `LDA`/`STA` ROM example; fetch/decode/execute and PC advancement; explicit unknown-opcode behavior; MMIO page routing; deterministic serial capture versus host presentation; layered test responsibilities and common failure modes.
- **Files changed:** `docs/lectures/S03-reset-vector-to-one-uart-byte.md` (new), `docs/lessons/S03-reset-vector-to-one-uart-byte.md` (lecture link), `docs/PROJECT_STRUCTURE.md` (lecture directory), `PROJECT_STATE.md`, this log.
- **Verification:** `git diff --check` PASS. `./scripts/verify.sh` PASS — fmt + clippy clean; 20 core unit tests, 1 integration test, and 1 doctest passed.
- **Demo/evidence:** Documentation-only work; no new S03 acceptance evidence and no acceptance checkbox changed.
- **Decisions:** Lectures live in `docs/lectures/`; concise slice definitions and acceptance criteria remain in `docs/lessons/`.
- **Bugs or debt:** None introduced. The lecture explicitly leaves the CPU error type and otherwise-unspecified reset register values as implementation/documentation decisions rather than inventing contracts.
- **Blockers:** None.
- **Learning check:** Deferred until Nick works through the lecture and implements enough of the path to narrate the state transitions.
- **Exact next action:** Nick reworks `crates/rb65-core/src/bus/mod.rs` to the ADR-0005 map, routes `$C500` writes into an owned `Serial` device by page offset, returns `$00` for unmapped reads, and adds boundary tests at the three new decode seams plus `$C500`.
