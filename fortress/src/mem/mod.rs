//! Memory management.

pub mod frame;
pub mod heap;
pub mod tlsf;

pub const PAGE_SIZE: u64 = 4096;
