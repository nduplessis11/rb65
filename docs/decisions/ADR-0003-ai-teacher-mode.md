# ADR-0003: AI Teacher Mode and Source-Edit Boundary

- Status: Accepted for scaffold
- Date: 2026-07-11
- Deciders: Nick

## Context

Nick wants to write the emulator and guest system himself while using Claude and Codex as teachers. Unrestricted agent edits would undermine that learning goal and make handoffs difficult.

## Decision

Claude and Codex default to teaching and review. They do not edit implementation paths unless Nick explicitly asks for a patch or implementation. They may maintain state and teaching documents after evidence is observed.

## Consequences

Progress may be slower than full agent implementation, but Nick retains comprehension and authorship. Prompts and state documents must be explicit enough for different AI teachers to continue without taking over.

## Validation/revisit trigger

Nick may explicitly delegate narrow mechanical work at any time. A broad change to the default role should be recorded as a superseding ADR.
