# ADR-0004: Initial Memory Map

- Status: Superseded by [ADR-0005](ADR-0005-frozen-memory-map-with-mmio.md) (2026-08-16)
- Date: 2026-07-12
- Deciders: Nick

> Superseded. The revisit trigger recorded at the bottom of this record fired when S03
> introduced MMIO. The RAM/ROM ranges below are no longer current — see
> [ADR-0005](ADR-0005-frozen-memory-map-with-mmio.md). The ROM-write policy and the
> deferral of debug trapping to S09 were carried forward unchanged.

## Context

RB65 uses a 65C02-compatible CPU ([ADR-0002](ADR-0002-65c02-compatible-baseline.md)) with a 16-bit logical address space (`0x0000–0xFFFF`, 64 KiB). Before any address-decode code is written (S02), the base memory map must be fixed, because parts of it are dictated by the CPU and later slices depend on it:

- **Zero page** (`0x0000–0x00FF`) and the **hardware stack page** (`0x0100–0x01FF`) are used by 65C02 addressing modes and `JSR`/`RTS`/push/pull. They must be RAM, at the bottom of the space.
- The **reset, NMI, and IRQ/BRK vectors** live at `0xFFFA–0xFFFF`. On reset the CPU fetches the reset vector from `0xFFFC–0xFFFD`, so the top of the space must be ROM (S03 depends on this).
- Banking beyond 64 KiB is already the sanctioned growth path (ADR-0002), so the base logical map does not need to be generous.

## Options considered

### Region split (RAM/ROM proportion)

- **32 KiB / 32 KiB (chosen).** Simple midpoint split. No evidence yet favors a specific proportion; banking relieves future RAM pressure regardless.
- **RAM-heavy (e.g., 48 KiB / 16 KiB).** More program space, less firmware room. Premature to optimize without evidence of firmware or program size.

### ROM-write policy

- **Silent-ignore (chosen).** A write to the ROM region is accepted by the bus and discarded. Hardware-accurate (a store to ROM evaporates on the bus) and identical across build profiles.
- **Panic / `debug_assert!`.** Reintroduces profile-dependent behavior: debug builds crash on a guest write to ROM, release builds do not. Non-deterministic emulator behavior, and unfaithful — real hardware keeps running buggy guest code.
- **Return `Result`.** Models a guest-invisible error in Rust and forces the emulated-CPU caller to handle an error that does not exist at the 65C02 level.

### Unmapped-region policy

- **Fully mapped, edge-to-edge (chosen).** RAM and ROM cover the entire 64 KiB with no gap. Simplest possible model for this slice.
- **Reserve an MMIO hole now.** Avoids a future remap when S03 adds the UART, but introduces unused address space and decode complexity before any device needs it, against the S02 scope guard.

## Decision

Fix the version-one logical memory map as:

| Region | Range | Size | Notes |
|---|---|---|---|
| RAM | `0x0000–0x7FFF` | 32 KiB | Contains zero page and stack page. Read/write. |
| ROM | `0x8000–0xFFFF` | 32 KiB | Contains reset/NMI/IRQ vectors at `0xFFFA–0xFFFF`. Immutable after load. |

- **Writes to the ROM region are accepted by the bus and discarded** (silent-ignore); ROM contents are immutable after load.
- The address space is **fully mapped**; there is no unmapped or reserved region in this slice.
- Surfacing illegal writes for debugging (e.g., trapping guest writes to ROM) is **deferred to the debugger slice (S09)** and must not change core semantics.

## Consequences

- The first-instruction fetch in S03 can read the reset vector from ROM at `0xFFFC–0xFFFD`.
- Silent-ignore keeps the core deterministic across build profiles and faithful to hardware; a buggy guest store to ROM is a harmless no-op.
- Edge-to-edge mapping means S03's MMIO (UART) will require either shrinking a region or introducing decode priority — a known, accepted future cost.
- 32 KiB of RAM is modest, but banking (ADR-0002) is the growth path; the base logical map stays simple.

## Validation/revisit trigger

Revisit when S03 introduces MMIO and needs an address, or when firmware/kernel size or program-space needs make the 32/32 split (or the banking scheme) inadequate.
