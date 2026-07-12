#![forbid(unsafe_code)]

use rb65_core::{bus::Bus, machine::Machine};

fn main() {
    const N: u64 = 100;
    let mut machine = Machine::new();
    for _ in 0..N {
        machine.step();
    }

    println!(
        "Steps: {}, Overflowed?: {}",
        machine.steps(),
        machine.overflowed()
    );

    let mut bus = Bus::default();
    bus.write(0x0200, 67);
    let value = bus.read(0x0200);
    println!("RAM Address: 0x200, Value: {value}");

    let mut rom = [0u8; 0x8000];
    rom[0] = 0xEA;
    let mut bus = Bus::new(rom);
    let value = bus.read(0x8000);

    println!("[Before Write] ROM Address: 0x8000, Value: {value:#04X}");
    bus.write(0x8000, 0xCA);
    let value_after = bus.read(0x8000);
    println!("[After Write: 0xCA -> 0x8000] ROM Address: 0x8000, Value: {value_after:#04X}");
}
