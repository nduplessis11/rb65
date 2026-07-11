# Definition of Done

A vertical slice may be marked complete only when all applicable conditions are met.

## Behavior

- The lesson's observable demo works.
- Failure modes are understandable and do not rely on unexplained host behavior.
- The emulator remains deterministic for the tested input sequence.

## Tests

- Important invariants have automated tests.
- A regression test exists for every bug fixed during the slice.
- Tests assert behavior at the hardware boundary, not internal implementation details alone.

## Quality gate

```bash
./scripts/verify.sh
```

The exact output or a trustworthy summary is recorded in the project state. `NOT RUN` is never treated as passing.

## Documentation

- Relevant register behavior, memory layout, or file format is documented.
- Accepted design changes have an ADR.
- The active lesson contains acceptance evidence.

## Learning

Nick can explain:

- the new mechanism,
- its most important invariant,
- one failure mode,
- how the tests demonstrate correctness.

## State

- `PROJECT_STATE.md` names the next slice or next criterion.
- `SESSION_LOG.md` contains a concise handoff entry.
- Known debt is recorded rather than hidden.
