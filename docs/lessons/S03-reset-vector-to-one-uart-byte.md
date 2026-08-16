# S03 — Reset Vector to One UART Byte

Status: See `docs/teacher/PROJECT_STATE.md`.

Lecture: [`S03 — From Reset Vector to One UART Byte`](../lectures/S03-reset-vector-to-one-uart-byte.md)

## Observable demo

A ROM reset sequence executes through the emulated CPU and writes one visible byte through an emulated serial register.

## Learning objectives

- Reset vector
- Fetch/decode/execute
- Minimal opcode subset
- MMIO side effects
- Hardware output versus host presentation

## Student implementation sequence

1. Define CPU reset state.
2. Implement only the instructions needed by the one-byte ROM.
3. Map a serial data register.
4. Capture transmitted bytes in a deterministic device buffer.
5. Have the runner present the captured byte.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Reset reads the vector from the documented addresses.
- [ ] The ROM reaches UART through normal bus writes.
- [ ] Unknown opcode behavior is explicit.
- [ ] The core stores bytes; host presentation is a separate concern.

## Suggested evidence

- Reset-vector byte order.
- Instruction program-counter advancement.
- UART write capture.
- One end-to-end ROM test.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Trace every state transition from reset to the host-visible byte.

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
