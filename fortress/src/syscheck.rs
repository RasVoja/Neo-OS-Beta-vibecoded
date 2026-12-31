//! The protected system volume, first slice (step 342): `BOOT:` is the
//! system, read only, and every file on it is checked against the list of
//! SHA-256 sums that the build put on it (`SYSTEM.sha256`, made by
//! scripts/make-bootfs.sh). The start-up log says whether the system is
//! whole; `SYSCHECK` in Neo DOS checks it again and names a changed,
//! missing or extra file. The signature over that list (the Secure Boot
//! key of steps 113 to 117), the A and B copies and the snapshots before
//! every update are the next parts of step 342.
//!
//! Inspired by: the Amiga's Kickstart ROM checksum (1985), macOS's Signed
//! System Volume (Big Sur, 2020), ChromeOS verified boot with A and B
//! partitions (2009), Fedora Silverblue (2018) and `sha256sum -c` (GNU
//! coreutils).

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

/// The list's name on `BOOT:`.
pub const MANIFEST: &str = "SYSTEM.sha256";

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
    0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
    0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
    0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

fn block(h: &mut [u32; 8], b: &[u8]) {
    let mut w = [0u32; 64];
    for i in 0..16 {
        w[i] = u32::from_be_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }
    let mut v = *h;
    for i in 0..64 {
        let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
        let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
        let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
        let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
        let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
        let t2 = s0.wrapping_add(maj);
        v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
    }
    for i in 0..8 {
        h[i] = h[i].wrapping_add(v[i]);
    }
}

/// The SHA-256 sum of `data` (FIPS 180-4).
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut chunks = data.chunks_exact(64);
    for c in &mut chunks {
        block(&mut h, c);
    }
    let rest = chunks.remainder();
    let mut tail = [0u8; 128];
    tail[..rest.len()].copy_from_slice(rest);
    tail[rest.len()] = 0x80;
    let n = if rest.len() < 56 { 64 } else { 128 };
    tail[n - 8..n].copy_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for c in tail[..n].chunks_exact(64) {
        block(&mut h, c);
    }
    let mut out = [0u8; 32];
    for (i, v) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

fn hex(sum: &[u8; 32]) -> String {
    let mut s = String::new();
    for b in sum {
        let _ = write!(s, "{:02x}", b);
    }
    s
}

/// The result of a check: files whole, and the names that are not.
pub struct Report {
    pub whole: usize,
    pub changed: Vec<String>,
    pub missing: Vec<String>,
    pub extra: Vec<String>,
    pub has_list: bool,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.has_list && self.changed.is_empty() && self.missing.is_empty() && self.extra.is_empty()
    }
}

/// Checks every file of `BOOT:` against the list.
pub fn check() -> Report {
    check_on(true)
}

/// `check` on every processor (`spread`) or on this one, for `TUNE TEST`.
pub fn check_on(spread: bool) -> Report {
    let mut r = Report { whole: 0, changed: Vec::new(), missing: Vec::new(), extra: Vec::new(), has_list: false };
    let Some(fs) = crate::bootfs::image() else { return r };
    let Some(list) = fs.find(MANIFEST).and_then(|d| core::str::from_utf8(d).ok()) else { return r };
    r.has_list = true;
    let mut listed: Vec<&str> = Vec::new();
    let mut work: Vec<(&str, &str, Option<&[u8]>)> = Vec::new();
    for line in list.lines() {
        let mut w = line.split_whitespace();
        let (Some(sum), Some(name)) = (w.next(), w.next()) else { continue };
        let name = name.trim_start_matches('*').trim_start_matches("./");
        listed.push(name);
        work.push((name, sum, fs.find(name)));
    }
    // The sums on every processor at once, a file each (step 1481).
    let sums: Vec<crate::sync::SpinLock<[u8; 32]>> = work.iter().map(|_| crate::sync::SpinLock::new([0; 32])).collect();
    let job = |i: usize, _cpu: usize| {
        if let Some(data) = work[i].2 {
            *sums[i].lock() = sha256(data);
        }
    };
    if spread {
        crate::smp::parallel(work.len(), &job);
    } else {
        (0..work.len()).for_each(|i| job(i, 0));
    }
    for ((name, sum, data), got) in work.iter().zip(&sums) {
        match data {
            Some(_) if hex(&got.lock()).eq_ignore_ascii_case(sum) => r.whole += 1,
            Some(_) => r.changed.push(String::from(*name)),
            None => r.missing.push(String::from(*name)),
        }
    }
    for f in fs.files() {
        let name = f.name();
        if name != MANIFEST && !listed.contains(&name) {
            r.extra.push(String::from(name));
        }
    }
    r
}

/// One line for the start-up log.
pub fn boot_line() -> String {
    let r = check();
    if !r.has_list {
        return String::from("System volume: no SHA-256 list on BOOT: (an image made by hand); not checked.");
    }
    if r.ok() {
        alloc::format!("System volume: {} files whole (SHA-256), read only.", r.whole)
    } else {
        alloc::format!(
            "System volume: {} whole, {} changed, {} missing, {} not on the list. SYSCHECK names them.",
            r.whole,
            r.changed.len(),
            r.missing.len(),
            r.extra.len()
        )
    }
}

/// What `SYSCHECK` shows.
pub fn text() -> String {
    let r = check();
    let mut s = String::new();
    if !r.has_list {
        s.push_str("BOOT: has no SHA-256 list (SYSTEM.sha256), so it cannot be checked.\n");
        return s;
    }
    for n in &r.changed {
        let _ = writeln!(s, "  changed: {}", n);
    }
    for n in &r.missing {
        let _ = writeln!(s, "  missing: {}", n);
    }
    for n in &r.extra {
        let _ = writeln!(s, "  not on the list: {}", n);
    }
    if r.ok() {
        let _ = writeln!(
            s,
            "SYSCHECK: the system is whole: {} files on BOOT: match their SHA-256 sums. BOOT: is read only.",
            r.whole
        );
    } else {
        let _ = writeln!(
            s,
            "SYSCHECK: the system is NOT whole ({} files match). Make the USB stick again from the ISO.",
            r.whole
        );
    }
    s.push_str("The signature over the list, the A and B copies and snapshots before updates come next (step 342).\n");
    s
}

/// The sum of the empty input and of "abc", for the kernel self-test.
pub fn self_test() -> bool {
    hex(&sha256(b"abc")) == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        && hex(&sha256(b"")) == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        && hex(&sha256(&[b'a'; 1000])) == "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
}

/// How this start was checked (step 657), from the loader's words on the
/// command line: 0 nothing said (GRUB, the normal ISO); else 1 + Secure
/// Boot (0 off, 1 on, 2 setup) * 2 + files checked.
static CHAIN: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);

/// Reads `neo.sb=` and `neo.signed=` (the Neo loader of the Secure Boot
/// stick puts them there) and says in the log how far the chain reached.
pub fn note_chain(cmdline: &str) {
    let mut sb = None;
    let mut signed = false;
    for w in cmdline.split(' ') {
        match w {
            "neo.sb=on" => sb = Some(1u8),
            "neo.sb=off" => sb = Some(0),
            "neo.sb=setup" => sb = Some(2),
            "neo.signed=ok" => signed = true,
            _ => {}
        }
    }
    if let Some(sb) = sb {
        CHAIN.store(1 + sb * 2 + signed as u8, core::sync::atomic::Ordering::Relaxed);
    }
    crate::kprintln!("{}", chain_line());
}

fn chain_line() -> &'static str {
    match CHAIN.load(core::sync::atomic::Ordering::Relaxed) {
        0 => "Secure Boot: not used (started by GRUB, the normal stick).",
        4 => "Secure Boot: on; shim, loader, Fortress and BOOT: all checked.",
        3 => "Secure Boot: on; shim and loader checked, Fortress not (a loader built without sums).",
        6 => "Secure Boot: setup mode (no keys in the firmware); the loader checked Fortress and BOOT: anyway.",
        5 => "Secure Boot: setup mode (no keys in the firmware); nothing was checked before Fortress.",
        2 => "Secure Boot: off in the firmware; the loader checked Fortress and BOOT: anyway.",
        _ => "Secure Boot: off in the firmware; nothing was checked before Fortress.",
    }
}

/// What `SECUREBOOT` shows in Neo DOS (step 657): the chain of trust,
/// link by link, and what is still missing. Inspired by: UEFI Secure Boot
/// (2012), shim (2012), ChromeOS verified boot (2009) and macOS's Signed
/// System Volume (2020).
pub fn chain_text() -> String {
    let c = CHAIN.load(core::sync::atomic::Ordering::Relaxed);
    let mut s = String::new();
    let _ = writeln!(s, "{}", chain_line());
    let yes = |b: bool| if b { "yes" } else { "no " };
    let via_loader = c != 0;
    let sb_on = c == 3 || c == 4;
    let files = c > 0 && (c - 1) % 2 == 1;
    let _ = writeln!(s, "The chain of trust, link by link:");
    let _ = writeln!(s, "  {}  1 firmware checks the shim (Microsoft's key)", yes(sb_on));
    let _ = writeln!(s, "  {}  2 shim checks the Neo loader (Neo's signing key, enrolled as a MOK)", yes(sb_on));
    let _ = writeln!(s, "  {}  3 Neo loader checks Fortress (SHA-256 inside the signed loader)", yes(files));
    let _ =
        writeln!(s, "  {}  4 Neo loader checks the boot image BOOT: (SHA-256 inside the signed loader)", yes(files));
    let whole = check().ok();
    let _ = writeln!(s, "  {}  5 Fortress checks every file of BOOT: against SYSTEM.sha256", yes(whole));
    if !via_loader {
        let _ = writeln!(
            s,
            "Started by GRUB: links 1 to 4 need the Secure Boot stick (neo-boing-platinum-os-x86_64-secureboot.img)."
        );
    }
    let _ = writeln!(s, "Not yet: measured start into the TPM (step 641), A and B copies of BOOT: (step 342).");
    s
}
