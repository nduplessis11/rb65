# S08 — Interrupts and CPU Confidence Gate

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

A controlled IRQ/NMI test changes guest state and the selected CPU confidence suite passes.

## Learning objectives

- Interrupt entry sequence
- Vector priority
- Status/stack effects
- Instruction-boundary delivery
- Conformance evidence

## Student implementation sequence

1. Implement IRQ and NMI sequencing.
2. Implement RTI and interrupt masking behavior.
3. Build focused interrupt tests.
4. Select and document a legal, reproducible CPU test strategy.
5. Close remaining required instruction gaps.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] IRQ and NMI use correct vectors and stack state.
- [ ] Masked IRQ remains pending or behaves according to the documented controller contract.
- [ ] RTI restores state correctly.
- [ ] The selected CPU confidence gate passes or exceptions are explicitly documented.

## Suggested evidence

- IRQ masked/unmasked.
- NMI priority.
- RTI restoration.
- Conformance/test-ROM report.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

At exactly what boundary may an interrupt be observed, and why does that matter for determinism?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
