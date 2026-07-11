//! Memory-mapped RB65 devices.
//!
//! Do not force every device behind one trait until at least two concrete devices
//! demonstrate the common operations that are actually useful.

pub mod disk;
pub mod keyboard;
pub mod serial;
pub mod sound;
pub mod timer;
pub mod video;
