//! The Installer's writing part (steps 674 to 681): `INSTALL DO`,
//! `INSTALL UNDO` and `INSTALL CHECK`.
//!
//! Neo DOS makes the plan (step 231) and hands it here in words:
//! `do <disk> <first byte> <bytes> <EFI partition>`. The kernel checks
//! everything again before it writes a byte: a valid GPT on both ends of
//! the disk (both CRCs), the new partition inside the usable space and
//! clear of every other one, a free slot in the table, the EFI partition a
//! FAT one with room, and every file it will copy at hand. Then it opens
//! only these byte ranges of the PC's disk for writing (blockdev's guard):
//! the two partition tables, the new partition and the EFI partition.
//! Windows' own partitions cannot be written even by mistake.
//!
//! The order keeps the disk bootable at every moment: the files go to
//! `\EFI\neo\` first (Windows' `\EFI\Microsoft\` is never touched), then
//! the Neo partition gets its first file, then the backup table and last
//! the primary table, then the UEFI boot entry. The old tables are kept in
//! `\EFI\neo\gpt-before.bin` and the undo record in `\EFI\neo\undo.txt`.
//!
//! Inspired by: the Haiku Installer (2000s), Ubuntu's *Install alongside*
//! (Ubiquity, 2009), GPT fdisk (`sgdisk`, 2009), efibootmgr (2001).

use crate::blockdev::{self, Dev, Part};
use crate::fat::Fat;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write;

/// Neo's GPT partition type: B0C8A6E2-6E65-4F00-8A1B-4E424F534C54
/// (the last eight bytes spell "NBOSLT").
pub const NEO_TYPE: [u8; 16] =
    [0xE2, 0xA6, 0xC8, 0xB0, 0x65, 0x6E, 0x00, 0x4F, 0x8A, 0x1B, 0x4E, 0x42, 0x4F, 0x53, 0x4C, 0x54];
/// EFI system partition: C12A7328-F81F-11D2-BA4B-00A0C93EC93B.
const ESP_TYPE: [u8; 16] =
    [0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11, 0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E, 0xC9, 0x3B];

const FOLDER: &str = "EFI/neo";
/// The description of Neo's UEFI boot entry.
pub const ENTRY_NAME: &str = "Neo Boing Platinum OS";
/// The Neo partition's first file.
const FIRST_FILE: &str = "neo-installed.txt";

/// A GUID as text (the mixed-endian GPT form).
pub fn guid_text(g: &[u8; 16]) -> String {
    alloc::format!(
        "{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        u32::from_le_bytes([g[0], g[1], g[2], g[3]]),
        u16::from_le_bytes([g[4], g[5]]),
        u16::from_le_bytes([g[6], g[7]]),
        g[8],
        g[9],
        g[10],
        g[11],
        g[12],
        g[13],
        g[14],
        g[15]
    )
}

/// Text back into a GUID.
pub fn parse_guid(t: &str) -> Option<[u8; 16]> {
    let hex: Vec<u8> = t.bytes().filter(|&c| c != b'-').collect();
    if hex.len() != 32 || t.len() != 36 {
        return None;
    }
    let mut b = [0u8; 16];
    for (i, x) in b.iter_mut().enumerate() {
        *x = u8::from_str_radix(core::str::from_utf8(&hex[2 * i..2 * i + 2]).ok()?, 16).ok()?;
    }
    // The first three groups are stored little-endian.
    b[0..4].reverse();
    b[4..6].reverse();
    b[6..8].reverse();
    Some(b)
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn le64(b: &[u8], at: usize) -> u64 {
    let mut x = [0u8; 8];
    x.copy_from_slice(&b[at..at + 8]);
    u64::from_le_bytes(x)
}

/// A disk's GPT, both copies checked.
struct Gpt {
    dev: Dev,
    bs: u64,
    header: Vec<u8>,
    entries: Vec<u8>,
    count: usize,
    size: usize,
    first_usable: u64,
    last_usable: u64,
    /// The backup header's sector (the disk's last).
    alt: u64,
    /// Where the backup copy of the entries starts.
    alt_entries: u64,
}

impl Gpt {
    fn entry(&self, i: usize) -> &[u8] {
        &self.entries[i * self.size..(i + 1) * self.size]
    }
    fn entry_mut(&mut self, i: usize) -> &mut [u8] {
        &mut self.entries[i * self.size..(i + 1) * self.size]
    }
    fn used(&self, i: usize) -> bool {
        self.entry(i)[..16].iter().any(|&b| b != 0)
    }
    /// (first sector, last sector) of entry `i`.
    fn range(&self, i: usize) -> (u64, u64) {
        (le64(self.entry(i), 32), le64(self.entry(i), 40))
    }
    fn entry_sectors(&self) -> u64 {
        ((self.count * self.size) as u64).div_ceil(self.bs)
    }
    /// The byte ranges the tables take: the start (MBR, header, entries)
    /// and the end (backup entries and header).
    fn table_ranges(&self) -> [(u64, u64); 2] {
        [(0, (2 + self.entry_sectors()) * self.bs), (self.alt_entries * self.bs, (self.alt + 1) * self.bs)]
    }
}

fn read_gpt(dev: Dev) -> Result<Gpt, &'static str> {
    let (bs, blocks) = blockdev::geometry(dev)?;
    let bs = bs as u64;
    let mut h = alloc::vec![0u8; bs as usize];
    blockdev::read_bytes(dev, bs, &mut h)?;
    if &h[0..8] != b"EFI PART" {
        return Err("the disk has no GPT partition table (an MBR disk needs another way, later)");
    }
    let hsize = le32(&h, 12) as usize;
    if !(92..=bs as usize).contains(&hsize) {
        return Err("odd GPT header size");
    }
    let mut c = h[..hsize].to_vec();
    c[16..20].fill(0);
    if crate::diskfs::crc32(&c) != le32(&h, 16) {
        return Err("the GPT header's CRC is wrong: the table is damaged, Neo writes nothing");
    }
    let count = le32(&h, 80) as usize;
    let size = le32(&h, 84) as usize;
    if !(128..=512).contains(&size) || count == 0 || count > 1024 {
        return Err("odd GPT entries");
    }
    let mut entries = alloc::vec![0u8; count * size];
    blockdev::read_bytes(dev, le64(&h, 72) * bs, &mut entries)?;
    if crate::diskfs::crc32(&entries) != le32(&h, 88) {
        return Err("the GPT entries' CRC is wrong: the table is damaged, Neo writes nothing");
    }
    let alt = le64(&h, 32);
    if alt >= blocks || alt < 34 {
        return Err("the backup GPT is not at the end of the disk");
    }
    // The backup header must be there and match.
    let mut b = alloc::vec![0u8; bs as usize];
    blockdev::read_bytes(dev, alt * bs, &mut b)?;
    if &b[0..8] != b"EFI PART" || le32(&b, 88) != le32(&h, 88) {
        return Err("the backup GPT at the end of the disk differs from the first: repair it first (in Windows: diskpart, or gdisk)");
    }
    let alt_entries = le64(&b, 72);
    let gpt = Gpt {
        dev,
        bs,
        first_usable: le64(&h, 40),
        last_usable: le64(&h, 48),
        header: h,
        entries,
        count,
        size,
        alt,
        alt_entries,
    };
    if alt_entries + gpt.entry_sectors() > alt || alt_entries <= gpt.last_usable {
        return Err("the backup GPT entries are not where they should be");
    }
    Ok(gpt)
}

/// Writes both copies: the backup first, the primary last.
fn write_gpt(g: &mut Gpt) -> Result<(), &'static str> {
    let crc = crate::diskfs::crc32(&g.entries);
    let hsize = le32(&g.header, 12) as usize;
    let mut primary = g.header.clone();
    primary[88..92].copy_from_slice(&crc.to_le_bytes());
    primary[16..20].fill(0);
    let c = crate::diskfs::crc32(&primary[..hsize]);
    primary[16..20].copy_from_slice(&c.to_le_bytes());
    let mut backup = g.header.clone();
    backup[24..32].copy_from_slice(&g.alt.to_le_bytes());
    backup[32..40].copy_from_slice(&1u64.to_le_bytes());
    backup[72..80].copy_from_slice(&g.alt_entries.to_le_bytes());
    backup[88..92].copy_from_slice(&crc.to_le_bytes());
    backup[16..20].fill(0);
    let c = crate::diskfs::crc32(&backup[..hsize]);
    backup[16..20].copy_from_slice(&c.to_le_bytes());
    blockdev::write_bytes(g.dev, g.alt_entries * g.bs, &g.entries)?;
    blockdev::write_bytes(g.dev, g.alt * g.bs, &backup)?;
    blockdev::write_bytes(g.dev, le64(&g.header, 72) * g.bs, &g.entries)?;
    blockdev::write_bytes(g.dev, g.bs, &primary)?;
    g.header = primary;
    Ok(())
}

fn disk_dev(name: &str) -> Result<Dev, &'static str> {
    #[cfg(target_arch = "x86_64")]
    if name.eq_ignore_ascii_case("nvme") && crate::nvme::sectors().is_some() {
        return Ok(Dev::Nvme);
    }
    // SATA disks (step 685): SATA0, SATA1...
    #[cfg(target_arch = "x86_64")]
    if let Some(i) = name.to_ascii_uppercase().strip_prefix("SATA").and_then(|n| n.parse::<u8>().ok()) {
        if (i as usize) < crate::ahci::count() {
            return Ok(Dev::Sata(i));
        }
    }
    if name.eq_ignore_ascii_case("dh0") && crate::virtio_blk::sectors().is_some() && !crate::virtio_blk::ram_disk() {
        return Ok(Dev::Dh0);
    }
    Err("no such disk to install on (PART shows the disks; namespaces and sticks are not install targets)")
}

/// Sixteen bytes nobody else has: SHA-256 of the time stamp counter, the
/// clock and the disk's own GUID, made a version 4 GUID.
fn new_guid(seed: &[u8]) -> [u8; 16] {
    let mut s = Vec::from(seed);
    #[cfg(target_arch = "x86_64")]
    s.extend_from_slice(&crate::arch::rdtsc().to_le_bytes());
    s.extend_from_slice(&crate::clock::unix_seconds().to_le_bytes());
    let h = crate::syscheck::sha256(&s);
    let mut g = [0u8; 16];
    g.copy_from_slice(&h[..16]);
    g[7] = (g[7] & 0x0F) | 0x40;
    g[8] = (g[8] & 0x3F) | 0x80;
    g
}

/// What the Installer copies: (name in \EFI\neo\, bytes, needed).
fn payload() -> Vec<(&'static str, &'static [u8], bool)> {
    #[cfg(target_arch = "x86_64")]
    let extra = crate::pvh::extra_module;
    #[cfg(not(target_arch = "x86_64"))]
    let extra = |_: &str| -> Option<&'static [u8]> { None };
    let mut v = Vec::new();
    let boot = crate::bootfs::image().map(|b| b.data());
    v.push(("grubx64.efi", extra("install:grubx64.efi").unwrap_or(&[]), true));
    v.push(("fortress", extra("install:fortress").unwrap_or(&[]), true));
    v.push(("bootfs.tar", boot.unwrap_or(&[]), true));
    for (name, module) in [
        ("shimx64.efi", "install:shimx64.efi"),
        ("mmx64.efi", "install:mmx64.efi"),
        ("neo-secure-boot.der", "install:neo-secure-boot.der"),
    ] {
        if let Some(b) = extra(module) {
            v.push((name, b, false));
        }
    }
    v
}

/// The file the firmware entry starts: the shim when there is one (Secure
/// Boot), else the Neo loader.
fn loader_path(files: &[(&str, &[u8], bool)]) -> &'static str {
    if files.iter().any(|f| f.0 == "shimx64.efi") {
        "\\EFI\\neo\\shimx64.efi"
    } else {
        "\\EFI\\neo\\grubx64.efi"
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{:02x}", x);
        s
    })
}

/// `INSTALL DO`: carry out the plan. `words` are `<disk> <first byte>
/// <bytes> <EFI partition>`; `script` is the Windows script (step 679).
fn install_do(words: &[&str], script: &str) -> Result<String, String> {
    let mut out = String::new();
    let [disk, start, bytes, esp_num, ..] = words else {
        return Err(String::from("INSTALL DO needs the plan (Neo DOS makes it)."));
    };
    let dev = disk_dev(disk).map_err(String::from)?;
    let start: u64 = start.parse().map_err(|_| String::from("bad first byte"))?;
    let bytes: u64 = bytes.parse().map_err(|_| String::from("bad size"))?;
    let esp_num: usize = esp_num.parse().map_err(|_| String::from("bad EFI partition number"))?;
    let mut g = read_gpt(dev).map_err(String::from)?;
    let bs = g.bs;
    let mib = 1 << 20;
    if start % mib != 0 || bytes % mib != 0 || bytes < 16 * mib {
        return Err(String::from("the new partition must be whole MiB, at least 16 MiB"));
    }
    let (first, last) = (start / bs, (start + bytes) / bs - 1);
    if first < g.first_usable || last > g.last_usable {
        return Err(String::from("the new partition would be outside the disk's usable space"));
    }
    for i in 0..g.count {
        if g.used(i) {
            let (a, b) = g.range(i);
            if a <= last && first <= b {
                return Err(alloc::format!("the new partition would overlap partition {}: Neo writes nothing", i + 1));
            }
            if g.entry(i)[..16] == NEO_TYPE {
                return Err(String::from("Neo is already installed on this disk (INSTALL CHECK; INSTALL UNDO first)"));
            }
        }
    }
    let slot = (0..g.count).find(|&i| !g.used(i)).ok_or_else(|| String::from("the partition table is full"))?;
    let e = esp_num
        .checked_sub(1)
        .filter(|&e| e < g.count && g.used(e))
        .ok_or_else(|| String::from("no such EFI partition"))?;
    if g.entry(e)[..16] != ESP_TYPE {
        return Err(alloc::format!("partition {} is not the EFI system partition", esp_num));
    }
    let (ea, eb) = g.range(e);
    let esp = Part { dev, start: ea * bs, len: (eb - ea + 1) * bs };
    let mut esp_guid = [0u8; 16];
    esp_guid.copy_from_slice(&g.entry(e)[16..32]);
    let files = payload();
    if let Some(f) = files.iter().find(|f| f.2 && f.1.is_empty()) {
        return Err(alloc::format!(
            "{} is not at hand: start Neo from the stick (the ISO or the Secure Boot image), not with QEMU's -kernel",
            f.0
        ));
    }
    let need: u64 = files.iter().map(|f| f.1.len() as u64).sum::<u64>() + (1 << 20);
    {
        let mut fat = Fat::mount(esp).map_err(|e| alloc::format!("the EFI partition: {}", e))?;
        if fat.read_file("EFI/neo/fortress", 1).is_ok() {
            return Err(String::from("\\EFI\\neo\\ is already there (INSTALL CHECK; INSTALL UNDO first)"));
        }
        let free = fat.free_bytes();
        if free < need {
            return Err(alloc::format!(
                "the EFI partition has {} MiB free, Neo needs {} MiB",
                free >> 20,
                need.div_ceil(1 << 20)
            ));
        }
    }
    #[cfg(target_arch = "x86_64")]
    let secure = crate::efi::secure_boot();
    #[cfg(not(target_arch = "x86_64"))]
    let secure: Option<bool> = None;
    if secure == Some(true) && !files.iter().any(|f| f.0 == "shimx64.efi") {
        return Err(String::from(
            "Secure Boot is on, and this stick has no signed loader: install from the Secure Boot image (its shim and Neo's signing key), or switch Secure Boot off",
        ));
    }

    // Open only what the plan writes.
    let mut allow: Vec<(u64, u64)> = g.table_ranges().to_vec();
    allow.push((start, start + bytes));
    allow.push((esp.start, esp.start + esp.len));
    blockdev::install_allow(dev, &allow);
    // Windows first in the firmware's order: Neo goes second (S-162 on the WRX80).
    let mut second = false;
    let result = (|| -> Result<(), String> {
        let steps = 6;
        let mut step = 0;
        let mut say = |out: &mut String, what: &str| {
            step += 1;
            let filled = step * 20 / steps;
            let _ = writeln!(out, "[{}{}] {}/{} {}", "#".repeat(filled), ".".repeat(20 - filled), step, steps, what);
        };
        // 1. The old tables, kept on the EFI partition.
        let [(a0, a1), (b0, b1)] = g.table_ranges();
        let mut before = alloc::vec![0u8; (a1 - a0 + b1 - b0) as usize];
        blockdev::read_bytes(dev, a0, &mut before[..(a1 - a0) as usize]).map_err(String::from)?;
        blockdev::read_bytes(dev, b0, &mut before[(a1 - a0) as usize..]).map_err(String::from)?;
        let guid = new_guid(&g.header[56..72]);
        let mut fat = Fat::mount(esp).map_err(String::from)?;
        fat.write_file("EFI/neo/gpt-before.bin", &before).map_err(String::from)?;
        say(&mut out, "The partition tables as they were: \\EFI\\neo\\gpt-before.bin");
        // 2. The boot files.
        for (name, data, _) in &files {
            fat.write_file(&alloc::format!("{}/{}", FOLDER, name), data)
                .map_err(|e| alloc::format!("{}: {}", name, e))?;
        }
        let cfg = alloc::format!("neo.root={}\n", guid_text(&guid));
        fat.write_file("EFI/neo/neo.cfg", cfg.as_bytes()).map_err(String::from)?;
        if !script.is_empty() {
            fat.write_file("EFI/neo/neo-dual-boot.cmd", script.as_bytes()).map_err(String::from)?;
        }
        let mut undo = String::new();
        let _ = writeln!(undo, "NBPOS undo record (step 680): INSTALL UNDO takes away only what was added.");
        let _ = writeln!(undo, "disk {}", disk);
        let _ = writeln!(undo, "partition {} {} {}..{} Neo", slot + 1, guid_text(&guid), first, last);
        let _ = writeln!(undo, "folder \\EFI\\neo\\ on EFI partition {}", esp_num);
        let _ = writeln!(undo, "uefi-entry \"{}\"", ENTRY_NAME);
        let _ = writeln!(undo, "windows-menu neo-dual-boot.cmd remove (if it was run in Windows)");
        let _ = writeln!(
            undo,
            "tables-before \\EFI\\neo\\gpt-before.bin (sectors 0..{} and {}..{})",
            a1 / bs,
            b0 / bs,
            b1 / bs
        );
        fat.write_file("EFI/neo/undo.txt", undo.as_bytes()).map_err(String::from)?;
        say(
            &mut out,
            &alloc::format!(
                "Boot files in \\EFI\\neo\\ ({} files, {} KiB); \\EFI\\Microsoft\\ untouched",
                files.len() + 3 + usize::from(!script.is_empty()),
                files.iter().map(|f| f.1.len()).sum::<usize>() / 1024
            ),
        );
        // 3. The Neo partition's first file, so it reads as a Neo disk.
        let mut text = String::new();
        let _ = writeln!(text, "Neo Boing Platinum OS was installed here ({}).", crate::RELEASE);
        let _ = writeln!(text, "partition {} of {}, {} MiB", guid_text(&guid), disk, bytes >> 20);
        let h =
            crate::diskfs::header(FIRST_FILE, text.len() as u64, 0o644, Some(crate::diskfs::crc32(text.as_bytes())));
        let mut first_mib = alloc::vec![0u8; 1 << 20];
        first_mib[..512].copy_from_slice(&h);
        first_mib[512..512 + text.len()].copy_from_slice(text.as_bytes());
        blockdev::write_bytes(dev, start, &first_mib).map_err(String::from)?;
        say(&mut out, &alloc::format!("The Neo partition, {} MiB, with its first file", bytes >> 20));
        // 4. The table: backup first, then the primary.
        let ent = g.entry_mut(slot);
        ent.fill(0);
        ent[..16].copy_from_slice(&NEO_TYPE);
        ent[16..32].copy_from_slice(&guid);
        ent[32..40].copy_from_slice(&first.to_le_bytes());
        ent[40..48].copy_from_slice(&last.to_le_bytes());
        for (k, u) in "Neo".encode_utf16().enumerate() {
            ent[56 + 2 * k..58 + 2 * k].copy_from_slice(&u.to_le_bytes());
        }
        write_gpt(&mut g).map_err(String::from)?;
        say(&mut out, &alloc::format!("Partition {} \"Neo\" in both copies of the GPT", slot + 1));
        // 5. Read it all back.
        let again = read_gpt(dev).map_err(|e| alloc::format!("read back: {}", e))?;
        if again.entry(slot)[16..32] != guid {
            return Err(String::from("read back: the new partition is not in the table"));
        }
        blockdev::forget(dev);
        let fat = Fat::mount(esp).map_err(String::from)?;
        for (name, data, _) in &files {
            let back = fat.read_file(&alloc::format!("{}/{}", FOLDER, name), data.len() + 1).map_err(String::from)?;
            if crate::syscheck::sha256(&back) != crate::syscheck::sha256(data) {
                return Err(alloc::format!("read back: {} differs", name));
            }
        }
        say(&mut out, "Read back: both tables' CRCs and every file's SHA-256 match");
        // 6. The firmware's boot entry (step 676).
        let path = loader_path(&files);
        #[cfg(target_arch = "x86_64")]
        {
            let hd = crate::efi::HdPart { number: esp_num as u32, first_lba: ea, sectors: eb - ea + 1, guid: esp_guid };
            match crate::efi::add_neo_entry(&hd, path) {
                Ok((n, at)) => {
                    second = at > 1;
                    say(
                        &mut out,
                        &if at == 1 {
                            alloc::format!("UEFI entry Boot{:04X} \"{}\" ({}), first in the order", n, ENTRY_NAME, path)
                        } else {
                            alloc::format!(
                                "UEFI entry Boot{:04X} \"{}\" ({}), place {} in the order; Windows stays first",
                                n,
                                ENTRY_NAME,
                                path,
                                at
                            )
                        },
                    )
                }
                Err(e) if !crate::efi::available() => {
                    let _ = e;
                    say(&mut out, "No UEFI here (BIOS or QEMU's -kernel): add the entry from the firmware's boot menu (F8, F11 or F12)")
                }
                Err(e) => say(
                    &mut out,
                    &alloc::format!(
                        "UEFI entry NOT added: {}; the firmware's boot menu (F8, F11, F12) starts {} too",
                        e,
                        path
                    ),
                ),
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            let _ = (esp_guid, path);
            say(&mut out, "UEFI entries on ARM come later (AMD64 first)");
        }
        Ok(())
    })();
    blockdev::install_allow(dev, &[]);
    blockdev::forget(dev);
    result?;
    if second {
        let _ = writeln!(out, "Neo is installed. Windows still starts by itself, as before. To start Neo: the firmware's boot menu (F11 on ASRock and ASUS, F12 or F8 elsewhere) and \"Neo Boing Platinum OS\", or in Neo DUALBOOT FIRST NEO to make Neo the default (DUALBOOT FIRST WINDOWS takes it back).");
    } else {
        let _ = writeln!(out, "Neo is installed. Take the stick out and restart; the firmware starts Neo first. Windows: the firmware's boot menu (F11), or DUALBOOT WINDOWS from Neo.");
    }
    if !script.is_empty() {
        let _ = writeln!(
            out,
            "Windows boot menu: in Windows as administrator run  mountvol S: /S  then  S:\\EFI\\neo\\neo-dual-boot.cmd  (\"remove\" takes it back)."
        );
    }
    let _ = writeln!(out, "Undo: INSTALL UNDO {} (the record is in \\EFI\\neo\\undo.txt).", disk);
    Ok(out)
}

/// Finds Neo's partition and the EFI partition with \EFI\neo\.
fn find_neo(g: &Gpt) -> (Option<usize>, Option<usize>) {
    let neo = (0..g.count).find(|&i| g.used(i) && g.entry(i)[..16] == NEO_TYPE);
    let esp = (0..g.count).find(|&i| {
        if !g.used(i) || g.entry(i)[..16] != ESP_TYPE {
            return false;
        }
        let (a, b) = g.range(i);
        Fat::mount(Part { dev: g.dev, start: a * g.bs, len: (b - a + 1) * g.bs })
            .is_ok_and(|f| f.read_file("EFI/neo/undo.txt", 4096).is_ok())
    });
    (neo, esp)
}

/// `INSTALL UNDO <disk>` (step 680): the Neo partition out of both tables,
/// `\EFI\neo\` emptied and gone, the UEFI entry gone.
fn install_undo(words: &[&str]) -> Result<String, String> {
    let [disk, ..] = words else { return Err(String::from("INSTALL UNDO <disk>")) };
    let dev = disk_dev(disk).map_err(String::from)?;
    let mut g = read_gpt(dev).map_err(String::from)?;
    let (neo, esp) = find_neo(&g);
    if neo.is_none() && esp.is_none() {
        return Err(String::from("Neo is not installed on this disk."));
    }
    if let Some(n) = neo {
        if crate::virtio_blk::window().is_some_and(|w| w.0 == g.range(n).0) && window_dev() == Some(dev) {
            return Err(String::from(
                "Neo is running from this partition now: start Neo from the stick to take it away",
            ));
        }
    }
    let mut out = String::new();
    let mut allow: Vec<(u64, u64)> = g.table_ranges().to_vec();
    if let Some(e) = esp {
        let (a, b) = g.range(e);
        allow.push((a * g.bs, (b + 1) * g.bs));
    }
    if let Some(n) = neo {
        let (a, _) = g.range(n);
        allow.push((a * g.bs, a * g.bs + (1 << 20)));
    }
    blockdev::install_allow(dev, &allow);
    let result = (|| -> Result<(), String> {
        if let Some(e) = esp {
            let (a, b) = g.range(e);
            let mut fat = Fat::mount(Part { dev, start: a * g.bs, len: (b - a + 1) * g.bs }).map_err(String::from)?;
            let names: Vec<String> = fat
                .list(4096)
                .map_err(String::from)?
                .into_iter()
                .filter_map(|(n, _, _)| {
                    (n.len() > 8 && n[..8].eq_ignore_ascii_case("efi/neo/")).then(|| String::from(&n[8..]))
                })
                .filter(|n| !n.is_empty() && !n.contains('/'))
                .collect();
            for n in &names {
                fat.delete_file(&alloc::format!("{}/{}", FOLDER, n)).map_err(|e| alloc::format!("{}: {}", n, e))?;
            }
            fat.delete_file(FOLDER).map_err(|e| alloc::format!("\\EFI\\neo\\: {}", e))?;
            // The kept earlier version (step 342) is counted apart.
            let kept = names.iter().filter(|n| n.starts_with(PREV) || n.as_str() == "prev.txt").count();
            let _ = writeln!(out, "\\EFI\\neo\\ removed ({} files); \\EFI\\Microsoft\\ untouched.", names.len() - kept);
            if kept > 0 {
                let _ = writeln!(out, "The kept earlier version went with it ({} files).", kept);
            }
        }
        if let Some(n) = neo {
            let (a, b) = g.range(n);
            // Its first MiB cleared, so nothing reads it as a Neo disk.
            blockdev::write_bytes(dev, a * g.bs, &alloc::vec![0u8; 1 << 20]).map_err(String::from)?;
            g.entry_mut(n).fill(0);
            write_gpt(&mut g).map_err(String::from)?;
            let _ = writeln!(
                out,
                "Partition {} \"Neo\" ({} MiB) removed from both tables; the space is free again.",
                n + 1,
                (b - a + 1) * g.bs >> 20
            );
        }
        Ok(())
    })();
    blockdev::install_allow(dev, &[]);
    blockdev::forget(dev);
    result?;
    #[cfg(target_arch = "x86_64")]
    match crate::efi::remove_neo_entry() {
        Ok(Some(n)) => {
            let _ = writeln!(out, "UEFI entry Boot{:04X} removed.", n);
        }
        Ok(None) => {
            let _ = writeln!(out, "No Neo entry in the firmware's list.");
        }
        Err(e) => {
            let _ = writeln!(out, "UEFI entry: {}.", e);
        }
    }
    let _ = writeln!(out, "Neo is taken off this disk. In Windows, if you ran neo-dual-boot.cmd: run it with \"remove\" (or bcdedit /delete).");
    Ok(out)
}

/// `INSTALL CHECK` (step 681): what is installed, and whether it is whole.
fn install_check() -> String {
    let mut out = String::new();
    let mut disks: Vec<(&str, Dev)> = Vec::new();
    #[cfg(target_arch = "x86_64")]
    if crate::nvme::sectors().is_some() {
        disks.push(("NVMe", Dev::Nvme));
    }
    #[cfg(target_arch = "x86_64")]
    for i in 0..crate::ahci::count().min(8) {
        disks.push((["SATA0", "SATA1", "SATA2", "SATA3", "SATA4", "SATA5", "SATA6", "SATA7"][i], Dev::Sata(i as u8)));
    }
    if crate::virtio_blk::sectors().is_some() && !crate::virtio_blk::ram_disk() && crate::virtio_blk::window().is_none()
    {
        disks.push(("DH0", Dev::Dh0));
    }
    let mut found = false;
    for (name, dev) in disks {
        let Ok(g) = read_gpt(dev) else { continue };
        let (neo, esp) = find_neo(&g);
        if neo.is_none() && esp.is_none() {
            continue;
        }
        found = true;
        let _ = writeln!(out, "{}: GPT whole (both copies, CRCs match).", name);
        match neo {
            Some(n) => {
                let (a, b) = g.range(n);
                let mut guid = [0u8; 16];
                guid.copy_from_slice(&g.entry(n)[16..32]);
                let part = Part { dev, start: a * g.bs, len: (b - a + 1) * g.bs };
                let fs = blockdev::identify(&part);
                let _ = writeln!(
                    out,
                    "  partition {} \"Neo\" {} MiB, {}, {}",
                    n + 1,
                    part.len >> 20,
                    guid_text(&guid),
                    if fs == blockdev::Fs::Neo { "a Neo disk" } else { "NOT a Neo disk" }
                );
                if crate::virtio_blk::window().is_some_and(|w| w.0 == a) {
                    let _ = writeln!(out, "  DH0: is on it now (Neo started from this disk).");
                }
            }
            None => {
                let _ = writeln!(out, "  no Neo partition");
            }
        }
        if let Some(e) = esp {
            let (a, b) = g.range(e);
            if let Ok(fat) = Fat::mount(Part { dev, start: a * g.bs, len: (b - a + 1) * g.bs }) {
                let _ = writeln!(out, "  EFI partition {}: \\EFI\\neo\\", e + 1);
                for (f, data, _) in payload() {
                    let path = alloc::format!("{}/{}", FOLDER, f);
                    match fat.read_file(&path, 64 << 20) {
                        Ok(b) if !data.is_empty() => {
                            let same = crate::syscheck::sha256(&b) == crate::syscheck::sha256(data);
                            let _ = writeln!(
                                out,
                                "    {:<20} {:>6} KiB  {}",
                                f,
                                b.len() / 1024,
                                if same { "same as this system" } else { "differs from this system (another version)" }
                            );
                        }
                        Ok(b) => {
                            let _ = writeln!(
                                out,
                                "    {:<20} {:>6} KiB  sha256 {}",
                                f,
                                b.len() / 1024,
                                &hex(&crate::syscheck::sha256(&b))[..16]
                            );
                        }
                        Err(_) => {
                            let _ = writeln!(out, "    {:<20} missing", f);
                        }
                    }
                }
                if let Ok(c) = fat.read_file("EFI/neo/neo.cfg", 4096) {
                    let _ = writeln!(out, "    neo.cfg: {}", core::str::from_utf8(&c).unwrap_or("?").trim());
                }
            }
        }
    }
    if !found {
        let _ = writeln!(out, "Neo is not installed on this PC's disks (INSTALL PLAN, then INSTALL DO).");
    }
    #[cfg(target_arch = "x86_64")]
    if crate::efi::available() {
        match crate::efi::entries() {
            Ok((order, list)) => match list.iter().find(|e| e.name == crate::efi::NEO_ENTRY) {
                Some(e) => {
                    let place = order.iter().position(|&n| n == e.number).map_or(0, |p| p + 1);
                    let _ = writeln!(
                        out,
                        "UEFI: Boot{:04X} \"{}\" {}, place {} in the order.",
                        e.number, e.name, e.file, place
                    );
                }
                None => {
                    let _ = writeln!(out, "UEFI: no Neo entry in the firmware's list.");
                }
            },
            Err(e) => {
                let _ = writeln!(out, "UEFI: {}.", e);
            }
        }
    } else {
        let _ = writeln!(out, "UEFI: not started by UEFI (the firmware's list cannot be read here).");
    }
    out
}

/// `INSTALL UPDATE <disk>` (step 688, the owner's wish of 11 December
/// 2026): a newer stick refreshes an installed Neo in place. Only the boot
/// files in `\EFI\neo\` change (the kernel, the loader, the boot image,
/// and the shim, MOK manager and key from a Secure Boot image); the
/// partition tables, the Neo partition (DH0: with every file of yours),
/// `neo.cfg`, the undo record and the Windows files are not touched. Each
/// file is written to new clusters before its old ones are freed, so a
/// power cut leaves the old or the new file, never half of one. Every
/// file is read back and its SHA-256 checked.
/// The files an update package may hold (step 690), and whether each must be there.
const PACKAGE_FILES: [(&str, bool); 6] = [
    ("grubx64.efi", true),
    ("fortress", true),
    ("bootfs.tar", true),
    ("shimx64.efi", false),
    ("mmx64.efi", false),
    ("neo-secure-boot.der", false),
];

/// The earlier version is kept beside the new one as `prev-<name>` (step
/// 342, the A/B copies), so `INSTALL BACK` (Renewal's *Go back*) can
/// return to it.
const PREV: &str = "prev-";
const PREV_NOTE: &str = "EFI/neo/prev.txt";

/// The SHA-256 a package's SHA256SUMS gives for `name`.
fn sum_for<'a>(sums: &'a str, name: &str) -> Option<&'a str> {
    sums.lines().find_map(|l| {
        let (h, n) = l.split_once(char::is_whitespace)?;
        (n.trim().trim_start_matches('*') == name).then_some(h)
    })
}

/// Reads and checks an update package `VOL:path` (step 690): a tar made by
/// scripts/make-update-package.sh with the boot files and SHA256SUMS. Every
/// file must match its sum. A file may come as `<name>.delta` (step 280),
/// built later from the installed one; the Neo loader must carry the sums
/// of its own Fortress and boot image (step 657), checked once the whole
/// set is at hand (`check_set`), so a mixed set is refused.
fn read_package(spec: &str) -> Result<(Vec<u8>, String), String> {
    let (vol, path) =
        spec.split_once(':').ok_or_else(|| String::from("the update file: VOLUME:name, e.g. USB0:neo-update.tar"))?;
    let i = crate::mounts::NAMES
        .iter()
        .position(|n| n.eq_ignore_ascii_case(vol))
        .ok_or_else(|| alloc::format!("{}: not a volume (USB0, USB1 or DH1; MOUNT shows them)", vol))?;
    let path = path.trim_start_matches('/');
    let data = crate::mounts::read_file(i, path)
        .map_err(|e| alloc::format!("{}:{}: {} (MOUNT shows what is on the stick)", vol, path, e))?;
    let tar = crate::bootfs::BootFs::new(&data).map_err(|e| alloc::format!("{}: not an update file ({})", spec, e))?;
    let sums = tar.find("SHA256SUMS").ok_or_else(|| alloc::format!("{}: no SHA256SUMS in it", spec))?;
    let sums = core::str::from_utf8(sums).map_err(|_| String::from("SHA256SUMS is not text"))?;
    let version = tar
        .find("VERSION")
        .and_then(|v| core::str::from_utf8(v).ok())
        .map(|v| String::from(v.trim()))
        .unwrap_or_default();
    for (name, needed) in PACKAGE_FILES {
        let delta = alloc::format!("{}.delta", name);
        let (file, bytes) = match (tar.find(name), tar.find(&delta)) {
            (Some(b), _) => (name, b),
            (None, Some(b)) => {
                crate::delta::info(b).map_err(|e| alloc::format!("{}: {}: {}", spec, delta, e))?;
                sum_for(sums, name).ok_or_else(|| alloc::format!("{}: SHA256SUMS has no line for {}", spec, name))?;
                (delta.as_str(), b)
            }
            (None, None) if needed => return Err(alloc::format!("{}: {} is missing", spec, name)),
            _ => continue,
        };
        let want =
            sum_for(sums, file).ok_or_else(|| alloc::format!("{}: SHA256SUMS has no line for {}", spec, file))?;
        if !hex(&crate::syscheck::sha256(bytes)).eq_ignore_ascii_case(want) {
            return Err(alloc::format!(
                "{}: {} does not match its SHA-256 (the file is damaged; copy it again)",
                spec,
                file
            ));
        }
    }
    Ok((data, version))
}

/// A file to write: borrowed from the package or the stick, or built from a delta.
type Bytes<'a> = alloc::borrow::Cow<'a, [u8]>;

/// The package's files with every delta built from the installed file
/// (step 280); the sums of the built files are checked against SHA256SUMS.
/// Returns the files and, for each delta, (name, delta bytes, new size).
#[allow(clippy::type_complexity)]
fn package_files<'a>(
    tar: &crate::bootfs::BootFs<'a>,
    fat: &Fat,
) -> Result<(Vec<(&'static str, Bytes<'a>, bool)>, Vec<(&'static str, usize, usize)>), String> {
    let sums = tar.find("SHA256SUMS").and_then(|s| core::str::from_utf8(s).ok()).unwrap_or("");
    let mut files = Vec::new();
    let mut deltas = Vec::new();
    for (name, need) in PACKAGE_FILES {
        if let Some(b) = tar.find(name) {
            files.push((name, Bytes::Borrowed(b), need));
            continue;
        }
        let Some(d) = tar.find(&alloc::format!("{}.delta", name)) else { continue };
        let path = alloc::format!("{}/{}", FOLDER, name);
        let old = fat.read_file(&path, 256 << 20).map_err(|e| {
            alloc::format!("{}: the installed file is needed for the differential update ({})", name, e)
        })?;
        let want = sum_for(sums, name).unwrap_or("");
        // Already the new version: the installed file is the target itself
        // (a delta made for an older set then still says "same").
        if hex(&crate::syscheck::sha256(&old)).eq_ignore_ascii_case(want) {
            files.push((name, Bytes::Owned(old), need));
            continue;
        }
        let new =
            crate::delta::apply(&old, d, crate::syscheck::sha256).map_err(|e| alloc::format!("{}: {}", name, e))?;
        if !hex(&crate::syscheck::sha256(&new)).eq_ignore_ascii_case(want) {
            return Err(alloc::format!("{}: the built file does not match SHA256SUMS", name));
        }
        deltas.push((name, d.len(), new.len()));
        files.push((name, Bytes::Owned(new), need));
    }
    Ok((files, deltas))
}

/// The Neo loader of a set must carry the sums of the set's Fortress and
/// boot image (step 657): a mixed set would not start.
fn check_set(files: &[(&str, Bytes, bool)]) -> Result<(), String> {
    let get = |n: &str| files.iter().find(|f| f.0 == n).map(|f| &f.1[..]).unwrap_or(&[]);
    let loader = get("grubx64.efi");
    for name in ["fortress", "bootfs.tar"] {
        let sum = crate::syscheck::sha256(get(name));
        if !loader.windows(32).any(|w| w == sum) {
            return Err(alloc::format!("its Neo loader was not built with this {} (a mixed set)", name));
        }
    }
    Ok(())
}

/// The disk Neo is installed on, for `INSTALL UPDATE FLASH`: the one it
/// started from, else the first disk with a Neo partition.
fn installed_disk() -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    names.push(String::from("nvme"));
    #[cfg(target_arch = "x86_64")]
    for i in 0..crate::ahci::count() {
        names.push(alloc::format!("SATA{}", i));
    }
    let here = window_dev();
    let has_neo = |n: &str| {
        disk_dev(n).ok().and_then(|d| read_gpt(d).ok().map(|g| (d, g))).filter(|(_, g)| {
            let (neo, esp) = find_neo(g);
            neo.is_some() && esp.is_some()
        })
    };
    if let Some(n) = names.iter().find(|n| has_neo(n).is_some_and(|(d, _)| Some(d) == here)) {
        return Some(n.clone());
    }
    names.into_iter().find(|n| has_neo(n).is_some())
}

/// The update file on a stick, for `INSTALL UPDATE FLASH` (step 690, the
/// owner's menu item): neo-update.tar (neo-update-secureboot.tar first
/// with Secure Boot on) on USB0:, USB1: or DH1:. A differential file
/// (`neo-update-delta.tar`, step 280) is looked for first: it is used only
/// when it was made for the installed version, else the full one.
fn update_file_on_stick() -> Option<String> {
    #[cfg(target_arch = "x86_64")]
    let secure = crate::efi::secure_boot() == Some(true);
    #[cfg(not(target_arch = "x86_64"))]
    let secure = false;
    let files: [&str; 4] = if secure {
        ["neo-update-secureboot-delta.tar", "neo-update-secureboot.tar", "neo-update-delta.tar", "neo-update.tar"]
    } else {
        ["neo-update-delta.tar", "neo-update.tar", "neo-update-secureboot-delta.tar", "neo-update-secureboot.tar"]
    };
    let mut found = Vec::new();
    for (i, vol) in crate::mounts::NAMES.iter().enumerate() {
        for f in files {
            if crate::mounts::mtime(i, f).is_ok() {
                found.push(alloc::format!("{}:{}", vol, f));
            }
        }
    }
    // A delta that does not fit the installed files gives way to a full file.
    let fits = |spec: &str| -> bool {
        if !spec.ends_with("-delta.tar") {
            return true;
        }
        let Some(disk) = installed_disk() else { return false };
        let Ok((data, _)) = read_package(spec) else { return false };
        let Ok(tar) = crate::bootfs::BootFs::new(&data) else { return false };
        open_esp(&disk).is_ok_and(|(_, _, fat)| package_files(&tar, &fat).is_ok())
    };
    found.iter().find(|s| fits(s)).cloned()
}

/// The EFI partition of an installed Neo on `disk`.
fn open_esp(disk: &str) -> Result<(Dev, Part, Fat), String> {
    let dev = disk_dev(disk).map_err(String::from)?;
    let g = read_gpt(dev).map_err(String::from)?;
    let (neo, esp) = find_neo(&g);
    let (Some(_), Some(e)) = (neo, esp) else {
        return Err(String::from("Neo is not installed on this disk (INSTALL CHECK; INSTALL DO installs it)"));
    };
    let (ea, eb) = g.range(e);
    let esp = Part { dev, start: ea * g.bs, len: (eb - ea + 1) * g.bs };
    let fat = Fat::mount(esp).map_err(|e| alloc::format!("the EFI partition: {}", e))?;
    Ok((dev, esp, fat))
}

/// The kept earlier version (step 342): its file names and its note.
fn prev_files(fat: &Fat) -> (Vec<String>, String) {
    let names = fat
        .list(4096)
        .map(|l| {
            l.into_iter()
                .filter_map(|(n, _, _)| {
                    let rest = n.get(8..).filter(|_| n.len() > 8 && n[..8].eq_ignore_ascii_case("efi/neo/"))?;
                    let base = rest.strip_prefix(PREV)?;
                    PACKAGE_FILES.iter().any(|p| p.0 == base).then(|| String::from(base))
                })
                .collect()
        })
        .unwrap_or_default();
    let note = fat.read_file(PREV_NOTE, 4096).ok().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
    (names, note)
}

fn install_update(words: &[&str]) -> Result<String, String> {
    // INSTALL UPDATE FLASH: the installed disk and the file on the stick, found.
    if words.first().is_some_and(|w| w.eq_ignore_ascii_case("flash")) {
        let disk =
            installed_disk().ok_or_else(|| String::from("Neo is not installed on this PC's disks (INSTALL CHECK)"))?;
        let spec = update_file_on_stick().ok_or_else(|| {
            String::from(
                "no neo-update.tar on a stick: copy it to a FAT32 or exFAT stick, plug it in, and MOUNT shows it",
            )
        })?;
        return install_update(&[disk.as_str(), "from", spec.as_str()]);
    }
    let [disk, rest @ ..] = words else { return Err(String::from("INSTALL UPDATE <disk>")) };
    // FROM <volume:file> (step 690): the files come from an update file,
    // not from the stick Neo started from.
    let package = match rest {
        [from, spec, ..] if from.eq_ignore_ascii_case("from") => Some((read_package(spec)?, *spec)),
        _ => None,
    };
    let tar = match &package {
        Some(((data, _), _)) => Some(crate::bootfs::BootFs::new(data).map_err(String::from)?),
        None => None,
    };
    let dev = disk_dev(disk).map_err(String::from)?;
    let g = read_gpt(dev).map_err(String::from)?;
    let (neo, esp) = find_neo(&g);
    let (Some(_), Some(e)) = (neo, esp) else {
        return Err(String::from("Neo is not installed on this disk (INSTALL CHECK; INSTALL DO installs it)"));
    };
    let (ea, eb) = g.range(e);
    let bs = g.bs;
    let esp = Part { dev, start: ea * bs, len: (eb - ea + 1) * bs };
    let mut fat = Fat::mount(esp).map_err(|e| alloc::format!("the EFI partition: {}", e))?;
    let (files, deltas): (Vec<(&str, Bytes, bool)>, Vec<(&str, usize, usize)>) = match &tar {
        Some(t) => package_files(t, &fat)?,
        None => (payload().into_iter().map(|(n, b, need)| (n, Bytes::Borrowed(b), need)).collect(), Vec::new()),
    };
    if let Some(f) = files.iter().find(|f| f.2 && f.1.is_empty()) {
        return Err(alloc::format!(
            "{} is not at hand: start the new Neo from the stick (the ISO or the Secure Boot image), or INSTALL UPDATE {} FROM USB0:neo-update.tar",
            f.0, disk
        ));
    }
    if package.is_some() {
        check_set(&files).map_err(|e| alloc::format!("{}: {}", package.as_ref().map_or("", |p| p.1), e))?;
    }
    let mut out = String::new();
    if let Some(((data, version), spec)) = &package {
        let _ = writeln!(
            out,
            "Update file {}: {} KiB, {}every file matches its SHA-256.",
            spec,
            data.len() / 1024,
            if version.is_empty() { String::new() } else { alloc::format!("{}, ", version) }
        );
    }
    for (name, dsize, nsize) in &deltas {
        let _ = writeln!(
            out,
            "  {} built from the installed one: {} KiB carried instead of {} KiB (differential update, step 280).",
            name,
            dsize.div_ceil(1024),
            nsize.div_ceil(1024)
        );
    }
    let had_shim = fat.read_file("EFI/neo/shimx64.efi", 1).is_ok();
    #[cfg(target_arch = "x86_64")]
    if crate::efi::secure_boot() == Some(true) && !files.iter().any(|f| f.0 == "shimx64.efi") {
        return Err(String::from(
            "Secure Boot is on, and this stick has no signed loader: update from the Secure Boot image",
        ));
    }
    // What changes: compare each file's SHA-256 with the one installed;
    // the installed one is kept as the earlier version (step 342).
    let mut changed: Vec<(&str, &[u8], Option<Vec<u8>>)> = Vec::new();
    for (name, data, _) in &files {
        if data.is_empty() {
            continue;
        }
        let path = alloc::format!("{}/{}", FOLDER, name);
        let old = fat.read_file(&path, 256 << 20).ok();
        if old.as_ref().is_some_and(|o| crate::syscheck::sha256(o) == crate::syscheck::sha256(data)) {
            continue;
        }
        changed.push((name, data, old));
    }
    if changed.is_empty() {
        let _ = writeln!(out, "Neo on {} is already this version: nothing to update.", disk);
        return Ok(out);
    }
    let biggest = changed.iter().map(|c| c.1.len() as u64).max().unwrap_or(0);
    let (old_prev, _) = prev_files(&fat);
    let old_prev_bytes: u64 = old_prev
        .iter()
        .filter_map(|n| fat.read_file(&alloc::format!("{}/{}{}", FOLDER, PREV, n), 256 << 20).ok())
        .map(|b| b.len() as u64)
        .sum();
    let keep_bytes: u64 = changed.iter().filter_map(|c| c.2.as_ref()).map(|o| o.len() as u64).sum();
    let free = fat.free_bytes();
    if free < biggest + (1 << 20) {
        return Err(alloc::format!(
            "the EFI partition has {} MiB free, the update needs {} MiB at a time",
            free >> 20,
            (biggest + (1 << 20)).div_ceil(1 << 20)
        ));
    }
    // The earlier version is kept only when it fits beside the new one.
    let keep = keep_bytes > 0 && free + old_prev_bytes >= biggest + keep_bytes + (2 << 20);
    // Only the EFI partition is opened for writing.
    blockdev::install_allow(dev, &[(esp.start, esp.start + esp.len)]);
    let result = (|| -> Result<(), String> {
        // The old earlier version goes first: a set is kept whole or not at all.
        for n in &old_prev {
            let _ = fat.delete_file(&alloc::format!("{}/{}{}", FOLDER, PREV, n));
        }
        let _ = fat.delete_file(PREV_NOTE);
        if keep {
            let mut note = String::new();
            let before = fat
                .read_file("EFI/neo/update.txt", 4096)
                .ok()
                .and_then(|b| String::from_utf8(b).ok())
                .and_then(|t| t.lines().next().map(String::from))
                .unwrap_or_else(|| String::from("Neo Boing Platinum OS as first installed"));
            let _ = writeln!(note, "{}", before);
            for (name, _, old) in &changed {
                if let Some(o) = old {
                    fat.write_file(&alloc::format!("{}/{}{}", FOLDER, PREV, name), o)
                        .map_err(|e| alloc::format!("keeping {}: {}", name, e))?;
                    let _ = writeln!(note, "{} {}", name, hex(&crate::syscheck::sha256(o)));
                }
            }
            fat.write_file(PREV_NOTE, note.as_bytes()).map_err(String::from)?;
        }
        for (name, data, _) in &changed {
            fat.write_file(&alloc::format!("{}/{}", FOLDER, name), data)
                .map_err(|e| alloc::format!("{}: {}", name, e))?;
            let _ = writeln!(out, "  {} ({} KiB) updated", name, data.len() / 1024);
        }
        let mut note = String::new();
        match &package {
            Some(((_, v), spec)) => {
                let _ = writeln!(
                    note,
                    "Neo Boing Platinum OS updated in place from {} ({}) (INSTALL UPDATE FROM, step 690).",
                    spec, v
                );
            }
            None => {
                let _ = writeln!(
                    note,
                    "Neo Boing Platinum OS {} updated in place (INSTALL UPDATE, step 688).",
                    crate::RELEASE
                );
            }
        }
        for (name, data, _) in &changed {
            let _ = writeln!(note, "{} {}", name, hex(&crate::syscheck::sha256(data)));
        }
        fat.write_file("EFI/neo/update.txt", note.as_bytes()).map_err(String::from)?;
        blockdev::forget(dev);
        let fat = Fat::mount(esp).map_err(String::from)?;
        for (name, data, _) in &changed {
            let back = fat.read_file(&alloc::format!("{}/{}", FOLDER, name), data.len() + 1).map_err(String::from)?;
            if crate::syscheck::sha256(&back) != crate::syscheck::sha256(data) {
                return Err(alloc::format!("read back: {} differs", name));
            }
        }
        Ok(())
    })();
    blockdev::install_allow(dev, &[]);
    result?;
    let _ = writeln!(out, "Read back: every updated file's SHA-256 matches.");
    if keep {
        let _ = writeln!(
            out,
            "The earlier version is kept beside it (prev-*, step 342): INSTALL BACK {} (Renewal › Go back) returns to it.",
            disk
        );
    } else if keep_bytes > 0 {
        let _ =
            writeln!(out, "No room on the EFI partition to keep the earlier version; the update went on without it.");
    }
    // The UEFI entry changes only when the loader does (a Secure Boot
    // image brings the shim): the order the person chose stays.
    let plain: Vec<(&str, &[u8], bool)> = files.iter().map(|f| (f.0, &f.1[..], f.2)).collect();
    let path = loader_path(&plain);
    let has_shim = files.iter().any(|f| f.0 == "shimx64.efi" && !f.1.is_empty());
    // Also when the firmware lost Neo's entry (some do after a boot from
    // the stick, or after a BIOS update): INSTALL UPDATE puts it back.
    #[cfg(target_arch = "x86_64")]
    let missing = crate::efi::entries().is_ok_and(|(_, list)| !list.iter().any(|x| x.name == ENTRY_NAME));
    #[cfg(target_arch = "x86_64")]
    if has_shim != had_shim || missing {
        let mut esp_guid = [0u8; 16];
        esp_guid.copy_from_slice(&g.entry(e)[16..32]);
        let hd = crate::efi::HdPart { number: e as u32 + 1, first_lba: ea, sectors: eb - ea + 1, guid: esp_guid };
        match crate::efi::add_neo_entry(&hd, path) {
            Ok((n, _)) => {
                let _ = writeln!(out, "UEFI entry Boot{:04X} now starts {}.", n, path);
            }
            Err(e) => {
                let _ = writeln!(out, "UEFI entry not changed ({}); it still starts the old loader.", e);
            }
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    let _ = (path, has_shim, had_shim);
    let _ = writeln!(
        out,
        "Neo on {} is updated ({} file{}). Your files on DH0: and the partitions were not touched. Take the stick out and restart.",
        disk,
        changed.len(),
        if changed.len() == 1 { "" } else { "s" }
    );
    Ok(out)
}

/// `INSTALL BACK <disk>` (step 342, Renewal's *Go back*, step 279): the
/// kept earlier version and the installed one change places, so a second
/// `INSTALL BACK` goes forward again. The swapped set is checked in memory
/// first (the loader must carry the sums of its Fortress and boot image),
/// then written, then read back.
fn install_back(words: &[&str]) -> Result<String, String> {
    let disk = match words.first() {
        Some(d) => String::from(*d),
        None => {
            installed_disk().ok_or_else(|| String::from("Neo is not installed on this PC's disks (INSTALL CHECK)"))?
        }
    };
    let (dev, esp, mut fat) = open_esp(&disk)?;
    let (names, note) = prev_files(&fat);
    if names.is_empty() {
        return Err(String::from(
            "no earlier version is kept on this disk (it is kept by INSTALL UPDATE when the EFI partition has room)",
        ));
    }
    let mut now: Vec<(&'static str, Vec<u8>)> = Vec::new();
    let mut prev: Vec<(&'static str, Vec<u8>)> = Vec::new();
    for (name, _) in PACKAGE_FILES {
        let cur = fat.read_file(&alloc::format!("{}/{}", FOLDER, name), 256 << 20).ok();
        if names.iter().any(|n| n == name) {
            let p = fat
                .read_file(&alloc::format!("{}/{}{}", FOLDER, PREV, name), 256 << 20)
                .map_err(|e| alloc::format!("{}{}: {}", PREV, name, e))?;
            prev.push((name, p));
        }
        if let Some(c) = cur {
            now.push((name, c));
        }
    }
    // The set after the swap.
    let after: Vec<(&str, Bytes, bool)> = now
        .iter()
        .map(|(n, b)| {
            let b = prev.iter().find(|p| p.0 == *n).map_or(&b[..], |p| &p.1[..]);
            (*n, Bytes::Borrowed(b), true)
        })
        .collect();
    check_set(&after).map_err(|e| alloc::format!("the earlier version is not whole: {}", e))?;
    let mut out = String::new();
    let was = note.lines().next().unwrap_or("the earlier version");
    let _ = writeln!(out, "Going back to: {}", was);
    let current_note = fat
        .read_file("EFI/neo/update.txt", 4096)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|t| t.lines().next().map(String::from))
        .unwrap_or_else(|| String::from("Neo Boing Platinum OS as first installed"));
    blockdev::install_allow(dev, &[(esp.start, esp.start + esp.len)]);
    let result = (|| -> Result<(), String> {
        let mut new_prev_note = String::new();
        let _ = writeln!(new_prev_note, "{}", current_note);
        for (name, p) in &prev {
            let cur = now.iter().find(|c| c.0 == *name).map(|c| &c.1[..]);
            if let Some(c) = cur {
                fat.write_file(&alloc::format!("{}/{}{}", FOLDER, PREV, name), c)
                    .map_err(|e| alloc::format!("{}: {}", name, e))?;
                let _ = writeln!(new_prev_note, "{} {}", name, hex(&crate::syscheck::sha256(c)));
            }
            fat.write_file(&alloc::format!("{}/{}", FOLDER, name), p).map_err(|e| alloc::format!("{}: {}", name, e))?;
            let _ = writeln!(out, "  {} ({} KiB) back", name, p.len() / 1024);
        }
        fat.write_file(PREV_NOTE, new_prev_note.as_bytes()).map_err(String::from)?;
        let mut upd = String::new();
        let _ = writeln!(upd, "{} (INSTALL BACK, step 342)", was);
        fat.write_file("EFI/neo/update.txt", upd.as_bytes()).map_err(String::from)?;
        blockdev::forget(dev);
        let fat = Fat::mount(esp).map_err(String::from)?;
        for (name, p) in &prev {
            let back = fat.read_file(&alloc::format!("{}/{}", FOLDER, name), p.len() + 1).map_err(String::from)?;
            if crate::syscheck::sha256(&back) != crate::syscheck::sha256(p) {
                return Err(alloc::format!("read back: {} differs", name));
            }
        }
        Ok(())
    })();
    blockdev::install_allow(dev, &[]);
    result?;
    let _ = writeln!(out, "Read back: every file's SHA-256 matches.");
    let _ = writeln!(
        out,
        "Neo on {} is back at the earlier version; the newer one is kept, INSTALL BACK {} goes forward again. Restart to use it.",
        disk, disk
    );
    Ok(out)
}

/// `renewal [sr|en]` (step 279, Renewal the Grunch way): what an update
/// file on a stick would bring, before anything is written. The installed
/// version, the new one, *What is new* (NEWS.sr or NEWS.en in the file,
/// grouped System, Programs, Drivers), what changes and how much travels,
/// and whether there is an earlier version to go back to. Lines start
/// with a tag for Neo DOS: `v` the versions, `n` news, `f` files, `k` kept.
fn renewal(words: &[&str]) -> Result<String, String> {
    let sr = words.first().is_some_and(|w| w.eq_ignore_ascii_case("sr"));
    let mut out = String::new();
    let disk = installed_disk();
    let esp = disk.as_deref().map(open_esp);
    let installed = match &esp {
        Some(Ok((_, _, fat))) => fat
            .read_file("EFI/neo/update.txt", 4096)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .and_then(|t| t.lines().next().map(String::from))
            .unwrap_or_else(|| String::from("as first installed")),
        _ => String::from("-"),
    };
    let _ = writeln!(out, "v disk {}", disk.as_deref().unwrap_or("-"));
    let _ = writeln!(out, "v installed {}", installed);
    let _ = writeln!(out, "v running {} {}", crate::RELEASE, env!("NBPOS_COMMIT"));
    if let Some(Ok((_, _, fat))) = &esp {
        let (names, note) = prev_files(fat);
        if !names.is_empty() {
            let _ = writeln!(out, "k {} ({})", note.lines().next().unwrap_or("-"), names.join(", "));
        }
    }
    let Some(spec) = update_file_on_stick() else {
        let _ = writeln!(out, "v file -");
        return Ok(out);
    };
    let (data, version) = read_package(&spec)?;
    let tar = crate::bootfs::BootFs::new(&data).map_err(String::from)?;
    let _ = writeln!(out, "v file {} {} KiB", spec, data.len() / 1024);
    let _ = writeln!(out, "v new {}", if version.is_empty() { "-" } else { version.as_str() });
    let news = tar.find(if sr { "NEWS.sr" } else { "NEWS.en" }).or_else(|| tar.find("NEWS.en"));
    if let Some(t) = news.and_then(|n| core::str::from_utf8(n).ok()) {
        for l in t.lines().take(40) {
            let _ = writeln!(out, "n {}", l);
        }
    }
    if let Some(Ok((_, _, fat))) = &esp {
        let (files, deltas) = package_files(&tar, fat)?;
        check_set(&files).map_err(|e| alloc::format!("{}: {}", spec, e))?;
        for (name, data, _) in &files {
            let old = fat.read_file(&alloc::format!("{}/{}", FOLDER, name), 256 << 20).ok();
            let same = old.is_some_and(|o| crate::syscheck::sha256(&o) == crate::syscheck::sha256(data));
            let delta = deltas.iter().find(|d| d.0 == *name);
            let _ = writeln!(
                out,
                "f {} {} {} {}",
                name,
                if same { "same" } else { "changes" },
                data.len().div_ceil(1024),
                delta.map_or(0, |d| d.1.div_ceil(1024))
            );
        }
    }
    Ok(out)
}

/// Size of the EFI partition a whole-disk install makes (step 686).
const WHOLE_ESP: u64 = 512 << 20;

/// `INSTALL DO WHOLE <disk>` (step 686): an EMPTY disk (no partitions)
/// gets a new GPT with an EFI partition (512 MiB, FAT32) and the rest for
/// Neo, then the usual install (`install_do`) on it. A disk with any
/// partition is refused: in this version Neo never erases data, the
/// person deletes old partitions in Windows Disk Management or gdisk.
fn install_whole(words: &[&str]) -> Result<String, String> {
    let [disk, ..] = words else { return Err(String::from("INSTALL DO WHOLE <disk>")) };
    let dev = disk_dev(disk).map_err(String::from)?;
    if window_dev() == Some(dev) {
        return Err(String::from("Neo is running from this disk now"));
    }
    let parts = blockdev::partitions(dev).unwrap_or_default();
    let empty = match parts.as_slice() {
        [] => true,
        [p] => p.number == 0 && p.fs == blockdev::Fs::Unknown,
        _ => false,
    };
    if !empty {
        return Err(alloc::format!(
            "{} has partitions or a file system: in this version Neo makes a whole disk only from an empty one (delete the partitions first, in Windows Disk Management or gdisk); nothing was written",
            disk
        ));
    }
    let files = payload();
    if let Some(f) = files.iter().find(|f| f.2 && f.1.is_empty()) {
        return Err(alloc::format!(
            "{} is not at hand: start Neo from the stick (the ISO or the Secure Boot image)",
            f.0
        ));
    }
    #[cfg(target_arch = "x86_64")]
    if crate::efi::secure_boot() == Some(true) && !files.iter().any(|f| f.0 == "shimx64.efi") {
        return Err(String::from("Secure Boot is on, and this stick has no signed loader: use the Secure Boot image"));
    }
    let (bs, blocks) = blockdev::geometry(dev).map_err(String::from)?;
    let bs = bs as u64;
    if bs != 512 {
        return Err(String::from("only disks with 512-byte sectors for now"));
    }
    let mib = (1u64 << 20) / bs;
    let last = blocks - 1;
    let last_usable = last - 33;
    let esp_first = mib;
    let esp_last = esp_first + WHOLE_ESP / bs - 1;
    let neo_first = esp_last + 1;
    let neo_bytes = ((last_usable + 1 - neo_first) / mib) * (1 << 20);
    if neo_bytes < 16 << 30 {
        return Err(String::from("the disk is too small (Neo needs 16 GiB beside its EFI partition)"));
    }
    let mut out = String::new();
    // Only the tables and the new EFI partition are opened for writing.
    let allow = [(0, 34 * bs), ((last - 32) * bs, blocks * bs), (esp_first * bs, (esp_last + 1) * bs)];
    blockdev::install_allow(dev, &allow);
    let made = (|| -> Result<(), &'static str> {
        // Protective MBR.
        let mut mbr = [0u8; 512];
        mbr[446 + 2] = 2;
        mbr[446 + 4] = 0xEE;
        mbr[446 + 5..446 + 8].copy_from_slice(&[0xFF, 0xFF, 0xFF]);
        mbr[446 + 8..446 + 12].copy_from_slice(&1u32.to_le_bytes());
        mbr[446 + 12..446 + 16].copy_from_slice(&(last.min(0xFFFF_FFFF) as u32).to_le_bytes());
        mbr[510] = 0x55;
        mbr[511] = 0xAA;
        blockdev::write_bytes(dev, 0, &mbr)?;
        let mut h = alloc::vec![0u8; bs as usize];
        h[0..8].copy_from_slice(b"EFI PART");
        h[8..12].copy_from_slice(&0x0001_0000u32.to_le_bytes());
        h[12..16].copy_from_slice(&92u32.to_le_bytes());
        h[24..32].copy_from_slice(&1u64.to_le_bytes());
        h[32..40].copy_from_slice(&last.to_le_bytes());
        h[40..48].copy_from_slice(&34u64.to_le_bytes());
        h[48..56].copy_from_slice(&last_usable.to_le_bytes());
        h[56..72].copy_from_slice(&new_guid(b"disk"));
        h[72..80].copy_from_slice(&2u64.to_le_bytes());
        h[80..84].copy_from_slice(&128u32.to_le_bytes());
        h[84..88].copy_from_slice(&128u32.to_le_bytes());
        let mut g = Gpt {
            dev,
            bs,
            header: h,
            entries: alloc::vec![0u8; 128 * 128],
            count: 128,
            size: 128,
            first_usable: 34,
            last_usable,
            alt: last,
            alt_entries: last - 32,
        };
        let esp_guid = new_guid(b"esp");
        let e = g.entry_mut(0);
        e[..16].copy_from_slice(&ESP_TYPE);
        e[16..32].copy_from_slice(&esp_guid);
        e[32..40].copy_from_slice(&esp_first.to_le_bytes());
        e[40..48].copy_from_slice(&esp_last.to_le_bytes());
        for (i, c) in "EFI system partition".encode_utf16().enumerate() {
            e[56 + 2 * i..58 + 2 * i].copy_from_slice(&c.to_le_bytes());
        }
        let esp = Part { dev, start: esp_first * bs, len: WHOLE_ESP };
        crate::fat::format32(
            esp,
            b"NEO EFI    ",
            u32::from_le_bytes([esp_guid[0], esp_guid[1], esp_guid[2], esp_guid[3]]),
        )?;
        write_gpt(&mut g)
    })();
    blockdev::install_allow(dev, &[]);
    blockdev::forget(dev);
    made.map_err(|e| alloc::format!("making the new table: {}", e))?;
    let _ =
        writeln!(out, "New GPT on {}: EFI system partition 512 MiB (FAT32), {} MiB for Neo.", disk, neo_bytes >> 20);
    let start = (neo_first * bs).to_string();
    let bytes = neo_bytes.to_string();
    out.push_str(&install_do(&[disk, &start, &bytes, "1"], "")?);
    Ok(out)
}

/// HW 35: `do ...`, `undo <disk>`, `check`. The text after the first NUL
/// of the buffer is the Windows script (`do` only).
pub fn run(args: &str) -> String {
    let (line, script) = args.split_once('\0').unwrap_or((args, ""));
    let script = script.trim_end_matches('\0');
    let words: Vec<&str> = line.split_whitespace().collect();
    let r = match words.first().map(|w| w.to_ascii_lowercase()).as_deref() {
        Some("do") => install_do(&words[1..], script),
        Some("whole") => install_whole(&words[1..]),
        Some("update") => install_update(&words[1..]),
        Some("undo") => install_undo(&words[1..]),
        Some("back") => install_back(&words[1..]),
        Some("renewal") => renewal(&words[1..]),
        Some("gpt") => gpt_rescue(&words[1..]),
        Some("check") | None => Ok(install_check()),
        _ => Err(String::from("install: do, whole, update, back, renewal, gpt, undo or check")),
    };
    match r {
        Ok(t) => t,
        Err(e) => alloc::format!("error {}\n", e),
    }
}

/// The disk DH0:'s window is on (steps 677 and 685), if it has one.
fn window_dev() -> Option<Dev> {
    crate::virtio_blk::window()?;
    #[cfg(target_arch = "x86_64")]
    if let Some(i) = crate::virtio_blk::window_sata() {
        return Some(Dev::Sata(i as u8));
    }
    #[cfg(target_arch = "x86_64")]
    return Some(Dev::Nvme);
    #[cfg(not(target_arch = "x86_64"))]
    None
}

/// `neo.root=<GUID>` (steps 677 and 685): the Neo partition DH0: lives on,
/// on the NVMe disk or a SATA disk. Returns (disk, first sector, sectors,
/// partition number).
pub fn find_root(cmdline: &str) -> Option<Result<(Dev, u64, u64, usize), &'static str>> {
    let want = cmdline.split(' ').find_map(|w| w.strip_prefix("neo.root="))?;
    let Some(guid) = parse_guid(want) else { return Some(Err("neo.root is not a GUID")) };
    #[cfg(target_arch = "x86_64")]
    {
        let mut devs = Vec::new();
        if crate::nvme::sectors().is_some() {
            devs.push(Dev::Nvme);
        }
        devs.extend((0..crate::ahci::count()).map(|i| Dev::Sata(i as u8)));
        for dev in devs {
            let Ok(g) = read_gpt(dev) else { continue };
            for i in 0..g.count {
                if g.used(i) && g.entry(i)[16..32] == guid {
                    if g.entry(i)[..16] != NEO_TYPE {
                        return Some(Err("neo.root names a partition that is not Neo's"));
                    }
                    let (a, b) = g.range(i);
                    return Some(Ok((dev, a, b - a + 1, i + 1)));
                }
            }
        }
        Some(Err("no partition with that GUID on the NVMe or SATA disks"))
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = guid;
        Some(Err("an installed Neo on ARM comes later (AMD64 first)"))
    }
}

// ---- Step 364: GPT rescue (RESCUE GPT SAVE / CHECK / REPAIR / RESTORE) ----

/// File format of a saved partition table: magic, sector size, disk size in
/// sectors, the primary header sector, the entries, then SHA-256 of all of it.
const GPT_MAGIC: &[u8; 8] = b"NEOGPT01";

/// One copy of the table (`lba` 1 = primary, the last sector = backup):
/// the header sector and the entries, if both CRCs are right.
fn gpt_copy(dev: Dev, bs: u64, lba: u64) -> Result<(Vec<u8>, Vec<u8>), &'static str> {
    let mut h = alloc::vec![0u8; bs as usize];
    blockdev::read_bytes(dev, lba * bs, &mut h)?;
    if &h[0..8] != b"EFI PART" {
        return Err("no GPT header");
    }
    let hsize = le32(&h, 12) as usize;
    if !(92..=bs as usize).contains(&hsize) {
        return Err("odd header size");
    }
    let mut c = h[..hsize].to_vec();
    c[16..20].fill(0);
    if crate::diskfs::crc32(&c) != le32(&h, 16) {
        return Err("header CRC is wrong");
    }
    if le64(&h, 24) != lba {
        return Err("the header says it lives elsewhere");
    }
    let count = le32(&h, 80) as usize;
    let size = le32(&h, 84) as usize;
    if !(128..=512).contains(&size) || count == 0 || count > 1024 {
        return Err("odd entries");
    }
    let mut e = alloc::vec![0u8; count * size];
    blockdev::read_bytes(dev, le64(&h, 72) * bs, &mut e)?;
    if crate::diskfs::crc32(&e) != le32(&h, 88) {
        return Err("entries CRC is wrong");
    }
    Ok((h, e))
}

/// The header of a good copy rewritten as the primary one.
fn as_primary(mut h: Vec<u8>, alt: u64) -> Vec<u8> {
    if le64(&h, 24) != 1 {
        h[72..80].copy_from_slice(&2u64.to_le_bytes());
    }
    h[24..32].copy_from_slice(&1u64.to_le_bytes());
    h[32..40].copy_from_slice(&alt.to_le_bytes());
    h
}

/// A `Gpt` from a primary header and its entries, ready for `write_gpt`.
fn gpt_from(dev: Dev, bs: u64, blocks: u64, header: Vec<u8>, entries: Vec<u8>) -> Result<Gpt, String> {
    let count = le32(&header, 80) as usize;
    let size = le32(&header, 84) as usize;
    if entries.len() != count * size {
        return Err(String::from("the entries do not fit the header"));
    }
    let alt = blocks - 1;
    let es = ((count * size) as u64).div_ceil(bs);
    let g = Gpt {
        dev,
        bs,
        first_usable: le64(&header, 40),
        last_usable: le64(&header, 48),
        header: as_primary(header, alt),
        entries,
        count,
        size,
        alt,
        alt_entries: alt - es,
    };
    if g.last_usable >= g.alt_entries || g.first_usable < 2 + es {
        return Err(String::from("the table does not fit this disk"));
    }
    Ok(g)
}

fn write_tables(g: &mut Gpt) -> Result<(), String> {
    let mut allow = g.table_ranges().to_vec();
    // The protective MBR's sector stays as it is; only the tables are allowed.
    allow[0].0 = g.bs;
    blockdev::install_allow(g.dev, &allow);
    let r = write_gpt(g).map_err(String::from);
    blockdev::install_allow(g.dev, &[]);
    r
}

/// `VOL:name` on DH0: (Neo disk) or a mounted volume.
fn vol_write(spec: &str, data: &[u8]) -> Result<(), String> {
    let (vol, path) =
        spec.split_once(':').ok_or_else(|| String::from("the file: VOLUME:name, e.g. USB0:gpt-nvme.neogpt"))?;
    let path = path.trim_start_matches('/');
    if vol.eq_ignore_ascii_case("DH0") {
        return crate::diskfs::write_file(path, data).map_err(|e| alloc::format!("{}: {}", spec, e));
    }
    let i = crate::mounts::NAMES
        .iter()
        .position(|n| n.eq_ignore_ascii_case(vol))
        .ok_or_else(|| alloc::format!("{}: not a volume (DH0, USB0, USB1 or DH1)", vol))?;
    crate::mounts::write_file(i, path, data).map_err(|e| alloc::format!("{}: {}", spec, e))
}

fn vol_read(spec: &str) -> Result<Vec<u8>, String> {
    let (vol, path) =
        spec.split_once(':').ok_or_else(|| String::from("the file: VOLUME:name, e.g. USB0:gpt-nvme.neogpt"))?;
    let path = path.trim_start_matches('/');
    if vol.eq_ignore_ascii_case("DH0") {
        return crate::diskfs::read_file(path).map_err(|e| alloc::format!("{}: {}", spec, e));
    }
    let i = crate::mounts::NAMES
        .iter()
        .position(|n| n.eq_ignore_ascii_case(vol))
        .ok_or_else(|| alloc::format!("{}: not a volume (DH0, USB0, USB1 or DH1)", vol))?;
    crate::mounts::read_file(i, path).map_err(|e| alloc::format!("{}: {}", spec, e))
}

fn guid_of(h: &[u8]) -> String {
    let mut g = [0u8; 16];
    g.copy_from_slice(&h[56..72]);
    guid_text(&g)
}

/// `gpt check|save|repair|restore <disk> [VOL:file] [yes]` (step 364).
fn gpt_rescue(words: &[&str]) -> Result<String, String> {
    let usage = "gpt check <disk> | save <disk> VOL:file | repair <disk> yes | restore <disk> VOL:file yes";
    let (Some(op), Some(disk)) = (words.first(), words.get(1)) else { return Err(String::from(usage)) };
    let dev = disk_dev(disk).map_err(String::from)?;
    let (bs, blocks) = blockdev::geometry(dev).map_err(String::from)?;
    let bs = bs as u64;
    let primary = gpt_copy(dev, bs, 1);
    let backup = gpt_copy(dev, bs, blocks - 1);
    let same = matches!((&primary, &backup), (Ok(p), Ok(b)) if p.1 == b.1 && p.0[56..72] == b.0[56..72]);
    let yes = words.iter().any(|w| w.eq_ignore_ascii_case("yes"));
    let mut out = String::new();
    match op.to_ascii_lowercase().as_str() {
        "check" => {
            let state = |c: &Result<(Vec<u8>, Vec<u8>), &str>| match c {
                Ok((h, _)) => alloc::format!("good (disk {})", guid_of(h)),
                Err(e) => alloc::format!("damaged: {}", e),
            };
            let _ = writeln!(out, "GPT on {}: {} sectors of {} bytes.", disk.to_ascii_uppercase(), blocks, bs);
            let _ = writeln!(out, "  First copy (start of the disk): {}", state(&primary));
            let _ = writeln!(out, "  Backup copy (end of the disk): {}", state(&backup));
            let verdict = match (&primary, &backup) {
                (Ok(_), Ok(_)) if same => "Both copies are good and the same.",
                (Ok(_), Ok(_)) => {
                    "Both copies are good but differ: RESCUE GPT REPAIR copies the first one over the backup."
                }
                (Ok(_), Err(_)) | (Err(_), Ok(_)) => {
                    "One copy is damaged: RESCUE GPT REPAIR rebuilds it from the good one."
                }
                _ => "Both copies are damaged: only RESCUE GPT RESTORE from a saved file can help.",
            };
            let _ = writeln!(out, "  {}", verdict);
        }
        "save" => {
            let spec = words.get(2).ok_or_else(|| String::from(usage))?;
            let (h, e) = match (primary, backup) {
                (Ok(p), _) => p,
                (Err(_), Ok((h, e))) => (as_primary(h, blocks - 1), e),
                _ => return Err(String::from("both copies of the table are damaged: there is nothing good to save")),
            };
            let mut f = Vec::with_capacity(52 + h.len() + e.len());
            f.extend_from_slice(GPT_MAGIC);
            f.extend_from_slice(&(bs as u32).to_le_bytes());
            f.extend_from_slice(&blocks.to_le_bytes());
            f.extend_from_slice(&h);
            f.extend_from_slice(&e);
            let sum = crate::syscheck::sha256(&f);
            f.extend_from_slice(&sum);
            vol_write(spec, &f)?;
            let used = (0..le32(&h, 80) as usize)
                .filter(|&i| e[i * le32(&h, 84) as usize..][..16].iter().any(|&b| b != 0))
                .count();
            let _ = writeln!(
                out,
                "The partition table of {} ({} partition{}, disk {}) is saved in {} ({} bytes, SHA-256 {}).",
                disk.to_ascii_uppercase(),
                used,
                if used == 1 { "" } else { "s" },
                guid_of(&h),
                spec,
                f.len(),
                &hex(&sum)[..16]
            );
        }
        "repair" => {
            let (h, e) = match (&primary, &backup) {
                (Ok(_), Ok(_)) if same => {
                    return Ok(String::from("Both copies are good and the same: nothing to repair.\n"))
                }
                (Ok(p), _) => p.clone(),
                (Err(_), Ok((h, e))) => (h.clone(), e.clone()),
                _ => return Err(String::from("both copies are damaged: use RESCUE GPT RESTORE with a saved file")),
            };
            if !yes {
                return Err(String::from("repair writes the partition table: add YES"));
            }
            let mut g = gpt_from(dev, bs, blocks, h, e)?;
            write_tables(&mut g)?;
            let _ = writeln!(
                out,
                "Both copies of the table on {} are written again from the good one. Your partitions were not touched.",
                disk.to_ascii_uppercase()
            );
        }
        "restore" => {
            let spec = words.get(2).ok_or_else(|| String::from(usage))?;
            let f = vol_read(spec)?;
            if f.len() < 52 + 92 || &f[..8] != GPT_MAGIC {
                return Err(alloc::format!("{}: not a saved partition table", spec));
            }
            let (body, sum) = f.split_at(f.len() - 32);
            if crate::syscheck::sha256(body)[..] != sum[..] {
                return Err(alloc::format!("{}: the file is damaged (SHA-256 differs)", spec));
            }
            let fbs = le32(body, 8) as u64;
            let fblocks = le64(body, 12);
            if fbs != bs || fblocks != blocks {
                return Err(alloc::format!(
                    "{} was saved from a disk of {} sectors of {} bytes; this one has {} of {}: wrong disk",
                    spec,
                    fblocks,
                    fbs,
                    blocks,
                    bs
                ));
            }
            let h = body[20..20 + bs as usize].to_vec();
            let e = body[20 + bs as usize..].to_vec();
            // The disk's GUID must match a copy still readable, so a file
            // from another disk of the same size is refused.
            for c in [&primary, &backup].into_iter().flatten() {
                if c.0[56..72] != h[56..72] {
                    return Err(alloc::format!(
                        "{} belongs to disk {}, but this one is {}: wrong disk",
                        spec,
                        guid_of(&h),
                        guid_of(&c.0)
                    ));
                }
            }
            if !yes {
                return Err(String::from("restore writes the partition table: add YES"));
            }
            let mut g = gpt_from(dev, bs, blocks, h, e)?;
            write_tables(&mut g)?;
            let _ = writeln!(
                out,
                "The partition table of {} is back as saved in {}. Restart before using its partitions.",
                disk.to_ascii_uppercase(),
                spec
            );
        }
        _ => return Err(String::from(usage)),
    }
    Ok(out)
}
