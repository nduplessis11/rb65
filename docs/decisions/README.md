# Architecture Decision Records

Use ADRs for decisions that are difficult to reverse or that affect several slices.

Statuses: `Proposed`, `Accepted`, `Superseded`, `Rejected`.

## Process

1. Copy `ADR-0000-template.md`.
2. State context and real alternatives.
3. Record learning and implementation consequences.
4. Nick accepts or rejects the decision.
5. Link superseding ADRs instead of rewriting history.

Current records:

- ADR-0001: Rust for the host emulator.
- ADR-0002: 65C02-compatible version-one CPU baseline.
- ADR-0003: AI teacher mode and source-edit boundary.
- ADR-0004: Initial memory map. *(Superseded by ADR-0005.)*
- ADR-0005: Frozen memory map with MMIO region.
