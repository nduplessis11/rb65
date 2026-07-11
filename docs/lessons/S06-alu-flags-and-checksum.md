# S06 — ALU, Flags, and Checksum Demo

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

A ROM computes a known checksum and emits `PASS` or a diagnostic value through serial.

## Learning objectives

- Carry, zero, negative, overflow
- Wrapping arithmetic
- Binary versus decimal-mode policy
- Table-driven edge-case tests

## Student implementation sequence

1. Implement the arithmetic/logical instructions needed by the checksum.
2. Write focused flag tests at boundary values.
3. Decide and document decimal-mode scope.
4. Create an end-to-end checksum ROM.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Flag results match the accepted CPU semantics.
- [ ] Overflow and carry are not conflated.
- [ ] Decimal mode is implemented or explicitly trapped/deferred.
- [ ] Checksum demo reports the expected result.

## Suggested evidence

- Zero and negative results.
- Carry in/out.
- Signed overflow cases.
- Checksum pass/fail paths.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Give one addition where carry is set but signed overflow is clear, and one with the reverse.

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
