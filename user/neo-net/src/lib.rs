//! neo-net.library (step 1346, first part): what internet radio needs of
//! the network, without allocation.
//!
//! - `tcp`: one client connection (RFC 9293): open, send a request, take
//!   the bytes in order, close. Fortress moves the frames.
//! - `http`: an address, a request, an answer's headers, and the ICY
//!   stream (names and song titles between the sound).
//! - `stations`: the lines of radio-browser.info's CSV station list.
//!
//! Inspired by: SHOUTcast (Nullsoft, Windows, 1998), Ditty's internet
//! radio (Sente, Haiku, 2026), radio-browser.info (2015).
#![cfg_attr(not(test), no_std)]

pub mod http;
pub mod stations;
pub mod tcp;
