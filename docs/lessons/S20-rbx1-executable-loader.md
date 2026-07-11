# S20 — RBX1 Executable Loader

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

The shell loads a file, runs a native guest program, and returns through a documented exit path.

## Learning objectives

- Executable headers
- Bounds validation
- BSS
- Program ABI
- System-call boundary

## Student implementation sequence

1. Freeze RBX1 v1 fields.
2. Validate image bounds before copying.
3. Load image and clear BSS.
4. Define initial registers/stack and exit convention.
5. Create a hello/calculation program.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Malformed images cannot overwrite protected kernel/ROM regions.
- [ ] BSS is zeroed.
- [ ] Program uses documented kernel services.
- [ ] Exit returns cleanly to shell.

## Suggested evidence

- Bad magic.
- Truncated image.
- Oversized image.
- Entry bounds, BSS, and successful return.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Which loader checks are security checks even on a single-user hobby machine?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
