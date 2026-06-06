//! `no_std` LR2021 radio driver primitives.

#![no_std]
#![deny(missing_docs)]
#![deny(unsafe_code)]

/// LR2021 command opcodes, parameter constants, IRQ bits, and status helpers.
pub mod op;
/// Module/profile data for known LR2021 boards and generic LF PA references.
pub mod profile;
/// Protocol-agnostic LR2021 radio implementation.
pub mod radio;

pub use op::*;
pub use profile::*;
pub use radio::*;
