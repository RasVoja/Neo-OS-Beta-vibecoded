//! `LIBS:filters/rtf.filter` (step 1667): Rich Text Format, read and
//! written.

#![no_std]
#![no_main]

mod job;

neo_rt::version!("rtf.filter 1.0 (1.1.2027)");

#[no_mangle]
fn neo_main() -> i64 {
    neo_rt::keep_version!();
    job::work(neo_office::rtf::read, Some(neo_office::rtf::write))
}
