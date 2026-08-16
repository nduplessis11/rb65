---
schema_version: 1
project: RB65
last_updated: 2026-08-16
active_slice: S03
active_lesson: docs/lessons/S03-reset-vector-to-one-uart-byte.md
status: IN_PROGRESS
student: Nick
implementation_language: Rust
last_verified_command: ./scripts/verify.sh
last_verified_result: PASS (2026-08-16)
---

# Project State

This is the canonical current-state document for Nick, Claude, and Codex. Update it only from observed evidence. The lesson files define acceptance criteria; this file records which one is active and what happened.

## Active slice

**S03 — Reset vector to one UART byte**

Status: `IN_PROGRESS`

Current objective: define CPU reset state, implement only the opcodes a one-byte ROM needs, map a serial data register in MMIO, capture transmitted bytes in a deterministic device buffer, and have the runner present the captured byte.

Active lesson: [`S03-reset-vector-to-one-uart-byte.md`](../lessons/S03-reset-vector-to-one-uart-byte.md)

### Implementation sequence progress

| # | Step | Status |
|---|---|---|
| 1 | Define CPU reset state | NOT_STARTED — `cpu/mod.rs` is still a doc comment only |
| 2 | Minimal opcode subset | NOT_STARTED |
| 3 | Map a serial data register | NOT_STARTED — address decided (ADR-0005, `$C500`); `Bus` decode not yet changed |
| 4 | Capture transmitted bytes deterministically | DONE (unwired) — `Serial` device + 3 tests, commit `f4820a3` |
| 5 | Runner presents the captured byte | NOT_STARTED |

### Active acceptance evidence

- [ ] Reset reads the vector from the documented addresses.
- [ ] The ROM reaches UART through normal bus writes.
- [ ] Unknown opcode behavior is explicit.
- [ ] The core stores bytes; host presentation is a separate concern.

No acceptance criterion is met yet. Step 4's device exists but nothing constructs it and no bus address reaches it, so criterion 4 is not demonstrable end to end.

| Evidence | Result | Date | Notes |
|---|---|---|---|
| `./scripts/verify.sh` | PASS | 2026-08-16 | fmt + clippy clean; workspace tests green including 3 new `Serial` unit tests. |
| ADR-0005 accepted | RECORDED | 2026-08-16 | Memory map frozen; UART data register at `$C500`; supersedes ADR-0004. |

## Completed slices

### S02 — RAM, ROM, and address bus — COMPLETE (2026-07-12)

- [x] RAM round-trips all byte values.
- [x] ROM reads return image bytes and writes follow the documented policy.
- [x] The first/last address of every region is tested.
- [x] No device abstraction is invented beyond current evidence.

| Evidence | Result | Date | Notes |
|---|---|---|---|
| `./scripts/verify.sh` | PASS | 2026-07-12 | fmt + clippy clean; workspace tests green (bus boundary + all-values round-trip + image-load tests). |
| Address decode | PASS | 2026-07-12 | `Bus` decodes RAM `0x0000–0x7FFF` / ROM `0x8000–0xFFFF`; tested at `0x0000/0x7FFF/0x8000/0xFFFF`. |
| ROM immutability | PASS | 2026-07-12 | ROM writes silently discarded (ADR-0004); verified by tests + runner diagnostic. |
| Runner diagnostic | PASS | 2026-07-12 | `cargo run -p rb65-runner` shows RAM round-trip 67, ROM read `0xEA`, ROM write refused (`0xEA` after). |
| Learning checkpoint | PASS | 2026-07-12 | Nick explained boundary-value analysis + equivalence partitioning (uniform decode → test the seams). |

### S01 — Deterministic machine heartbeat — COMPLETE (2026-07-12)

- [x] The same initial state and step count always produce the same result.
- [x] Core stepping does not read host time or sleep.
- [x] Overflow behavior is deliberate and tested.
- [x] Runner output demonstrates a requested deterministic step count.

| Evidence | Result | Date | Notes |
|---|---|---|---|
| `./scripts/verify.sh` | PASS | 2026-07-12 | fmt + clippy clean; workspace 7 unit + 1 integration + 1 doctest green. |
| Determinism test | PASS | 2026-07-12 | `two_machines_with_same_step_count_have_identical_steps`. |
| Overflow (exceed) tests | PASS | 2026-07-12 | `reaching_ceiling_does_not_overflow`, `stepping_at_ceiling_saturates_and_latches`, `latch_persists_once_set`. |
| Runner demo | PASS | 2026-07-12 | `cargo run -p rb65-runner` → `Steps: 100, Overflowed?: false`. |
| Learning checkpoint | PASS | 2026-07-12 | Nick explained core-vs-adapter boundary and the determinism-violation failure mode. |

### S00 — Foundation and local verification — COMPLETE (2026-07-11)

- [x] `git status` shows the expected initial scaffold.
- [x] `./scripts/verify.sh` passes on Nick's machine.
- [x] Nick can explain the teacher/source-editing boundary.
- [x] ADR-0001 (Rust host) accepted.
- [x] ADR-0002 (65C02-compatible baseline) accepted.
- [x] Initial commit hash recorded.

| Evidence | Result | Date | Notes |
|---|---|---|---|
| Rust workspace verification | PASS | 2026-07-11 | `./scripts/verify.sh` green: fmt + clippy clean, `scaffold_exposes_project_identity` passed. cargo 1.95.0. |
| Initial commit | RECORDED | 2026-07-11 | `0d99d74` — "Initial RB65 scaffold: workspace, docs, S00 baseline"; `git status --short` clean. |
| Boundary checkpoint | PASS | 2026-07-11 | Nick: teacher may not edit `crates/`/`guest/`/`tools/` without explicit permission. |

## Exact next action

Rework `crates/rb65-core/src/bus/mod.rs` to the ADR-0005 map: RAM `$0000–$BFFF`, MMIO `$C000–$CFFF`, unmapped `$D000–$DFFF`, ROM `$E000–$FFFF`. Route a write to `$C500` into an owned `Serial` device (passing the page offset, not the raw address), return `$00` for unmapped/not-yet-live reads (including `$C500`), and expose the device via a `bus.serial() -> &Serial` accessor. Cover the three new decode seams (`$BFFF/$C000`, `$CFFF/$D000`, `$DFFF/$E000`) plus `$C500` with boundary tests. Then define CPU reset state.

## Blockers

None known.

## Decisions awaiting Nick

- ADR-0001 (Rust host) accepted 2026-07-11.
- ADR-0002 (65C02-compatible baseline) accepted 2026-07-11.
- ADR-0004 (initial memory map: RAM `0x0000–0x7FFF`, ROM `0x8000–0xFFFF`, fully mapped) accepted 2026-07-12, **superseded by ADR-0005** 2026-08-16.
- ADR-0005 (frozen memory map with MMIO region; RAM `$0000–$BFFF`, MMIO `$C000–$CFFF`, unmapped `$D000–$DFFF`, ROM `$E000–$FFFF`; serial data at `$C500`; unmapped reads return `$00`) accepted 2026-08-16.
- Still open (S03): decide whether guest firmware begins in 65C02 assembly or a tiny temporary byte-array ROM builder. Nick's stated intent: 6502 assembly + BASIC as guest languages. Teacher recommendation: hand-assembled byte array for S03's ~5-byte ROM; revisit at S04 when a banner string and branches make hand-assembly painful.

## Recently changed files

S03 (branch `slice/S03-reset-vector-to-one-uart-byte`): `crates/rb65-core/src/devices/serial.rs` — `Serial` device with `transmit`/`transmitted` and 3 unit tests (commit `f4820a3`); not yet reachable from the bus. `docs/decisions/ADR-0005-frozen-memory-map-with-mmio.md` — new. `docs/decisions/ADR-0004-initial-memory-map.md` — status → Superseded. `docs/architecture/MEMORY_MAP.md` — Draft 0.1 → Frozen 1.0. `docs/lectures/S03-reset-vector-to-one-uart-byte.md` — conceptual lecture and worked execution trace; linked from the active lesson. `docs/PROJECT_STRUCTURE.md` — documents the new `docs/lectures/` path.

S02 (branch `slice/S02-ram-rom-and-address-bus`, merged): `crates/rb65-core/src/bus/mod.rs` — `Bus` with `ROM_BASE`-driven RAM/ROM decode, silent-ignore ROM writes, boundary + all-values round-trip + image-load tests. `crates/rb65-runner/src/main.rs` — bus diagnostic. `docs/decisions/ADR-0004-initial-memory-map.md`.

## Slice board

| ID | Vertical slice | Status | Exit direction |
|---|---|---|---|
| S00 | Foundation and local verification | COMPLETE | Toolchain verified; ADR-0001/0002 accepted; baseline commit 0d99d74. |
| S01 | Deterministic machine heartbeat | COMPLETE | Deterministic step counter with exceed-overflow latch; runner demo + gate green. |
| S02 | RAM, ROM, and address bus | COMPLETE | `Bus` with RAM/ROM decode, silent-ignore ROM writes (ADR-0004), boundary + round-trip tests, runner diagnostic. |
| S03 | Reset vector to one UART byte | IN_PROGRESS | Execute a minimal ROM through emulated CPU and serial hardware. |
| S04 | ROM banner loop | NOT_STARTED | Add indexed load and branch behavior to print a string. |
| S05 | Stack and subroutines | NOT_STARTED | Use JSR/RTS and a reusable ROM print routine. |
| S06 | ALU and flags checksum demo | NOT_STARTED | Implement arithmetic/flags and run a visible checksum ROM. |
| S07 | Addressing modes and memory copy | NOT_STARTED | Exercise the planned addressing-mode matrix. |
| S08 | Interrupts and CPU confidence gate | NOT_STARTED | Support IRQ/NMI and pass the selected CPU test suite. |
| S09 | Host debugger | NOT_STARTED | Step, trace, inspect, and break without changing guest behavior. |
| S10 | Text video hardware | NOT_STARTED | Render text VRAM into a host-visible frame. |
| S11 | ROM console driver | NOT_STARTED | Implement cursor, newline, and scrolling in guest software. |
| S12 | Raw keyboard input | NOT_STARTED | Deliver make/break events through an MMIO queue. |
| S13 | Timer and interrupt controller | NOT_STARTED | Drive a deterministic guest tick through IRQ dispatch. |
| S14 | PIO disk sector I/O | NOT_STARTED | Read one raw 512-byte sector through MMIO. |
| S15 | Boot sector and stage-two loader | NOT_STARTED | Boot code from the emulated disk rather than embedded ROM. |
| S16 | Kernel handoff and console ownership | NOT_STARTED | Transfer control and device ownership to the kernel. |
| S17 | Block cache and read-only RFS-1 | NOT_STARTED | Mount and read files from a simple filesystem. |
| S18 | Shell with ls and cat | NOT_STARTED | Expose filesystem behavior through an interactive shell. |
| S19 | Writable RFS-1 and fsck | NOT_STARTED | Create/write/delete files and validate allocation chains. |
| S20 | RBX1 executable loader | NOT_STARTED | Load and run a native guest program. |
| S21 | Graphics mode | NOT_STARTED | Draw a deterministic indexed-color framebuffer demo. |
| S22 | Programmable sound | NOT_STARTED | Generate deterministic tone/noise state and host samples. |
| S23 | Self-hosting and version-one release | NOT_STARTED | Run a guest-side language/tool and freeze the v1 spec. |

Allowed status values: `NOT_STARTED`, `READY`, `IN_PROGRESS`, `BLOCKED`, `REVIEW`, `COMPLETE`.

## State-update checklist

At the end of each work session:

- update the active status and evidence,
- list commands actually run and their results,
- record files changed by Nick,
- record accepted decisions and debt,
- set one exact next action,
- append an entry to `SESSION_LOG.md`.
