# S14 — PIO Disk Sector I/O

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

The monitor reads sector zero through MMIO and prints a recognizable byte range.

## Learning objectives

- Raw block storage
- Command/status protocol
- 512-byte transfer buffer
- Bounds and host I/O errors

## Student implementation sequence

1. Freeze the minimal disk-register protocol.
2. Attach an in-memory image for deterministic tests.
3. Implement one-sector read before write support.
4. Expose completion/error status and optional IRQ.
5. Add a monitor sector-dump path.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Guest transfers data through the disk data register.
- [ ] Out-of-range LBA produces a documented error.
- [ ] Partial host reads cannot silently succeed.
- [ ] An exact sector fixture is verified end to end.

## Suggested evidence

- First/last valid LBA.
- Invalid LBA.
- Exactly 512 data reads.
- Command/status transition sequence.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Which responsibilities belong to the block device, and which begin only at the filesystem layer?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
