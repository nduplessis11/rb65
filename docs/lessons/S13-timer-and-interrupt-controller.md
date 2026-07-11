# S13 — Timer and Interrupt Controller

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

A guest tick counter advances at a deterministic emulated interval and appears on console/serial.

## Learning objectives

- Periodic versus one-shot timer
- IRQ pending/mask/acknowledge
- Cycle conversion
- Interrupt-source arbitration

## Student implementation sequence

1. Freeze initial timer and interrupt-controller registers.
2. Advance timer state from emulated work.
3. Route pending enabled sources to CPU IRQ.
4. Implement guest ISR acknowledgment and tick count.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Host wall-clock does not determine tick count in tests.
- [ ] Masking and acknowledgment are independent and documented.
- [ ] Multiple elapsed periods have a deliberate policy.
- [ ] The guest counter matches expected emulated steps.

## Suggested evidence

- Reload boundary.
- Masked pending interrupt.
- Write-one-to-clear or chosen ACK behavior.
- Long-run deterministic tick count.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

What should happen if one machine step advances past more than one timer period?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
