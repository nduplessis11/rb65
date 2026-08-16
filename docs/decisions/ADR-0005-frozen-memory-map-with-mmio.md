# ADR-0005: Frozen Memory Map with MMIO Region

- Status: Accepted (Nick, 2026-08-16)
- Date: 2026-08-16
- Deciders: Nick
- Supersedes: [ADR-0004](ADR-0004-initial-memory-map.md)

## Context

[ADR-0004](ADR-0004-initial-memory-map.md) fixed a fully-mapped 32 KiB / 32 KiB RAM/ROM split and named its own revisit trigger: *"Revisit when S03 introduces MMIO and needs an address."* That trigger has now fired. S03 must place a serial data register somewhere in the 16-bit space, and under ADR-0004 every address is already claimed by RAM or ROM.

Two documents currently disagree about the map, and they cannot both be true:

- **ADR-0004 (accepted, and what `crates/rb65-core/src/bus/mod.rs` implements):** RAM `0x0000–0x7FFF`, ROM `0x8000–0xFFFF`, fully mapped, no MMIO hole.
- **[`MEMORY_MAP.md`](../architecture/MEMORY_MAP.md) (Draft 0.1):** serial at `0xC500–0xC5FF`, ROM only at `0xE000–0xFFFF`, plus a banked-RAM window and a paged video-RAM window.

The decision is therefore not only *where the UART lives* but *whether the region boundaries are settled now or incrementally*.

The governing consideration is a cost asymmetry between two kinds of design decision:

- **Internal abstractions** (a bus trait, a device trait) are cheap to change late, because nothing outside the crate binds to their shape. The project's module docs correctly defer these until evidence demands them.
- **An address map is a published hardware contract.** Guest firmware link addresses, ROM image size, the `Bus::new` array type, every future device offset, and the architecture docs all bind to it. Moving a region boundary after firmware exists invalidates guest code.

`guest/` is currently empty. The cost of fixing the boundaries is therefore at its global minimum today and rises monotonically from here. That asymmetry — not a general preference for up-front planning — is why the boundaries are settled now while the devices behind them are not.

Constraints carried forward unchanged from ADR-0004 and [ADR-0002](ADR-0002-65c02-compatible-baseline.md):

- Zero page (`0x0000–0x00FF`) and the hardware stack page (`0x0100–0x01FF`) must be RAM at the bottom of the space.
- The reset, NMI, and IRQ/BRK vectors at `0xFFFA–0xFFFF` must be ROM; reset fetches `0xFFFC–0xFFFD`.
- Banking beyond 64 KiB remains the sanctioned growth path.

## Options considered

### MMIO placement

- **Freeze the Draft 0.1 range skeleton (chosen).** Adopt the region boundaries already drafted in `MEMORY_MAP.md`, resolving the doc conflict in favor of the more complete plan. Costs one remap now, while remapping is free. Requires deciding an unmapped-region policy in this slice.
- **Minimal carve-out.** Punch a single serial register out of the current layout and defer the rest. Keeps S03 smallest, but leaves `ROM_BASE` at `0x8000` — so the first firmware is written against a link address that is already known to be wrong, and decode changes again at S10 and again when banking lands. Supersedes ADR-0004 twice instead of once.
- **Decode priority / overlay.** Leave the map fully mapped and let a device address shadow the underlying RAM or ROM. Avoids moving boundaries but makes the effective map depend on device registration order rather than on a documented table — the least inspectable option, and the hardest to test at boundaries.

### Unmapped-region read policy

This is the question `MEMORY_MAP.md` parks under *"Questions to settle"*; freezing the map creates the project's first hole (`0xD000–0xDFFF`) and forces an answer.

- **Return `0x00`, discard writes (chosen).** Deterministic, identical across build profiles, and the same shape as the existing ROM-write policy — so decode stays uniform and the S02 boundary-value test strategy applies unchanged.
- **Open bus (return the last value latched on the bus).** More hardware-faithful and still deterministic in an emulator, but it adds bus-state plumbing with no guest yet depending on it.
- **Fault or panic on unmapped access.** Valuable for catching guest bugs, but reintroduces profile-dependent behavior in the core and duplicates work that belongs to the debugger slice (S09).

### Implementation scope for S03

- **Freeze ranges, implement only the serial register (chosen).** Honors the S03 scope guard: banking, video paging, and the other six device pages get addresses but no code.
- **Implement all MMIO pages now.** Pulls at least five later subsystems into a slice whose observable demo is one byte.

## Decision

Freeze the version-one logical memory map as:

| Region | Range | Size | Notes |
|---|---|---|---|
| Fixed RAM | `0x0000–0x7FFF` | 32 KiB | Contains zero page and stack page. Read/write. |
| RAM window | `0x8000–0xBFFF` | 16 KiB | Plain RAM for now; becomes the banked window later. Bank 0 at reset. |
| MMIO | `0xC000–0xCFFF` | 4 KiB | Routed by address; accesses may have side effects. |
| Unmapped | `0xD000–0xDFFF` | 4 KiB | Reserved for the paged video-RAM window (S10). |
| ROM | `0xE000–0xFFFF` | 8 KiB | Contains reset/NMI/IRQ vectors at `0xFFFA–0xFFFF`. Immutable after load. |

MMIO page assignments are carried from `MEMORY_MAP.md` Draft 0.1 unchanged:

| Page | Range | Live in S03? |
|---|---|---|
| System control and interrupt controller | `0xC000–0xC0FF` | No |
| Video controller | `0xC100–0xC1FF` | No |
| Keyboard controller | `0xC200–0xC2FF` | No |
| Programmable timer | `0xC300–0xC3FF` | No |
| Disk controller | `0xC400–0xC4FF` | No |
| Serial controller | `0xC500–0xC5FF` | **Yes** — data register at `0xC500` (offset `0x00`) |
| Sound controller | `0xC600–0xC6FF` | No |
| Reserved expansion | `0xC700–0xCFFF` | No |

Accompanying rules:

- **Unmapped and not-yet-live addresses read as `0x00`; writes to them are discarded.** This covers `0xD000–0xDFFF` and every MMIO page without a device behind it. The behavior is guest-visible and deterministic.
- **Writes to the ROM region are accepted by the bus and discarded** (silent-ignore, carried unchanged from ADR-0004). ROM contents are immutable after load.
- **Devices receive register offsets, not raw addresses.** The bus decodes the page; the device sees `0x00..=0xFF` within it. In S03 the serial device sees only offset `0x00`.
- **A write to `0xC500` transmits one byte**; the device stores transmitted bytes in order. Rendering them is the host runner's job, never the core's.
- **A read of `0xC500` returns `0x00`.** There is no receive path in S03, so the register is write-only in practice. This matches the unmapped-read policy, keeping decode uniform. Revisit when serial input lands.
- **Region boundaries are frozen.** Introducing banking or video paging later changes what backs an address, not which addresses exist.
- Surfacing illegal or unmapped accesses for debugging remains **deferred to S09** and must not change core semantics.

## Consequences

- ROM shrinks from 32 KiB to 8 KiB and moves to `0xE000`. `Bus::new`'s image parameter type changes accordingly. The reset vector stays at `0xFFFC–0xFFFD`, so S03's reset sequence is unaffected.
- The first guest firmware is written against a link base of `0xE000` that is not expected to move again. No firmware churn is incurred, because `guest/` is empty at the time of this decision.
- RAM grows from 32 KiB to 48 KiB across the fixed region and the window.
- `Bus::read`/`Bus::write` gain branches for the MMIO and unmapped regions. The S02 boundary-value strategy carries over unchanged; the new seams needing coverage are `0xBFFF/0xC000`, `0xCFFF/0xD000`, and `0xDFFF/0xE000`, plus `0xC500` itself.
- A guest that reads `0xD000` before S10 gets `0x00` rather than a crash. This is a deliberate trade: it keeps the core deterministic and hardware-plausible at the cost of silently absorbing a class of guest bug until the debugger slice can surface it.
- `MEMORY_MAP.md` moves from **Draft 0.1** to frozen and becomes consistent with the code for the first time.
- Bus decode is now a documented table rather than a single threshold, which makes every future device an address-table entry instead of a decode-logic change.

## Validation/revisit trigger

Revisit when:

- S10 needs the `0xD000–0xDFFF` video window to become live, or S13 needs the banking registers — both are expected to fill reserved space, not move boundaries. If either genuinely requires a boundary move, this ADR failed and should be superseded.
- The boot ROM plus console driver (S11) approaches 8 KiB.
- A guest program's correctness depends on open-bus behavior rather than `0x00` on unmapped reads.
- The 4 KiB MMIO region or the 256-byte-per-device page proves too small for a real device's register set.
