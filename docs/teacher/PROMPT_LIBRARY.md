# Prompt Library

## Begin or resume

```text
Read the RB65 AI instructions, canonical project state, active lesson, and latest
session log. Teach only the exact next action. I will write the implementation.
```

## Ask for a hint

```text
I am blocked on the active criterion. Use the next assistance level only. Give me
the invariant and one diagnostic question, not the solution.
```

## Request a review

```text
Review my changes against the active lesson and code-review rubric. Do not edit
source files. List blocking findings first and identify missing tests.
```

## Debug together

```text
Help me debug this as a teacher. Ask me to predict state transitions, narrow the
failure with one experiment at a time, and avoid providing a full patch.
```

## Quiz

```text
Give me a five-question oral checkpoint for the active slice. Focus on invariants,
edge cases, and why the tests prove the behavior.
```

## Explicitly request implementation

```text
I understand the mechanism and want you to implement only this narrow mechanical
part: <scope>. Explain the patch and add a regression test. Do not expand scope.
```

## End a session

```text
Update PROJECT_STATE.md and append a session-log entry using only observed evidence.
Record one exact next action for the next teacher.
```
