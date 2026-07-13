//! UART-like diagnostic and recovery device. First active device in S03.

#[derive(Default)]
pub struct Serial {
    transmitted: Vec<u8>,
}

impl Serial {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn transmit(&mut self, data: u8) {
        self.transmitted.push(data);
    }

    pub fn transmitted(&self) -> &[u8] {
        &self.transmitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_serial_has_empty_transmitted() {
        let serial = Serial::new();
        assert!(serial.transmitted().is_empty());
    }

    #[test]
    fn serial_transmits_single_byte() {
        let mut serial = Serial::default();
        serial.transmit(0x41);
        assert_eq!(serial.transmitted(), [0x41]);
    }

    #[test]
    fn serial_accumulates_transmitted_bytes() {
        let mut serial = Serial::new();
        serial.transmit(0x41);
        serial.transmit(0x42);
        assert_eq!(serial.transmitted(), [0x41, 0x42]);
    }
}
