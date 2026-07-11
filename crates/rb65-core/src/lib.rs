#![forbid(unsafe_code)]
//! Deterministic core state for the RB65 learning computer.
//!
//! The modules are intentionally empty at scaffold time. Each one is filled by a
//! vertical slice, with Nick writing the implementation and an AI acting as teacher.

pub mod bus;
pub mod cpu;
pub mod devices;
pub mod machine;

/// Stable project identity used only by the scaffold smoke test.
pub const PROJECT_NAME: &str = "RB65";
