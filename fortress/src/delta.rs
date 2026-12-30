//! Differential updates, step 280 (docs/INSTALLER.md, *Renewal, the
//! Grunch way*): an update package may carry `<file>.delta` in place of a
//! whole file. The delta says how to build the new file from the one that
//! is installed now: pieces copied from the old file and the new bytes in
//! between, so a small fix travels as a few hundred KiB and not as the
//! whole kernel. `scripts/make-update-package.sh` makes it with a rolling
//! checksum (the rsync way) when `NEO_UPDATE_BASE` names the old package.
//!
//! Format (little endian): `NEODELTA1\n`, the new length (u64), the
//! SHA-256 of the old file, the SHA-256 of the new file, the number of
//! pieces (u32), then each piece: `1` + offset in the old file (u64) +
//! length (u32), or `2` + length (u32) + the bytes. The kernel builds the
//! new file in memory and keeps it only when both sums match.
//!
//! Inspired by: rsync (Andrew Tridgell, 1996), OSTree static deltas
//! (2012), zchunk (2018), Grunch on MorphOS (around 2012).

use alloc::vec::Vec;

pub const MAGIC: &[u8] = b"NEODELTA1\n";

/// What a delta holds before it is applied.
pub struct Info {
    pub new_len: u64,
    pub old_sum: [u8; 32],
    pub new_sum: [u8; 32],
    pub pieces: u32,
}

fn take<'a>(d: &mut &'a [u8], n: usize) -> Result<&'a [u8], &'static str> {
    if d.len() < n {
        return Err("the delta is cut short");
    }
    let (a, b) = d.split_at(n);
    *d = b;
    Ok(a)
}

fn u32le(d: &mut &[u8]) -> Result<u32, &'static str> {
    Ok(u32::from_le_bytes(take(d, 4)?.try_into().unwrap()))
}

fn u64le(d: &mut &[u8]) -> Result<u64, &'static str> {
    Ok(u64::from_le_bytes(take(d, 8)?.try_into().unwrap()))
}

/// Reads a delta's header and walks its pieces without building anything.
pub fn info(delta: &[u8]) -> Result<Info, &'static str> {
    let mut d = delta;
    if take(&mut d, MAGIC.len())? != MAGIC {
        return Err("not a Neo delta");
    }
    let new_len = u64le(&mut d)?;
    let old_sum: [u8; 32] = take(&mut d, 32)?.try_into().unwrap();
    let new_sum: [u8; 32] = take(&mut d, 32)?.try_into().unwrap();
    let pieces = u32le(&mut d)?;
    let mut total = 0u64;
    for _ in 0..pieces {
        match take(&mut d, 1)?[0] {
            1 => {
                let _ = u64le(&mut d)?;
                total += u32le(&mut d)? as u64;
            }
            2 => {
                let n = u32le(&mut d)? as usize;
                take(&mut d, n)?;
                total += n as u64;
            }
            _ => return Err("a piece of an unknown kind"),
        }
    }
    if total != new_len || !d.is_empty() {
        return Err("the pieces do not add up to the new file");
    }
    Ok(Info { new_len, old_sum, new_sum, pieces })
}

/// Builds the new file from `old` and the delta; both SHA-256 sums are
/// checked (the old file must be the one the delta was made against).
pub fn apply(old: &[u8], delta: &[u8], sha256: fn(&[u8]) -> [u8; 32]) -> Result<Vec<u8>, &'static str> {
    let head = info(delta)?;
    if sha256(old) != head.old_sum {
        return Err("the installed file is not the one this delta was made for (use the full update file)");
    }
    if head.new_len > 256 << 20 {
        return Err("the new file would be too big");
    }
    let mut out = Vec::with_capacity(head.new_len as usize);
    let mut d = &delta[MAGIC.len() + 8 + 64 + 4..];
    for _ in 0..head.pieces {
        match take(&mut d, 1)?[0] {
            1 => {
                let at = u64le(&mut d)? as usize;
                let n = u32le(&mut d)? as usize;
                let piece =
                    old.get(at..at.checked_add(n).ok_or("a piece past the end")?).ok_or("a piece past the old file")?;
                out.extend_from_slice(piece);
            }
            _ => {
                let n = u32le(&mut d)? as usize;
                out.extend_from_slice(take(&mut d, n)?);
            }
        }
    }
    if sha256(&out) != head.new_sum {
        return Err("the built file does not match its SHA-256");
    }
    Ok(out)
}
