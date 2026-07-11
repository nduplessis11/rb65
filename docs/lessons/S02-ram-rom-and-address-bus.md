# S02 — RAM, ROM, and Address Bus

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

Tests and a small runner diagnostic prove fixed RAM mutability, ROM immutability, and correct address decoding.

## Learning objectives

- 16-bit address space
- Address-region decoding
- Read/write asymmetry
- Boundary and wraparound tests

## Student implementation sequence

1. Represent fixed RAM and ROM explicitly.
2. Implement byte reads and writes for the initial mapped regions.
3. Choose and document reserved/unmapped behavior.
4. Add tests at every region boundary.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] RAM round-trips all byte values.
- [ ] ROM reads return image bytes and writes follow the documented policy.
- [ ] The first/last address of every region is tested.
- [ ] No device abstraction is invented beyond current evidence.

## Suggested evidence

- RAM low/high boundary.
- ROM low/high boundary.
- Write attempts to ROM.
- Reserved/MMIO placeholder behavior.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Why should address decoding be tested at both sides of every boundary?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
