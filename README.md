# RB65 Retro Computer

RB65 is a learning-first, from-scratch retro computer project. The host emulator is written in Rust. The guest machine is intentionally small enough for one person to understand from reset vector to filesystem, while still supporting display, keyboard, timers, storage, a kernel, a shell, graphics, and sound.

Nick writes the implementation. Claude and Codex act as teachers: they explain concepts, review work, propose tests, and help maintain the project state without taking over the coding unless explicitly asked.

## Start here

1. Read [`docs/START_HERE.md`](docs/START_HERE.md).
2. Read [`docs/teacher/PROJECT_STATE.md`](docs/teacher/PROJECT_STATE.md).
3. Review the proposed architecture decisions in [`docs/decisions/`](docs/decisions/README.md).
4. Run `./scripts/verify.sh`.
5. Begin the active lesson shown in `PROJECT_STATE.md`.

When opening this repository with an AI teacher, use one of these prompts:

```text
Read CLAUDE.md or AGENTS.md, then read the project state and active lesson.
Teach me the next small step. Do not implement it for me.
```

```text
Review my current slice against its acceptance criteria. Start with questions and
hints; do not edit source files unless I explicitly ask for a patch.
```

## Project principles

- Build thin, demonstrable vertical slices.
- Keep the emulator/hardware boundary strict.
- Prefer deterministic, headless tests before graphical polish.
- Preserve serial output as the recovery/debug path.
- Freeze behavior with tests before expanding a subsystem.
- Record architecture changes as ADRs.
- Advance the tracker only when acceptance evidence exists.

## Repository map

```text
.
├── AGENTS.md                  Codex-facing repository instructions
├── CLAUDE.md                  Claude-facing repository instructions
├── AI_CONTEXT.md              Shared teacher rules and read order
├── crates/
│   ├── rb65-core/             Emulator library and device modules
│   └── rb65-runner/           Headless/interactive host executable
├── guest/
│   ├── firmware/              Reset ROM, monitor, and boot code
│   ├── kernel/                Guest operating-system code
│   └── userland/              Shell and guest applications
├── docs/
│   ├── PROJECT_STRUCTURE.md     Detailed path ownership
│   ├── architecture/          Versioned hardware model
│   ├── decisions/             Architecture Decision Records
│   ├── lessons/               One lesson per vertical slice
│   ├── roadmap/               Full sequence and dependency map
│   ├── specs/                 Boot, filesystem, and executable drafts
│   ├── teacher/               State, session log, rubrics, and handoffs
│   └── tracking/              Technical debt and idea icebox
├── tools/                     Future host-side image and filesystem tools
├── scripts/                   Verification and status helpers
├── rom-images/                Generated ROM outputs; not source-controlled
└── disk-images/               Generated disk images; not source-controlled
```

## Common commands

```bash
cargo run -p rb65-runner
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
./scripts/verify.sh
./scripts/status.sh
```

## Scope of version 1

The proposed baseline is a 65C02-compatible, memory-mapped machine with banked RAM, text and graphics video, raw keyboard events, a timer/interrupt controller, a sector-based disk, serial I/O, and simple sound. The architecture is a proposal until accepted during Slice S00.

Version 1 deliberately excludes networking, host-directory passthrough, virtual memory, SMP, and cycle-perfect reproduction of an existing commercial computer.

## Licensing

No public license has been selected. Choose and add a license before publishing or accepting outside contributions.
