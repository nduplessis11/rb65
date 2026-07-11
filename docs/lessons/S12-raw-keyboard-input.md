# S12 — Raw Keyboard Input

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

Press and release events enter an MMIO queue and firmware echoes translated input.

## Learning objectives

- Host event normalization
- Make/break codes
- Ring buffers
- Overflow policy
- Guest modifier state

## Student implementation sequence

1. Define a compact physical-key event format.
2. Implement deterministic queue injection.
3. Expose status/data registers with documented side effects.
4. Add simple guest translation and echo.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Press and release are distinguishable.
- [ ] Queue order is stable.
- [ ] Overflow behavior is explicit and tested.
- [ ] Host does not send pre-translated text as the normal hardware path.

## Suggested evidence

- Empty/non-empty status.
- FIFO order.
- Overflow and clear.
- Shifted/unshifted guest echo.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

What information is lost if the emulator sends ASCII instead of physical key events?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
