//! neo-snaps.library (steps 740 and 742): what the camera's program Snaps
//! needs beside JPEG: films of JPEG pictures (AVI, which every player
//! knows), and a sheet of paper found in a photo and made straight.
//!
//! No allocation, no unsafe; host tests.

#![cfg_attr(not(test), no_std)]

pub mod avi;
pub mod paper;

pub const NAME: &str = "neo-snaps.library";
pub const VERSION: &str = "0.1";
