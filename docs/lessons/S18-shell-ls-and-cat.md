# S18 — Interactive Shell with ls and cat

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

Keyboard input drives a shell that lists the root directory and prints a file.

## Learning objectives

- Read-evaluate loop
- Command parsing
- Public filesystem API
- Console input/output
- Error reporting

## Student implementation sequence

1. Create a minimal line editor.
2. Parse command and arguments without overbuilding.
3. Implement `ls` and `cat` through kernel interfaces.
4. Add useful errors for missing files and malformed input.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] Shell uses keyboard/console drivers and filesystem API.
- [ ] Commands do not inspect disk structures directly.
- [ ] Long input and backspace boundaries are safe.
- [ ] Scripted input produces deterministic output.

## Suggested evidence

- Blank line.
- Unknown command.
- `ls` fixture output.
- `cat` exact bytes and missing file.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Which layer should translate a filesystem error into user-facing text?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
