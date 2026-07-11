# S10 — Text Video Hardware

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

Known text-cell bytes in VRAM become a deterministic host-visible frame or image dump.

## Learning objectives

- VRAM ownership
- Cell/attribute layout
- Glyph ROM
- Rendering as observation
- Frame snapshots

## Student implementation sequence

1. Freeze text-cell layout and relevant video registers.
2. Implement VRAM mapping/page selection.
3. Render a fixed cell pattern using a small font source.
4. Create a deterministic frame hash or image test.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Guest writes VRAM through the bus.
- [ ] Rendering does not mutate machine state.
- [ ] Cell and color decoding match the spec.
- [ ] A headless frame assertion exists before any GUI.

## Suggested evidence

- First/last cell.
- Foreground/background decoding.
- VRAM page selection.
- Known frame/hash.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Which text-terminal behaviors must remain guest driver responsibilities?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
