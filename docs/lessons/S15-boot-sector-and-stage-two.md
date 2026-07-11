# S15 — Boot Sector and Stage-Two Loader

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

ROM loads a boot sector, validates it, and transfers control to stage two from the disk image.

## Learning objectives

- Boot trust boundary
- Fixed load addresses
- Signatures
- Failure path to monitor
- Handoff contract

## Student implementation sequence

1. Freeze boot-sector signature and load address.
2. Implement ROM disk boot using the public disk protocol.
3. Create a tiny stage-two payload with a distinct message.
4. Test missing/bad signatures and disk errors.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Stage two is read from the disk image, not linked into ROM.
- [ ] Bad media returns to a usable monitor/diagnostic path.
- [ ] ROM and stage-two memory ranges do not overlap incorrectly.
- [ ] A boot fixture is reproducible from source.

## Suggested evidence

- Valid boot.
- Bad signature.
- Read error.
- Stage-two entry state.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

What minimal machine state must the ROM promise to stage two?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
