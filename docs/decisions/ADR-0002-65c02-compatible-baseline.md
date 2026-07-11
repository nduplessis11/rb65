# ADR-0002: 65C02-Compatible Version-One CPU Baseline

- Status: Accepted (Nick, 2026-07-11)
- Date: 2026-07-11
- Deciders: Nick

## Context

RB65 should feel like an early personal computer and remain small enough for one developer to implement from CPU through filesystem. A known 8-bit instruction set provides reference material and test programs while leaving all emulator implementation and guest software under Nick's control.

## Options considered

### 65C02-compatible CPU

Small instruction set, simple 64 KiB logical model, strong Apple II/C64 flavor, and manageable assembly. More memory requires banking.

### 8086-compatible CPU

Stronger IBM PC flavor and larger address space, but segmentation and instruction decoding substantially increase initial scope.

### New custom CPU

Maximum ownership and design freedom, but also requires a toolchain, test corpus, debugger semantics, and ABI design before the rest of the computer can grow.

## Decision

Propose a documented 65C02-compatible baseline with explicit decisions for any deviations. Use banked RAM and paged VRAM beyond the 64 KiB logical address space.

## Consequences

The first visible ROM can run after a very small instruction subset. Existing references can help validate semantics, while the machine and operating system remain original. Banking and 8-bit constraints become intentional parts of the design.

## Validation/revisit trigger

Nick should accept or revise this ADR during S00. After S03 boots a ROM through the CPU, changing instruction-set family requires a new ADR and likely a branch or version reset.
