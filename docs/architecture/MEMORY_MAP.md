# Memory Map

Status: **Frozen 1.0** by [ADR-0005](../decisions/ADR-0005-frozen-memory-map-with-mmio.md) (2026-08-16).

Region boundaries are fixed. Later slices fill reserved space; they do not move boundaries.

```text
$0000-$00FF   Zero page
$0100-$01FF   CPU hardware stack
$0200-$7FFF   Fixed RAM
$8000-$BFFF   16 KiB RAM window (plain RAM now; banked later, bank 0 at reset)
$C000-$CFFF   Memory-mapped I/O
$D000-$DFFF   4 KiB paged video-RAM window (unmapped until S10)
$E000-$FFFF   ROM (vectors at $FFFA-$FFFF)
```

## MMIO pages

Each device sees register offsets `$00-$FF` within its page, never a raw address.

```text
$C000-$C0FF   System control and interrupt controller
$C100-$C1FF   Video controller
$C200-$C2FF   Keyboard controller
$C300-$C3FF   Programmable timer
$C400-$C4FF   Disk controller
$C500-$C5FF   Serial controller
$C600-$C6FF   Sound controller
$C700-$CFFF   Reserved expansion space
```

### Live registers

| Address | Page offset | Register | Since |
|---|---|---|---|
| `$C500` | `$00` | Serial data — write transmits one byte; read returns `$00` (no receive path yet) | S03 |

Every other MMIO address is reserved and behaves as unmapped until its slice lands.

## Invariants

- ROM reads return image bytes; ROM writes are accepted by the bus and discarded.
- Unmapped and reserved addresses read as `$00`; writes to them are discarded.
- Fixed RAM is byte-addressable and wraps only where CPU address arithmetic specifies it.
- MMIO accesses are routed by address and may have side effects.
- Device code receives register offsets, not unrestricted access to the whole address space.
- Banking changes which physical backing storage is visible; it does not copy data, and it does not change which addresses exist.
- Reset begins with a documented bank and VRAM page selection.
- Reset fetches the program counter from `$FFFC-$FFFD`.

## Settled questions

- **Do unmapped/reserved reads return zero, the last bus value, or a fault?** Zero, with writes discarded (ADR-0005). Debug-mode trapping is deferred to S09 and must not change core semantics.
- **Are ROM writes ignored, logged, or exposed as a debugger fault?** Ignored (ADR-0004, carried forward by ADR-0005).

## Open questions

- How many physical RAM banks exist in version 1?
- What reset values do all bank and device registers use?
- What is the register layout within each device page beyond serial offset `$00`?
