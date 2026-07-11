# S16 — Kernel Handoff and Console Ownership

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

Stage two loads a kernel image; the kernel initializes interrupts and prints through its own console driver.

## Learning objectives

- Boot/kernel ABI
- Initialization order
- Driver ownership
- Firmware services versus direct hardware

## Student implementation sequence

1. Define the smallest boot handoff record.
2. Load the kernel into a documented memory region.
3. Transfer control with interrupts in a known state.
4. Initialize kernel console and IRQ dispatch.
5. Print a kernel-owned banner.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Kernel output does not call an undocumented host shortcut.
- [ ] Handoff fields and memory ownership are documented.
- [ ] Initialization order is deterministic.
- [ ] A failed kernel load has a diagnostic path.

## Suggested evidence

- Handoff record decoding.
- Kernel entry register state.
- Console output after firmware handoff.
- Invalid image bounds.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Which firmware services, if any, should remain callable after kernel startup?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
