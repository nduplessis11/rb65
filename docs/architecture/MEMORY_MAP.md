# Proposed Memory Map

Status: **Draft 0.1**. Freeze before S02 is complete.

```text
$0000-$00FF   Zero page
$0100-$01FF   CPU hardware stack
$0200-$7FFF   Fixed RAM
$8000-$BFFF   16 KiB banked-RAM window
$C000-$CFFF   Memory-mapped I/O
$D000-$DFFF   4 KiB paged video-RAM window
$E000-$FFFF   ROM
```

## MMIO pages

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

## Initial invariants

- ROM reads return image bytes; ROM writes do not mutate ROM.
- Fixed RAM is byte-addressable and wraps only where CPU address arithmetic specifies it.
- MMIO accesses are routed by address and may have side effects.
- Device code receives register offsets, not unrestricted access to the whole address space.
- Banking changes which physical backing storage is visible; it does not copy data.
- Reset begins with a documented bank and VRAM page selection.

## Questions to settle in S00/S02

- How many physical RAM banks exist in version 1?
- Do unmapped/reserved reads return zero, the last bus value, or an explicit fault in debug mode?
- Are ROM writes ignored, logged, or exposed as a debugger fault?
- What reset values do all bank and device registers use?
