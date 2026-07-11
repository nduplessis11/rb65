# Start Here

This repository is both a software project and a guided course. The project state, lessons, specifications, and source code are designed to let Claude and Codex exchange teaching duties without losing context.

## First local setup

```bash
git init
git add .
git commit -m "chore: initialize RB65 learning scaffold"
./scripts/verify.sh
```

The scaffold intentionally has no third-party Rust dependencies. The initial runner only identifies the project; Nick will build the emulator mechanisms lesson by lesson.

## First teacher session

1. Open `docs/teacher/PROJECT_STATE.md`.
2. Work through `docs/lessons/S00-foundation-and-local-verification.md`.
3. Decide whether to accept or revise the proposed architecture ADRs.
4. Run the verification gate locally.
5. Record the result and the exact next action.

A useful starting prompt is:

```text
Act as my RB65 teacher. Read the repository AI instructions, project state, and
active lesson. Guide me through only the next acceptance criterion. I will write
the code. Use the assistance ladder and update state only after evidence exists.
```

## Canonical sources of truth

| Question | File |
|---|---|
| What are we doing now? | `docs/teacher/PROJECT_STATE.md` |
| What must this slice demonstrate? | Active file under `docs/lessons/` |
| What is the overall order? | `docs/roadmap/VERTICAL_SLICES.md` |
| How is each iteration run? | `docs/roadmap/AGILE_WORKFLOW.md` |
| How should an AI teach? | `AI_CONTEXT.md` and `docs/teacher/TEACHING_CONTRACT.md` |
| What hardware behavior is intended? | `docs/architecture/` and `docs/specs/` |
| Why was a design chosen? | `docs/decisions/` |
| What happened previously? | `docs/teacher/SESSION_LOG.md` |

When documents disagree, observed code and tests describe current behavior, accepted ADRs describe intended decisions, and `PROJECT_STATE.md` describes current work. Resolve meaningful disagreement rather than silently choosing one version.
