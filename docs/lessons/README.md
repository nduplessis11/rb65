# Lesson Index

Use only the active lesson named in `docs/teacher/PROJECT_STATE.md`. Later lessons are visible for orientation, not invitations to skip ahead.

| Lesson | End-of-slice demonstration |
|---|---|
| [S00 — Foundation and Local Verification](./S00-foundation-and-local-verification.md) | The untouched scaffold builds, formats, lints, and tests locally; the baseline ADRs have explicit statuses. |
| [S01 — Deterministic Machine Heartbeat](./S01-deterministic-machine-heartbeat.md) | A headless run advances a machine by an exact requested number of steps and reports deterministic state. |
| [S02 — RAM, ROM, and Address Bus](./S02-ram-rom-and-address-bus.md) | Tests and a small runner diagnostic prove fixed RAM mutability, ROM immutability, and correct address decoding. |
| [S03 — Reset Vector to One UART Byte](./S03-reset-vector-to-one-uart-byte.md) | A ROM reset sequence executes through the emulated CPU and writes one visible byte through an emulated serial register. |
| [S04 — ROM Banner Loop](./S04-rom-banner-loop.md) | Firmware prints `RB65 READY` from a zero-terminated ROM string. |
| [S05 — Stack and Subroutines](./S05-stack-and-subroutines.md) | The banner is printed through a callable ROM routine and execution returns to a known halt/idle point. |
| [S06 — ALU, Flags, and Checksum Demo](./S06-alu-flags-and-checksum.md) | A ROM computes a known checksum and emits `PASS` or a diagnostic value through serial. |
| [S07 — Addressing Modes and Memory Copy](./S07-addressing-modes-and-memory-copy.md) | A ROM copies a patterned block across RAM and verifies the result. |
| [S08 — Interrupts and CPU Confidence Gate](./S08-interrupts-and-cpu-confidence-gate.md) | A controlled IRQ/NMI test changes guest state and the selected CPU confidence suite passes. |
| [S09 — Host Debugger](./S09-host-debugger.md) | A user can pause, inspect registers/memory, single-step, set a breakpoint, and resume without changing guest-visible behavior. |
| [S10 — Text Video Hardware](./S10-text-video-hardware.md) | Known text-cell bytes in VRAM become a deterministic host-visible frame or image dump. |
| [S11 — ROM Console Driver](./S11-rom-console-driver.md) | Firmware writes lines, handles newline/backspace, and scrolls text using only video registers/VRAM. |
| [S12 — Raw Keyboard Input](./S12-raw-keyboard-input.md) | Press and release events enter an MMIO queue and firmware echoes translated input. |
| [S13 — Timer and Interrupt Controller](./S13-timer-and-interrupt-controller.md) | A guest tick counter advances at a deterministic emulated interval and appears on console/serial. |
| [S14 — PIO Disk Sector I/O](./S14-pio-disk-sector-io.md) | The monitor reads sector zero through MMIO and prints a recognizable byte range. |
| [S15 — Boot Sector and Stage-Two Loader](./S15-boot-sector-and-stage-two.md) | ROM loads a boot sector, validates it, and transfers control to stage two from the disk image. |
| [S16 — Kernel Handoff and Console Ownership](./S16-kernel-handoff-and-console.md) | Stage two loads a kernel image; the kernel initializes interrupts and prints through its own console driver. |
| [S17 — Block Cache and Read-Only RFS-1](./S17-block-cache-and-read-only-rfs1.md) | The kernel mounts an RFS-1 image and reads exact bytes from a named file. |
| [S18 — Interactive Shell with ls and cat](./S18-shell-ls-and-cat.md) | Keyboard input drives a shell that lists the root directory and prints a file. |
| [S19 — Writable RFS-1 and fsck](./S19-writable-rfs1-and-fsck.md) | A file is created, written, remounted, read back, deleted, and the image passes a consistency check. |
| [S20 — RBX1 Executable Loader](./S20-rbx1-executable-loader.md) | The shell loads a file, runs a native guest program, and returns through a documented exit path. |
| [S21 — Graphics Mode](./S21-graphics-mode.md) | A guest program draws a known 320×200 indexed-color pattern through paged VRAM. |
| [S22 — Programmable Sound](./S22-programmable-sound.md) | Guest register writes produce a deterministic tone/noise sample sequence and an audible host demo when enabled. |
| [S23 — Self-Hosting and Version-One Release](./S23-self-hosting-and-v1-release.md) | A guest-side language or assembler creates a useful artifact, and a fresh clone can reproduce the version-one machine and disk image. |
