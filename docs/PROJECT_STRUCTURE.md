# Project Structure and Ownership

This document explains why each major path exists and when it should become active. Empty or documentation-only modules are deliberate; they reserve a clear home without pretending implementation exists.

```text
rb65-retro-computer/
├── AGENTS.md / CLAUDE.md     Entrypoints for Codex and Claude
├── AI_CONTEXT.md             Shared teacher rules
├── crates/
│   ├── rb65-core/            Deterministic machine state and behavior
│   │   └── src/
│   │       ├── machine/      Top-level ownership and step scheduling
│   │       ├── bus/          Address decoding, RAM, ROM, and MMIO routing
│   │       ├── cpu/          CPU state and instruction semantics
│   │       └── devices/      Serial, video, keyboard, timer, disk, sound
│   └── rb65-runner/          Host CLI/front-end adapters
├── guest/
│   ├── firmware/             Reset, monitor, boot ROM
│   ├── kernel/               Drivers, block layer, FS, loader, syscalls
│   └── userland/             Shell and programs
├── tools/                    Host image/build/inspection tools
├── docs/
│   ├── lessons/              Student-facing vertical slices
│   ├── lectures/             Conceptual teaching material for active lessons
│   ├── teacher/              State, evidence, review, handoff
│   ├── architecture/         Hardware contracts
│   ├── specs/                On-disk and executable contracts
│   ├── decisions/            Durable design rationale
│   ├── roadmap/              Order and agile process
│   └── tracking/             Debt and out-of-scope idea capture
├── disk-images/              Generated disk artifacts
└── rom-images/               Generated ROM artifacts
```

## Dependency direction

The intended host-side dependency direction is:

```text
rb65-runner  ──depends on──>  rb65-core
host adapters                deterministic state
```

`rb65-core` should not depend on a windowing, audio, terminal, or command-line framework. Those adapters may observe or feed the core through explicit interfaces. This keeps headless tests fast and deterministic.

Guest code depends only on the documented RB65 hardware/ABI. It must not link to or call Rust host internals.

## Path activation by slice

| Path | First expected work |
|---|---|
| `crates/rb65-core/src/machine/` | S01 |
| `crates/rb65-core/src/bus/` | S02 |
| `crates/rb65-core/src/cpu/` | S03 |
| `devices/serial.rs` | S03 |
| `devices/video.rs` | S10 |
| `devices/keyboard.rs` | S12 |
| `devices/timer.rs` | S13 |
| `devices/disk.rs` | S14 |
| `guest/firmware/` | S03 |
| `guest/kernel/` | S16 |
| `tools/fs-tools/` | S17/S19 |
| `guest/userland/` | S18/S20 |
| `devices/sound.rs` | S22 |

## Refactoring rule

Do not create a generic subsystem merely because a directory exists. Start concrete, gather at least two examples, then extract a common abstraction only when it removes demonstrated duplication or enforces a real invariant.
