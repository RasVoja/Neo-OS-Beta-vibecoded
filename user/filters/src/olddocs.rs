//! `LIBS:filters/olddocs.filter` (step 1668): QL Quill, WordStar, IFF
//! FTXT, ProWrite, the words of Wordworth and Final Writer, texts with a
//! printer's codes. Reads only.

#![no_std]
#![no_main]

mod job;

neo_rt::version!("olddocs.filter 1.0 (1.1.2027)");

#[no_mangle]
fn neo_main() -> i64 {
    neo_rt::keep_version!();
    job::work(neo_office::old::read, None)
}
