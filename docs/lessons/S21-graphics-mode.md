# S21 — Graphics Mode

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

A guest program draws a known 320×200 indexed-color pattern through paged VRAM.

## Learning objectives

- Packed pixels
- Palette indices
- VRAM paging
- Mode switching
- Deterministic frame tests

## Student implementation sequence

1. Freeze graphics memory layout and mode registers.
2. Implement packed-pixel rendering.
3. Exercise VRAM page selection from guest code.
4. Build a pattern demo and frame assertion.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Two pixels per byte follow documented nibble order.
- [ ] Palette changes affect presentation without rewriting pixel indices.
- [ ] Mode changes are deterministic.
- [ ] Headless frame verification exists.

## Suggested evidence

- First/last pixel.
- Nibble ordering.
- Page boundary.
- Palette and known pattern hash.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Why is indexed color useful on a constrained machine beyond saving memory?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
