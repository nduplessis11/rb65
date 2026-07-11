# S09 — Host Debugger

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

A user can pause, inspect registers/memory, single-step, set a breakpoint, and resume without changing guest-visible behavior.

## Learning objectives

- Observation versus mutation
- Breakpoints
- Disassembly context
- Side-effect-free inspection

## Student implementation sequence

1. Define a debugger-facing snapshot.
2. Add single-step and address breakpoints.
3. Ensure memory inspection does not pop/read side-effect registers.
4. Add a minimal command or structured interface.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Inspection is side-effect free.
- [ ] Breakpoints stop before/after execution according to a documented rule.
- [ ] Continuing from a pause produces the same state as uninterrupted execution.
- [ ] Debugger remains usable in headless tests.

## Suggested evidence

- Pause/resume equivalence.
- Breakpoint hit count.
- MMIO peek versus guest read.
- Disassembly around PC.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Why must debugger “peek” be different from a normal bus read for some devices?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
