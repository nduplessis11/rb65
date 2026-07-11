# S01 — Deterministic Machine Heartbeat

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

A headless run advances a machine by an exact requested number of steps and reports deterministic state.

## Learning objectives

- Explicit state machines
- Pure/deterministic core versus host adapters
- Step or cycle accounting
- Testing transitions rather than wall-clock timing

## Student implementation sequence

1. Define the smallest `Machine` state needed for a heartbeat.
2. Add one explicit stepping operation.
3. Expose deterministic state for a test and runner summary.
4. Write boundary tests for zero, one, and many steps.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] The same initial state and step count always produce the same result.
- [ ] Core stepping does not read host time or sleep.
- [ ] Overflow behavior is deliberate and tested.
- [ ] Runner output demonstrates a requested deterministic step count.

## Suggested evidence

- Zero steps leave state unchanged.
- N single steps equal one N-step helper, if such a helper exists.
- Repeated runs produce identical summaries.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Which parts of a future emulator belong outside deterministic machine state, and why?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
