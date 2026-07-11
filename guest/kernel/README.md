# Guest Kernel

The kernel begins in S16 after the disk boot path is working. It will eventually own interrupt dispatch, console/keyboard/timer/disk drivers, the block cache, RFS-1, the executable loader, and system calls.
