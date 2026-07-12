#![forbid(unsafe_code)]

use rb65_core::machine::Machine;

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
}
