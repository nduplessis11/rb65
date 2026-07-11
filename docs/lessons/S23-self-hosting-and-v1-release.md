# S23 — Self-Hosting and Version-One Release

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

A guest-side language or assembler creates a useful artifact, and a fresh clone can reproduce the version-one machine and disk image.

## Learning objectives

- Bootstrap boundaries
- Reproducible builds
- Spec freeze
- Compatibility tests
- Release discipline

## Student implementation sequence

1. Choose a small self-hosting target such as Forth, BASIC, or an assembler.
2. Build one useful guest artifact.
3. Freeze v1 hardware/file-format versions.
4. Create a clean-room/reproducibility checklist.
5. Tag known limitations and future v2 ideas.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] A documented command path reproduces ROM/disk artifacts.
- [ ] The guest tool produces and consumes a useful artifact.
- [ ] Compatibility fixtures are versioned.
- [ ] All v1 specs and accepted ADRs match behavior.
- [ ] A clean clone passes the full gate.

## Suggested evidence

- Fresh image boot.
- Compatibility fixtures.
- Guest tool round trip.
- Full repository verification.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Which parts are truly self-hosted, and which bootstrap dependencies remain intentionally external?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
