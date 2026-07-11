# Agile Vertical-Slice Workflow

RB65 uses a one-person, learning-oriented agile loop. The goal is frequent working demonstrations, not ceremony.

## Work-in-progress limit

Exactly one slice is active. A blocker may create a tiny investigation task, but the project state still names one primary slice. New ideas go to `docs/tracking/IDEA_ICEBOX.md`; discovered debt goes to `docs/tracking/TECH_DEBT.md`.

## Slice loop

1. **Orient** — Read state, active lesson, relevant spec, and latest log.
2. **Plan** — Select one unchecked acceptance criterion and one testable task.
3. **Predict** — State expected state transitions or output before coding.
4. **Implement** — Nick writes the smallest change.
5. **Test** — Run a focused test immediately.
6. **Integrate** — Run `./scripts/verify.sh`.
7. **Demo** — Observe the slice behavior end to end.
8. **Reflect** — Explain the key invariant and one failure mode.
9. **Record** — Update evidence, debt, decisions, and exact next action.
10. **Commit** — Make a small commit whose message names the behavior.

## Suggested commit style

```text
slice(S03): reset into minimal ROM
slice(S03): route UART data register
slice(S03): emit first guest byte end to end
test(S03): cover reset vector byte order
docs(S03): record UART register contract
```

A slice may use several commits. Each commit should leave the repository understandable and preferably passing.

## Definition of ready

Before coding a criterion:

- the expected behavior is stated,
- relevant addresses/formats are known or explicitly part of the task,
- the test or observation method is known,
- dependencies from later slices are not required,
- unresolved design choices are small enough to decide now.

## Scope-change rule

When work reveals a necessary design change:

- stop and describe the conflict,
- decide whether it is local or architectural,
- write/update an ADR for architectural changes,
- adjust the active lesson and state,
- do not quietly expand into the next slice.

## Retrospective questions at checkpoints

After S03, S08, S16, and S20 ask:

- What was harder than expected, and why?
- Which abstraction arrived too early or too late?
- Which tests caught real mistakes?
- Is the emulator/guest boundary still clean?
- What should remain deliberately simple in the next phase?
