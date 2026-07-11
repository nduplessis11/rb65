# S17 — Block Cache and Read-Only RFS-1

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

The kernel mounts an RFS-1 image and reads exact bytes from a named file.

## Learning objectives

- Superblock validation
- Allocation chains
- Directory entries
- Block cache
- Corruption detection

## Student implementation sequence

1. Freeze the read-only subset of RFS-1.
2. Build a host formatter/fixture generator.
3. Implement block reads and minimal caching.
4. Implement mount, lookup, open, read, and seek.
5. Reject malformed chains safely.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Files are derived only from raw sectors.
- [ ] Mount validates version and geometry.
- [ ] EOF and seek boundaries are tested.
- [ ] Loops/out-of-range allocation links are detected.

## Suggested evidence

- Empty file.
- Single-cluster file.
- Multi-cluster file.
- Bad superblock and chain loop.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Why should a filesystem treat on-disk metadata as untrusted even in your own emulator?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
