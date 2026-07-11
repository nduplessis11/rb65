# Device Model

Status: **Draft 0.1**.

A device is a deterministic state machine reached through memory-mapped registers. The exact Rust trait is intentionally not fixed by the scaffold; Nick should derive it from the needs of S03 and later refactor from evidence.

## Useful conceptual operations

```text
reset
read register
write register
tick by elapsed emulated work
report pending interrupt
snapshot or inspect state
```

Not every device must implement these as one shared Rust trait. Prefer clear ownership over premature abstraction.

## Proposed register regions

### System/interrupt controller

- RAM bank selection
- pending interrupt bits
- interrupt mask
- write-one-to-clear acknowledgment
- machine control/debug status

### Video

- mode
- VRAM page
- status/vertical blank
- cursor metadata (optional hardware assistance)
- palette entries

### Keyboard

- event available/overflow status
- event data pop
- control/clear

### Timer

- control
- reload value
- current count
- acknowledgment

### Disk

- command
- status and error
- logical block address
- sector count
- byte-wide data register
- interrupt enable

### Serial

- data
- transmit/receive status
- control

### Sound

- channel frequency/period
- volume/waveform
- noise control
- global enable/status

## Side-effect discipline

Register documentation must say whether reads or writes have side effects. For example, reading keyboard data may pop the queue; reading status should not. Tests should distinguish peek/debug inspection from guest-visible reads when side effects matter.
