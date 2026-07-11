# Guest Software

Everything here executes inside RB65 rather than on the host. The eventual build system and guest language choices are intentionally deferred.

- `firmware/`: reset ROM, monitor, and boot services.
- `kernel/`: interrupts, drivers, block layer, filesystem, loader, and system calls.
- `userland/`: shell and applications.

Do not use host filesystem or terminal conveniences to replace planned guest drivers.
