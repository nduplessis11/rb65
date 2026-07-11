# Host Tools

Host-side utilities will be added only when needed by a vertical slice.

Expected tools include:

- ROM/image builder,
- disk formatter,
- file copy-in/copy-out,
- filesystem inspector,
- filesystem consistency checker,
- optional assembler/linker bootstrap tools.

These tools operate on image bytes. They must not become hidden guest services inside the emulator.
