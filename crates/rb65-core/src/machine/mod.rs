//! Top-level machine ownership and deterministic stepping.
//!
//! S01 establishes the first machine state and step accounting. Host rendering and
//! input adapters should remain outside deterministic core transitions.

pub struct Machine {
    steps: u64,
    overflowed: bool, // latches true once steps attempt to exceed `u64::MAX`
}

impl Machine {
    pub fn new() -> Self {
        Self {
            steps: 0,
            overflowed: false,
        }
    }

    /// Advances the machine by one step.
    ///
    /// The count is monotonic and deterministic. At the ceiling it
    /// saturates `steps` at `u64::MAX`. It latches `overflowed` if next step would exceed `u64::MAX`.
    ///
    /// # Examples
    ///
    /// ```
    /// use rb65_core::machine::Machine;
    /// let mut machine = Machine::new();
    /// machine.step();
    /// assert_eq!(machine.steps(), 1);
    /// ```
    pub fn step(&mut self) {
        if self.overflowed() {
            return;
        }

        if self.steps() == u64::MAX {
            self.overflowed = true;
            return;
        }

        self.steps += 1;
    }

    pub fn steps(&self) -> u64 {
        self.steps
    }

    pub fn overflowed(&self) -> bool {
        self.overflowed
    }
}

impl Default for Machine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_machine_starts_at_zero_steps() {
        let machine = Machine::new();
        assert_eq!(machine.steps(), 0);
        assert!(!machine.overflowed());
    }

    #[test]
    fn step_advances_count_by_one() {
        let mut machine = Machine::new();
        machine.step();
        assert_eq!(machine.steps(), 1);
    }

    #[test]
    fn repeated_steps_accumulate() {
        let mut machine = Machine::new();

        for _ in 0..1000 {
            machine.step();
        }

        assert_eq!(machine.steps(), 1000);
    }

    #[test]
    fn two_machines_with_same_step_count_have_identical_steps() {
        let mut machine1 = Machine::new();
        let mut machine2 = Machine::new();

        for _ in 0..100 {
            machine1.step();
            machine2.step();
        }

        assert_eq!(machine1.steps(), machine2.steps());
    }

    #[test]
    fn reaching_ceiling_does_not_overflow() {
        let mut machine = Machine::new();
        machine.steps = u64::MAX - 1;

        machine.step();

        assert_eq!(machine.steps(), u64::MAX);
        assert!(!machine.overflowed());
    }

    #[test]
    fn stepping_at_ceiling_saturates_and_latches() {
        let mut machine = Machine::new();
        machine.steps = u64::MAX;

        machine.step();

        assert!(machine.overflowed());
        assert_eq!(machine.steps(), u64::MAX);
    }

    #[test]
    fn latch_persists_once_set() {
        let mut machine = Machine::new();
        machine.steps = 5; // Should not affect the an active-latch
        machine.overflowed = true;

        machine.step();
        assert!(machine.overflowed());
        assert_eq!(machine.steps(), 5);
    }
}
