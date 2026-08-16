# S03 Lecture — From Reset Vector to One UART Byte

This lecture supports [S03 — Reset Vector to One UART Byte](../lessons/S03-reset-vector-to-one-uart-byte.md). The lesson defines the work and its acceptance criteria; this document explains the mechanisms behind it. For current progress and the exact next task, use [PROJECT_STATE.md](../teacher/PROJECT_STATE.md).

## The goal

At the end of S03, a tiny ROM program should cause one byte to appear in the host runner:

```text
ROM image
   │
   │ reset vector and instructions
   ▼
CPU ──read/write──> Bus ──write $C500──> Serial device
                                                │
                                                │ captured bytes
                                                ▼
                                             Runner
                                                │
                                                ▼
                                        host-visible output
```

Every arrow matters. If the runner inserts a byte directly into the serial device, or the CPU prints directly to the terminal, the demo may look correct while bypassing the hardware model that S03 is meant to prove.

The central invariant is:

> Guest code can affect a device only by executing an instruction that performs a normal bus access to the device's documented address.

## 1. Reset is a bus operation

A 65C02 does not begin at a hard-coded firmware address. On reset it reads two bytes from the top of the 16-bit address space:

| Address | Meaning |
|---|---|
| `$FFFC` | low byte of the reset address |
| `$FFFD` | high byte of the reset address |

The bytes are little-endian. If ROM contains `$00` at `$FFFC` and `$E0` at `$FFFD`, the program counter becomes `$E000`:

```text
high byte                 low byte
   $E0                       $00
    │                         │
    └────── ($E0 << 8) ──────┴──> $E000
```

In pseudocode:

```text
low  = bus.read($FFFC)
high = bus.read($FFFD)
pc   = (high << 8) | low
```

Do not read the ROM array directly from the CPU. Going through `Bus::read` proves that the vector addresses are decoded like every other CPU read and keeps the CPU independent of the physical memory layout.

### Reset state versus convenient state

The W65C02S hardware reset defines only part of the programmer-visible state. In particular, the interrupt-disable and decimal-mode status bits receive hardware-defined reset values; software initializes the general-purpose registers. RB65 should make every emulator state deterministic, but it should distinguish:

- behavior required for 65C02 compatibility,
- RB65's documented deterministic choices for otherwise unspecified state, and
- values that firmware must initialize before relying on them.

This prevents an accidental zero from silently becoming an undocumented hardware promise.

### Prediction checkpoint

Before writing a reset test, predict the program counter for each vector pair:

| `$FFFC` | `$FFFD` | Predicted PC |
|---:|---:|---:|
| `$00` | `$E0` | ? |
| `$34` | `$12` | ? |
| `$FF` | `$FF` | ? |

Then include a deliberately asymmetric pair such as `$34/$12` in the test. Symmetric values can hide a byte-order bug.

## 2. The smallest useful ROM

S03 needs a program that places a byte in the accumulator and stores it at the serial data register. A useful worked example is:

```asm
        LDA #$41       ; ASCII "A"
        STA $C500      ; serial data register
```

For a 65C02-compatible encoding, those five bytes are:

```text
Address   Bytes       Meaning
$E000    $A9 $41      LDA immediate, value $41
$E002    $8D $00 $C5  STA absolute, address $C500
```

The reset vector for this image is stored separately near the end of ROM:

```text
$FFFC    $00
$FFFD    $E0
```

This example is small enough to construct as a byte array. That keeps S03 focused on the machine path. Choosing and integrating an assembler becomes worthwhile when later firmware contains labels, loops, and branches.

The five-byte program does not define what happens after the store. A test may stop after the known instruction count. If the runner continues, it needs a deliberate stopping rule; falling into zero-filled ROM and treating unknown bytes as harmless instructions is not a rule.

## 3. Fetch, decode, execute

One CPU step performs one instruction-level state transition:

```text
fetch opcode at PC
        │
        ▼
advance PC
        │
        ▼
decode opcode
        │
        ▼
fetch operand byte(s), advancing PC for each
        │
        ▼
apply register, flag, memory, or device effects
```

A small byte-fetch helper can protect an important invariant:

```text
fetch_byte:
    value = bus.read(pc)
    pc = pc wrapping-add 1
    return value
```

The 16-bit program counter must use the CPU's chosen wrapping semantics rather than Rust debug-build overflow behavior.

### Instruction semantics are more than the happy-path value

For the two example instructions:

- `LDA #immediate` consumes two bytes, loads the accumulator, and updates the zero and negative flags.
- `STA absolute` consumes three bytes, writes the accumulator through the bus, and does not change arithmetic flags.
- Absolute addresses are encoded low byte first, so `$00 $C5` becomes `$C500`.

Even when this ROM does not branch on flags, implementing the full observable semantics of an opcode avoids creating a subtly incompatible instruction that later slices must repair.

### Program-counter trace

Starting at `$E000`, the example should produce this trace:

| Event | PC before | Bus activity | State afterward |
|---|---:|---|---|
| Fetch `LDA` opcode | `$E000` | read `$A9` from `$E000` | PC `$E001` |
| Fetch immediate operand | `$E001` | read `$41` from `$E001` | PC `$E002`, A `$41` |
| Fetch `STA` opcode | `$E002` | read `$8D` from `$E002` | PC `$E003` |
| Fetch address low byte | `$E003` | read `$00` from `$E003` | PC `$E004` |
| Fetch address high byte | `$E004` | read `$C5` from `$E004` | PC `$E005` |
| Execute store | `$E005` | write `$41` to `$C500` | serial contains `$41` |

Whether operand reads happen in separate public steps is an emulator API choice. The externally testable instruction result should still match this state transition.

## 4. Unknown opcodes must be visible

Silently treating every unimplemented opcode as `NOP` makes bugs look like successful execution. The CPU should report an unknown opcode explicitly through a deliberate interface, such as a typed error or step outcome.

A useful diagnostic preserves at least:

- the unknown opcode byte,
- the address from which it was fetched, and
- a documented program-counter state at the point of failure.

The exact Rust type should emerge from the current CPU and machine ownership design. S03 does not need a complete exception framework, debugger, or table-driven decoder.

Useful test question: if `$02` is at `$E000`, what does one CPU step return, and what is the PC afterward? Decide that contract before the assertion makes it accidental.

## 5. The bus turns an address into a device action

RB65's frozen logical map is:

| Region | Range | S03 behavior |
|---|---|---|
| RAM | `$0000-$BFFF` | reads and writes backing RAM |
| MMIO | `$C000-$CFFF` | routes live registers; reserved addresses read `$00` and discard writes |
| Unmapped | `$D000-$DFFF` | reads `$00`; discards writes |
| ROM | `$E000-$FFFF` | reads image bytes; discards writes |

The live serial register is `$C500`, offset `$00` in the serial page. A write of `$41` therefore becomes:

```text
CPU requests bus.write($C500, $41)
                    │
                    ▼
Bus recognizes serial page $C5xx
                    │
                    ▼
Bus passes offset $00 and value $41 to Serial
                    │
                    ▼
Serial appends $41 to its transmitted-byte buffer
```

The bus understands global addresses. A device understands only its own registers. Passing page offsets instead of raw 16-bit addresses keeps that boundary explicit and prevents a device from depending on the entire machine map.

### Why boundary tests matter again

The decoder changed from one RAM/ROM seam to four regions. Test values on both sides of each new seam:

```text
$BFFF | $C000
$CFFF | $D000
$DFFF | $E000
```

Also test `$C500` directly. A broad test at `$C123` cannot prove that the one live device register is routed correctly.

## 6. Hardware output is not host presentation

The serial device's deterministic responsibility is to retain transmitted bytes in order:

```text
transmit($41)  =>  [$41]
transmit($42)  =>  [$41, $42]
```

It should not call `println!`, interpret UTF-8, inspect a terminal, or read host time. Those are host concerns. The runner may inspect the captured slice and decide whether to display it as ASCII, hexadecimal, or both.

This division gives two useful properties:

1. Core tests can assert exact bytes without capturing terminal output.
2. Changing the host presentation cannot change guest-visible machine behavior.

Treating `$41` as the character `A` happens at the host boundary. Inside the machine it remains an eight-bit value.

## 7. Test the chain in layers

Each test should identify one failure boundary:

| Test | What it proves | Example failure it isolates |
|---|---|---|
| Serial unit test | transmitted bytes are retained in order | device state bug |
| Bus boundary tests | all region seams decode correctly | off-by-one range bug |
| UART routing test | `$C500` reaches serial offset `$00` | MMIO routing bug |
| Reset test | `$FFFC/$FFFD` form the PC in little-endian order | swapped vector bytes |
| Instruction tests | opcode semantics and PC advancement are correct | decoder or operand-fetch bug |
| Unknown-opcode test | unsupported execution is explicit | accidental silent `NOP` |
| End-to-end ROM test | reset, fetch, execute, bus, and serial compose | integration/ownership bug |
| Runner demo | captured core output becomes visible to the host user | presentation wiring bug |

The end-to-end test is essential, but it should not replace the smaller tests. If the final byte is missing, the smaller tests tell you which link in the chain broke.

A strong end-to-end setup contains only inputs a real machine could have:

- a ROM image with instructions,
- vector bytes at the documented vector offsets, and
- a fixed instruction budget or deliberate stop outcome.

The assertion observes the serial device's transmitted bytes. It does not call the serial device directly to arrange the result.

## 8. Suggested implementation sequence

Follow the exact next action in `PROJECT_STATE.md`; it overrides generic sequencing. Conceptually, S03 has these bounded stages:

1. Bring the bus into agreement with the frozen memory map and route `$C500`.
2. Define CPU register and reset state, including the vector byte order.
3. Add the minimal instruction subset with precise PC and flag behavior.
4. Compose CPU, bus, ROM, and serial ownership in the machine.
5. Prove the path with one end-to-end ROM test.
6. Let the runner present the already-captured byte.

Stop and run the smallest relevant test after each stage. Run `./scripts/verify.sh` before recording acceptance evidence.

## Common failure modes

- **Hard-coding `$E000` in CPU reset:** bypasses the reset vector and hides bus/ROM bugs.
- **Combining vector bytes in the wrong order:** starts execution at `$00E0` instead of `$E000`.
- **Reading ROM directly from the CPU:** couples the CPU to a particular bus layout.
- **Forgetting PC advancement for operands:** decodes operand data as the next opcode.
- **Using normal addition for CPU address wrap:** may panic in debug builds instead of emulating 16-bit behavior.
- **Implementing only the accumulator result of `LDA`:** leaves zero/negative flags incorrect.
- **Writing serial from the runner:** proves the device API, not guest execution.
- **Printing inside the core:** mixes deterministic hardware state with host policy.
- **Treating unknown opcodes as `NOP`:** hides malformed ROMs and decoder gaps.
- **Testing only middle addresses:** misses the boundary errors most likely in range decoding.
- **Adding a generic device trait immediately:** spends S03 design effort before two devices demonstrate a shared abstraction.

## Learning checkpoint: narrate the byte

Before S03 is complete, explain this sequence without referring to the implementation:

1. Where does the CPU get its first program-counter value?
2. Why is the low vector byte read first?
3. Which instruction puts `$41` in a register?
4. Which instruction creates the bus write?
5. Why does `$C500` select serial rather than RAM or ROM?
6. What state changes inside the serial device?
7. Why is terminal output outside the deterministic core?
8. How does an unknown opcode become observable?

If every transition can be named, the one visible byte is no longer magic; it is evidence that the first complete RB65 hardware path works.

## References

- [RB65 memory map](../architecture/MEMORY_MAP.md)
- [RB65 device model](../architecture/DEVICE_MODEL.md)
- [ADR-0002: 65C02-compatible baseline](../decisions/ADR-0002-65c02-compatible-baseline.md)
- [ADR-0005: frozen memory map with MMIO](../decisions/ADR-0005-frozen-memory-map-with-mmio.md)
- [ROM and boot contract](../specs/ROM_BOOT.md)
- [WDC W65C02S data sheet](https://www.westerndesigncenter.com/wdc/documentation/w65c02s.pdf)
