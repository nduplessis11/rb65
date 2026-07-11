# ROM and Boot Contract

Status: **Draft 0.1**.

## Reset path

The CPU reads the reset vector from the top of ROM and begins firmware execution. Firmware should establish deterministic machine state before enabling interrupts.

Proposed firmware responsibilities:

1. initialize stack and bank registers,
2. initialize serial output,
3. optionally initialize text video,
4. perform a small sanity check,
5. print a banner,
6. attempt to read disk sector zero,
7. validate a boot signature,
8. jump to the boot load address,
9. enter the monitor on failure.

## Proposed boot sector

- Sector size: 512 bytes.
- Initial load address: `$0600`.
- The final two bytes contain a recognizable RB65 signature.
- Version 1 may load stage two from fixed sectors before filesystem-aware boot is introduced.

## Handoff record

Before S15 completes, define a small handoff record containing at least:

- boot device identifier,
- memory/bank state,
- firmware service version or absence,
- optional memory-size information.

The kernel must not depend on undocumented emulator-host state.
