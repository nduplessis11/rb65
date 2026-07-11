# RB65 Architecture Overview

Status: **Proposed baseline**. Accept or revise during S00.

RB65 combines the understandable scale of an Apple II or Commodore 64 with an IBM-PC-like boot/storage path. It is a new virtual machine, not a compatibility emulator for an existing computer.

```text
Host
└── Rust emulator
    ├── CPU core
    ├── address bus and memory
    ├── memory-mapped devices
    ├── deterministic scheduler
    ├── debugger/front end
    └── raw disk/ROM image adapters

Guest
└── software written for RB65
    ├── ROM firmware and monitor
    ├── bootloader
    ├── kernel and drivers
    ├── filesystem
    ├── executable loader
    ├── shell
    └── applications
```

## Proposed version-one machine

| Area | Baseline |
|---|---|
| CPU | Documented 65C02-compatible instruction set |
| Logical address space | 64 KiB |
| Additional memory | Banked RAM and paged VRAM |
| ROM | 8 KiB at the top of address space |
| Text video | 80×25 cells with character and color attribute |
| Graphics | 320×200, 4-bit indexed color |
| Keyboard | Raw make/break queue |
| Timer | Programmable deterministic interrupt source |
| Storage | 512-byte-sector PIO block device |
| Serial | UART-like debug/recovery channel |
| Sound | Three tone channels and one noise source, late in roadmap |

## Hard boundary

The emulator models hardware. Guest software provides policy.

- The host may turn VRAM into pixels; the guest handles cursor movement and scrolling.
- The host may queue physical key events; the guest handles modifiers and layout.
- The host may transfer sectors; the guest defines files and directories.
- The host may produce samples from sound registers; the guest sequences music.

Host shortcuts that bypass a planned guest driver should be treated as temporary diagnostics and removed or clearly isolated.

## Determinism

Core machine behavior is driven by emulated steps/cycles, not host wall-clock time. Host input is converted into timestamped or ordered events before it reaches the machine. Rendering should observe machine state without mutating it.

## Versioning

Registers, file formats, and boot contracts begin as drafts. Once a slice depends on them, incompatible changes require an ADR and a version bump or migration plan.
