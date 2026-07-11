# ADR-0001: Rust for the Host Emulator

- Status: Accepted (Nick, 2026-07-11)
- Date: 2026-07-11
- Deciders: Nick

## Context

The emulator, debugger, image tools, and host adapters need a language that supports explicit state modeling, deterministic tests, good binary tooling, and long-term maintainability. Nick intends to implement the project in Rust.

## Options considered

- Rust
- C or C++
- A higher-level rapid-prototyping language

## Decision

Use Rust for host-side emulator code and host tools. Begin with the standard library and add dependencies only when an active slice justifies them.

This does not force guest firmware or kernel code to be Rust. The guest language/toolchain is a separate decision.

## Consequences

Rust ownership can make component state boundaries explicit and safe. It also creates a risk of spending time on abstractions or type design before hardware behavior is understood; slices should favor concrete structures first.

## Validation/revisit trigger

Revisit only if a required host integration cannot be implemented reasonably or if the project becomes dominated by language/tooling work rather than emulation learning.
