# S04 — ROM Banner Loop

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

Firmware prints `RB65 READY` from a zero-terminated ROM string.

## Learning objectives

- Indexed addressing
- Conditional branches
- Status flags
- Loop termination
- Branch displacement

## Student implementation sequence

1. Add the smallest instruction set needed for an indexed string loop.
2. Encode a zero-terminated banner ROM.
3. Test taken/not-taken branches and index wrapping policy.
4. Print captured serial output in the runner.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Exact banner bytes are emitted once.
- [ ] Branch target arithmetic handles signed offsets.
- [ ] Zero flag behavior is tested independently.
- [ ] End-to-end test fails on an extra or missing byte.

## Suggested evidence

- Indexed ROM read.
- Taken and not-taken branch.
- Backward branch.
- Exact banner output.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Which CPU flag closes the loop, and which instruction is responsible for setting it?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
