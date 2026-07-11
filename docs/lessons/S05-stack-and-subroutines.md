# S05 — Stack and Subroutines

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

The banner is printed through a callable ROM routine and execution returns to a known halt/idle point.

## Learning objectives

- 6502 stack page
- Push/pop order
- JSR/RTS return-address convention
- Small firmware calling convention

## Student implementation sequence

1. Implement stack addressing and the required push/pop behavior.
2. Implement JSR and RTS exactly.
3. Refactor firmware to call a print routine.
4. Test nested calls before using them in firmware.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] JSR/RTS restores the expected program counter.
- [ ] Stack pointer wrapping is documented and tested.
- [ ] Firmware output remains byte-for-byte identical.
- [ ] A nested-call test passes.

## Suggested evidence

- Single call/return.
- Nested call/return.
- Stack boundary behavior.
- Banner regression test.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Why does the 6502 return-address convention often surprise emulator authors?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
