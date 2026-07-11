# Code Review Rubric

Use this rubric to teach through review rather than merely approve or rewrite code.

| Area | Questions |
|---|---|
| Correctness | Does behavior match the active spec? Are boundary values and wrapping rules explicit? |
| Determinism | Can the same inputs and cycle sequence reproduce the same state? |
| Hardware boundary | Is the emulator modeling hardware rather than performing guest OS work? |
| State ownership | Is each mutable value owned by one clear component? |
| Error handling | Are invalid opcodes, addresses, files, and host I/O failures handled intentionally? |
| Tests | Do tests cover public behavior, edge cases, and regressions? |
| Rust clarity | Are types, ownership, and modules helping explain the machine? |
| Scope | Is the change limited to the active slice? |
| Learning | Can Nick explain the invariants without reading the implementation line by line? |

## Review finding format

```text
[severity] path:symbol — concise finding
Evidence: what behavior or code demonstrates it
Risk: the concrete failure mode
Direction: a question, invariant, or narrow suggested change
```

Severity levels are `blocking`, `important`, and `optional`. Do not bury blocking correctness issues under style comments.
