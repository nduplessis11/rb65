# S19 — Writable RFS-1 and fsck

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

A file is created, written, remounted, read back, deleted, and the image passes a consistency check.

## Learning objectives

- Allocation and free lists
- Update ordering
- Partial failure
- Consistency checking
- Golden image tests

## Student implementation sequence

1. Implement create/write/truncate/delete in small stages.
2. Choose metadata update order and document crash limitations.
3. Build host `fsck` checks for chains and ownership.
4. Add remount and corruption tests.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Data survives a fresh mount.
- [ ] Deleted clusters return to free space.
- [ ] No cluster is silently owned by multiple files.
- [ ] fsck reports deliberate corruptions precisely.

## Suggested evidence

- Create empty file.
- Grow across cluster boundary.
- Delete/reuse.
- Duplicate ownership, orphan, and loop detection.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

What corruption can occur if power is lost between two metadata writes in your chosen order?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
