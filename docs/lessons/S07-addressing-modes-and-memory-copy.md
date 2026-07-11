# S07 — Addressing Modes and Memory Copy

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

A ROM copies a patterned block across RAM and verifies the result.

## Learning objectives

- Effective-address calculation
- Zero-page wrapping
- Page crossing
- Separating addressing from instruction effects

## Student implementation sequence

1. Create an addressing-mode matrix for the supported CPU.
2. Implement modes needed by the copy demo.
3. Test zero-page and page-edge cases.
4. Run an end-to-end copy/verify ROM.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Effective addresses match documented wrapping behavior.
- [ ] Instruction logic does not duplicate address math unnecessarily.
- [ ] Page-cross behavior is captured even if exact timing is deferred.
- [ ] Copy verification reports success and tests compare memory bytes.

## Suggested evidence

- Zero-page wrap.
- Absolute indexed page crossing.
- Indirect pointer edge case.
- End-to-end patterned copy.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Which wrapping rules belong to the CPU, and which belong to the 16-bit address bus?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
