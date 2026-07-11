# S22 — Programmable Sound

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

Guest register writes produce a deterministic tone/noise sample sequence and an audible host demo when enabled.

## Learning objectives

- Oscillator phase
- Sample clocks
- Tone/noise registers
- Deterministic synthesis versus host playback

## Student implementation sequence

1. Freeze a minimal sound-register model.
2. Advance sound state from emulated timing.
3. Generate deterministic mono samples into a buffer.
4. Keep host audio playback as a replaceable adapter.
5. Create a short guest sound demo.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Core sample sequence is deterministic.
- [ ] Playback underruns do not alter guest machine state.
- [ ] Frequency/volume limits are documented.
- [ ] Silence/reset behavior is tested.

## Suggested evidence

- Reset silence.
- Known tone period.
- Volume zero.
- Deterministic noise seed/sequence.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Which clock domain owns synthesis, and why must host callback timing not own it?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
