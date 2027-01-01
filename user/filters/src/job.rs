//! What every filter does: takes the memory it was given as handle 0,
//! does what its first page asks, and ends (`neo_office::filter`).

use neo_office::filter::{long, serve, Reader, Writer, PAGE};

pub fn work(read: Reader, write: Option<Writer>) -> i64 {
    let Ok(at) = neo_rt::map_device(0) else { return 21 };
    // Safe: the system gives at least one page, and the whole of what the
    // first page says; nobody else touches it until this program ends.
    let Some(n) = long(unsafe { core::slice::from_raw_parts(at, PAGE) }) else { return 22 };
    serve(unsafe { core::slice::from_raw_parts_mut(at, n) }, read, write)
}
