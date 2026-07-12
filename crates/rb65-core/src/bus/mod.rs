//! Address decoding and memory access.
//!
//! First implementation work begins in S02. Avoid choosing a general-purpose bus
//! abstraction before the RAM/ROM invariants and MMIO needs are demonstrated.

/// First ROM address; RAM occupies everything below it.
const ROM_BASE: u16 = 0x8000;
const RAM_LEN: usize = ROM_BASE as usize;
const ROM_LEN: usize = ROM_BASE as usize;

pub struct Bus {
    ram: [u8; RAM_LEN],
    rom: [u8; ROM_LEN],
}

impl Default for Bus {
    fn default() -> Self {
        Self::new([0; ROM_LEN])
    }
}

impl Bus {
    pub fn new(rom: [u8; ROM_LEN]) -> Self {
        Self {
            ram: [0; RAM_LEN],
            rom,
        }
    }

    #[must_use]
    pub fn read(&self, addr: u16) -> u8 {
        if addr < ROM_BASE {
            self.ram[addr as usize]
        } else {
            let addr = addr - ROM_BASE;
            self.rom[addr as usize]
        }
    }

    /// Writes `value` to `addr`,
    ///
    /// RAM (`0x0000-0x7FFF`) is written. Writes to the ROM region
    /// (`0x8000-0xFFFF`) are silently discarded — ROM is immutable
    /// after load (see ADR-0004).
    pub fn write(&mut self, addr: u16, value: u8) {
        if addr < ROM_BASE {
            self.ram[addr as usize] = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_from_ram_at_low_addr_boundary() {
        let mut bus = Bus::default();
        bus.ram[0x0000] = 67;

        let byte = bus.read(0x0000);
        assert_eq!(byte, 67);
    }

    #[test]
    fn reads_from_ram_at_high_addr_boundary() {
        let mut bus = Bus::default();
        bus.ram[RAM_LEN - 1] = 67;

        let byte = bus.read(ROM_BASE - 1);
        assert_eq!(byte, 67);
    }

    #[test]
    fn reads_from_rom_at_low_addr_boundary() {
        let mut bus = Bus::default();
        bus.rom[0x0000] = 67;

        let byte = bus.read(ROM_BASE);
        assert_eq!(byte, 67);
    }

    #[test]
    fn reads_from_rom_at_high_addr_boundary() {
        let mut bus = Bus::default();
        bus.rom[ROM_LEN - 1] = 67;

        let byte = bus.read(u16::MAX);
        assert_eq!(byte, 67);
    }

    #[test]
    fn writes_to_ram_at_low_addr_boundary() {
        let mut bus = Bus::default();

        bus.write(0x0000, 67);
        assert_eq!(bus.ram[0x0000], 67);
    }

    #[test]
    fn writes_to_ram_at_high_addr_boundary() {
        let mut bus = Bus::default();

        bus.write(ROM_BASE - 1, 67);
        assert_eq!(bus.ram[RAM_LEN - 1], 67);
    }

    #[test]
    fn writes_to_rom_at_low_addr_boundary_noop() {
        let mut bus = Bus::default();

        assert_eq!(bus.rom[0x0000], 0);
        bus.write(ROM_BASE, 67);
        assert_eq!(bus.rom[0x0000], 0);
    }

    #[test]
    fn writes_to_rom_at_high_addr_boundary_noop() {
        let mut bus = Bus::default();

        assert_eq!(bus.rom[ROM_LEN - 1], 0);
        bus.write(0xFFFF, 67);
        assert_eq!(bus.rom[ROM_LEN - 1], 0);
    }

    #[test]
    fn ram_roundtrip_over_all_byte_values() {
        let mut bus = Bus::default();
        for v in 0..=u8::MAX {
            bus.write(0x1234, v);
            assert_eq!(bus.read(0x1234), v);
        }
    }

    #[test]
    fn rom_reads_from_passed_image() {
        let mut image = [0u8; ROM_LEN];
        image[ROM_LEN - 1] = 42;
        let bus = Bus::new(image);
        assert_eq!(bus.read(u16::MAX), 42);
    }
}
