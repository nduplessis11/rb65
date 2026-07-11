---
schema_version: 1
project: RB65
last_updated: 2026-07-11
active_slice: S00
active_lesson: docs/lessons/S00-foundation-and-local-verification.md
status: READY_FOR_STUDENT
student: Nick
implementation_language: Rust
last_verified_command: ./scripts/verify.sh
last_verified_result: PASS (2026-07-11)
---

# Project State

This is the canonical current-state document for Nick, Claude, and Codex. Update it only from observed evidence. The lesson files define acceptance criteria; this file records which one is active and what happened.

## Active slice

**S00 — Foundation and local verification**

Status: `READY_FOR_STUDENT`

Current objective: verify the scaffold on Nick's machine, establish the first clean commit, and accept or revise the proposed architecture decisions before emulator implementation begins.

Active lesson: [`S00-foundation-and-local-verification.md`](../lessons/S00-foundation-and-local-verification.md)

### Active acceptance evidence

- [ ] `git status` shows the expected initial scaffold.
- [x] `./scripts/verify.sh` passes on Nick's machine.
- [ ] Nick can explain the teacher/source-editing boundary.
- [x] ADR-0001 (Rust host) is accepted or revised.
- [x] ADR-0002 (65C02-compatible baseline) is accepted or revised.
- [ ] The initial commit hash is recorded below.

### Evidence ledger

| Evidence | Result | Date | Notes |
|---|---|---|---|
| Scaffold generated | PASS | 2026-07-11 | Repository tree and ZIP created. |
| Shell syntax checks | PASS | 2026-07-11 | `bash -n` is part of artifact validation. |
| Rust workspace verification | PASS | 2026-07-11 | `./scripts/verify.sh` green: fmt + clippy clean, `scaffold_exposes_project_identity` passed. cargo 1.95.0. |
| Initial commit | NOT RECORDED | — | Add after local verification. |

## Exact next action

Initialize the git repository and create the initial scaffold commit, then record its hash in the evidence ledger. Remaining S00 checkpoint: Nick states, in his own words, when an AI teacher may edit implementation files.

## Blockers

None known. Rust toolchain availability on Nick's machine has not yet been verified.

## Decisions awaiting Nick

- ADR-0001 (Rust host) accepted 2026-07-11.
- ADR-0002 (65C02-compatible baseline) accepted 2026-07-11.
- Still open (S02): accept or revise the proposed memory map before address-bus code is written.
- Still open (S03): decide whether guest firmware begins in 65C02 assembly or a tiny temporary byte-array ROM builder.

## Recently changed files

Initial scaffold only. No emulator implementation exists yet.

## Slice board

| ID | Vertical slice | Status | Exit direction |
|---|---|---|---|
| S00 | Foundation and local verification | READY | Verify toolchain and accept/revise proposed ADRs. |
| S01 | Deterministic machine heartbeat | NOT_STARTED | Create a machine loop with deterministic step accounting. |
| S02 | RAM, ROM, and address bus | NOT_STARTED | Model address decoding and read/write invariants. |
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
