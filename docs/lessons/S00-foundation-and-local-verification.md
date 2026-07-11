# S00 — Foundation and Local Verification

Status: See `docs/teacher/PROJECT_STATE.md`.

## Observable demo

The untouched scaffold builds, formats, lints, and tests locally; the baseline ADRs have explicit statuses.

## Learning objectives

- Evidence-based progress
- AI teacher/source-edit boundary
- Architecture decisions before irreversible code
- Small commits and reproducible verification

## Student implementation sequence

1. Read the repository map and teacher contract.
2. Install/confirm the stable Rust toolchain with rustfmt and clippy.
3. Run the repository verification script.
4. Review ADR-0001 and ADR-0002; accept or revise them.
5. Create the initial Git commit and record its hash.

The teacher should offer only the next bounded step and use the assistance ladder in `AI_CONTEXT.md`.

## Acceptance criteria

- [ ] `./scripts/verify.sh` exits successfully on Nick’s machine.
- [ ] The proposed architecture ADRs have explicit accepted/revised status.
- [ ] The initial commit hash and command result are in `PROJECT_STATE.md`.
- [ ] Nick can explain when an AI teacher may edit implementation files.

## Suggested evidence

- `cargo run -p rb65-runner` prints the scaffold message.
- `cargo test --workspace` runs the scaffold smoke test.
- `git status --short` is clean after the initial commit.

Record exact commands, output summaries, and relevant file paths in `PROJECT_STATE.md`. A visual demo without invariant tests is not enough; tests without the slice's observable behavior are also not enough.

## Scope guard

Do not pull later subsystems into this slice unless the current demonstration cannot be achieved without them. Temporary test doubles are acceptable when named clearly and removed or retired by a later slice.

## Learning checkpoint

Why is “the code compiles” weaker evidence than a slice-specific demonstration plus tests?

Nick should be able to answer this in his own words before the slice is marked complete.

## Session notes

Use `docs/teacher/SESSION_TEMPLATE.md` and append the result to `SESSION_LOG.md`.
