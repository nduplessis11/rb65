# S11 — ROM Console Driver

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

Firmware writes lines, handles newline/backspace, and scrolls text using only video registers/VRAM.

## Learning objectives

- Hardware versus driver policy
- Cursor state
- Scrolling cost
- Control-character contract

## Student implementation sequence

1. Define a tiny console API/calling convention.
2. Implement character output in guest firmware.
3. Implement newline and scrolling.
4. Keep serial mirroring as a diagnostic option if useful.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] The emulator has no hidden string or scroll primitive.
- [ ] Cursor and scroll results are deterministic.
- [ ] Top/bottom row boundary cases are tested.
- [ ] A multi-line demo visibly scrolls.

## Suggested evidence

- Column wrap.
- Newline at bottom row.
- Backspace at column zero.
- Known VRAM state after scroll.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Why is scrolling in firmware valuable even though the host could do it more easily?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
