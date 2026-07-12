---
schema_version: 1
project: RB65
last_updated: 2026-07-12
active_slice: S02
active_lesson: docs/lessons/S02-ram-rom-and-address-bus.md
status: READY_FOR_STUDENT
student: Nick
implementation_language: Rust
last_verified_command: ./scripts/verify.sh
last_verified_result: PASS (2026-07-12)
---

# Project State

This is the canonical current-state document for Nick, Claude, and Codex. Update it only from observed evidence. The lesson files define acceptance criteria; this file records which one is active and what happened.

## Active slice

**S02 — RAM, ROM, and address bus**

Status: `READY_FOR_STUDENT`

Current objective: represent fixed RAM and ROM explicitly across a 16-bit address space, implement byte read/write with correct region decoding and a documented ROM-write / unmapped-region policy, and test both sides of every region boundary.

Active lesson: [`S02-ram-rom-and-address-bus.md`](../lessons/S02-ram-rom-and-address-bus.md)

### Active acceptance evidence

- [ ] RAM round-trips all byte values.
- [ ] ROM reads return image bytes and writes follow the documented policy.
- [ ] The first/last address of every region is tested.
- [ ] No device abstraction is invented beyond current evidence.

## Completed slices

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

Begin S02. First: decide and document the memory map (RAM / ROM / reserved regions across the 16-bit address space) before any address-decode code is written. Then represent RAM and ROM explicitly in `crates/rb65-core` and test both sides of every region boundary.

## Blockers

None known. Rust toolchain availability on Nick's machine has not yet been verified.

## Decisions awaiting Nick

- ADR-0001 (Rust host) accepted 2026-07-11.
- ADR-0002 (65C02-compatible baseline) accepted 2026-07-11.
- Still open (S02): accept or revise the proposed memory map before address-bus code is written.
- Still open (S03): decide whether guest firmware begins in 65C02 assembly or a tiny temporary byte-array ROM builder.

## Recently changed files

S01 (uncommitted): `crates/rb65-core/src/machine/mod.rs` — `Machine` struct, `step`, accessors, exceed-overflow latch, `///` doc + doctest, 7 unit tests. `crates/rb65-runner/src/main.rs` — deterministic step-count demo. Ready to commit as the S01 baseline.

## Slice board

| ID | Vertical slice | Status | Exit direction |
|---|---|---|---|
| S00 | Foundation and local verification | COMPLETE | Toolchain verified; ADR-0001/0002 accepted; baseline commit 0d99d74. |
| S01 | Deterministic machine heartbeat | COMPLETE | Deterministic step counter with exceed-overflow latch; runner demo + gate green. |
| S02 | RAM, ROM, and address bus | READY | Model address decoding and read/write invariants. |
| S03 | Reset vector to one UART byte | NOT_STARTED | Execute a minimal ROM through emulated CPU and serial hardware. |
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
