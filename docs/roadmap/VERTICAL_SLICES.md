# Vertical-Slice Roadmap

Each slice crosses as many layers as needed to produce a visible or strongly testable behavior. The order minimizes long periods of invisible infrastructure and preserves a working recovery path.

| ID | Demonstration | Main learning focus | Depends on |
|---|---|---|---|
| S00 | Clean local verification and accepted baseline | Workflow, evidence, architecture decisions | — |
| S01 | Deterministic heartbeat/trace | State machines, cycle accounting, tests | S00 |
| S02 | RAM/ROM boundary tests | Address decoding, mutability, wraparound | S01 |
| S03 | ROM emits one byte through UART | Reset vector, fetch/decode/execute, MMIO | S02 |
| S04 | ROM prints `RB65 READY` | Indexing, branches, loops | S03 |
| S05 | Banner uses a callable print routine | Stack, JSR/RTS, calling convention | S04 |
| S06 | ROM computes and reports a checksum | ALU, flags, decimal-mode policy | S05 |
| S07 | ROM copies a page of memory | Addressing modes, page boundaries | S06 |
| S08 | Timer-like test IRQ changes guest state | Interrupt sequencing, CPU confidence | S07 |
| S09 | Pause, inspect, step, break, resume | Non-invasive observability | S08 |
| S10 | Text cells appear in a host frame | VRAM, attributes, rendering boundary | S09 |
| S11 | Guest console scrolls text | Driver vs hardware responsibility | S10 |
| S12 | Key press/release reaches guest queue | Event translation, buffering, overflow | S11 |
| S13 | Guest clock advances by IRQ | Timer registers, masking, acknowledgment | S12 |
| S14 | Monitor dumps disk sector zero | PIO protocol, errors, raw sectors | S13 |
| S15 | Machine boots stage two from disk | Boot contracts, signatures, loading | S14 |
| S16 | Kernel owns console and IRQ dispatch | Handoff ABI, driver initialization | S15 |
| S17 | Kernel opens and reads a file | Block cache, allocation chains, mount | S16 |
| S18 | Interactive `ls` and `cat` | Shell loop, directory API, TTY input | S17 |
| S19 | Create/write/delete survives remount | Mutation ordering, fsck, corruption tests | S18 |
| S20 | Shell launches a native program | Executable ABI, loader, exit path | S19 |
| S21 | Program draws indexed-color graphics | Packed pixels, palette, VRAM paging | S20 |
| S22 | Program plays deterministic tones/noise | Register synthesis, sample timing | S21 |
| S23 | Guest tool produces a useful artifact | Self-hosting, release criteria, spec freeze | S22 |

## Iteration policy

A slice may be subdivided during teaching, but it should not be silently combined with the next slice. A subdivision inherits the parent acceptance criteria and is recorded in `PROJECT_STATE.md` as, for example, `S06.1`.

## Architecture checkpoints

Pause for a design review after S03, S08, S16, and S20. These checkpoints are opportunities to remove accidental complexity, not excuses to rewrite stable behavior.

## Deferred ideas

Keep these out of version 1 unless an accepted ADR changes scope:

- cycle-perfect reproduction of a commercial machine,
- networking,
- host-directory passthrough as a guest filesystem,
- virtual memory or memory protection,
- multi-core emulation,
- JIT compilation,
- plugin frameworks,
- complex GUI tooling before the headless core is reliable.
