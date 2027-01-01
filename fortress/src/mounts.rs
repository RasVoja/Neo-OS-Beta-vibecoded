//! Volumes from other systems' disks (steps 343 and 344): `USB0:` and
//! `USB1:` for the first two USB sticks, `DH1:` for a partition of the
//! first disk that is not a Neo disk (Windows, Linux).
//!
//! A stick is mounted by itself when it is plugged in: its first partition
//! Neo has a handler for (FAT, exFAT, NTFS). `DH1:` is mounted the first
//! time it is asked for, from the first disk's largest NTFS, exFAT or FAT
//! partition, read only. `MOUNT` lists every disk, its partitions and what
//! they hold; `MOUNT DH1: DH0 3` takes partition 3 instead; `DISMOUNT
//! USB0:` lets a stick go (pull it out after that).
//!
//! `DH2:` (S-184 test: "I also need my DATA disk") is the next disk with
//! files on it: another NVMe drive, an NVMe namespace or a SATA disk that
//! is not DH1:'s, its largest NTFS, exFAT or FAT partition, read only, the
//! first time it is asked for. `MOUNT DH2: DISK2 1` takes another one.
//!
//! The handlers (FAT, exFAT, NTFS) are in the kernel for now, like the
//! other bootstrap drivers; the Amiga way (a handler per file system in
//! `L:`, one task each, docs/FILESYSTEM.md 344) comes with the move to
//! user mode.
//!
//! Inspired by: AmigaDOS handlers and MountList (1985), the Amiga's
//! CrossDOS `PC0:` (1989), and the Mac's disks on the desk (1984).

use crate::blockdev::{self, Dev, Fs, Part};
use crate::exfat::Exfat;
use crate::fat::Fat;
use crate::ntfs::Ntfs;
use crate::sync::SpinLock;
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub const NAMES: [&str; 4] = ["USB0", "USB1", "DH1", "DH2"];
/// Most files a volume lists (a stick with more still reads them by name).
const MAX_LIST: usize = 4000;
/// Largest file read or written in one go.
pub const MAX_FILE: usize = 64 * 1024 * 1024;

enum Handler {
    Fat(Fat),
    Exfat(Exfat),
    Ntfs(Ntfs),
}

struct Mount {
    dev: Dev,
    number: u32,
    fs: Handler,
    part: Part,
    /// The listing, kept until the next write.
    list: Option<Vec<(String, u64, u64)>>,
    /// Mounted by hand (MOUNT): kept when sticks come and go.
    by_hand: bool,
    read_only: bool,
}

static MOUNTS: SpinLock<[Option<Mount>; 4]> = SpinLock::new([None, None, None, None]);
/// The stick generation the USB mounts were made for.
static SEEN: AtomicU64 = AtomicU64::new(u64::MAX);
/// DH1: was looked for (once; MOUNT can change it).
static DH1_LOOKED: AtomicBool = AtomicBool::new(false);
/// DH2: (the DATA disk) was looked for.
static DH2_LOOKED: AtomicBool = AtomicBool::new(false);
/// DISMOUNT of a stick: not mounted again until it is pulled out.
static HELD_BACK: SpinLock<Vec<u64>> = SpinLock::new(Vec::new());

fn mount_part(dev: Dev, f: &blockdev::Found) -> Result<Mount, &'static str> {
    let fs = match f.fs {
        Fs::Fat => Handler::Fat(Fat::mount(f.part)?),
        Fs::Exfat => Handler::Exfat(Exfat::mount(f.part)?),
        Fs::Ntfs => Handler::Ntfs(Ntfs::mount(f.part)?),
        _ => return Err("Neo has no handler for that file system yet"),
    };
    let read_only = matches!(fs, Handler::Ntfs(_)) || !blockdev::writable(dev);
    Ok(Mount { dev, number: f.number, fs, part: f.part, list: None, by_hand: false, read_only })
}

/// The first partition of `dev` with a handler (the largest, for DH1:).
fn first_handled(dev: Dev, largest: bool) -> Option<Mount> {
    let mut parts = blockdev::partitions(dev).ok()?;
    parts.retain(|p| p.fs.handled());
    if largest {
        // Windows' own partition first (NTFS), then the largest.
        parts.sort_by_key(|p| core::cmp::Reverse((p.fs == Fs::Ntfs, p.part.len)));
    }
    parts.iter().find_map(|p| mount_part(dev, p).ok())
}

/// Brings the USB mounts in step with the sticks plugged in.
fn refresh() {
    #[cfg(target_arch = "x86_64")]
    {
        let generation = crate::usbstore::GENERATION.load(Ordering::Relaxed);
        if SEEN.swap(generation, Ordering::Relaxed) == generation {
            return;
        }
        let ids: Vec<u64> =
            (0..crate::usbstore::count()).filter_map(|i| crate::usbstore::info(i).map(|s| s.0)).collect();
        HELD_BACK.lock().retain(|id| ids.contains(id));
        let mut m = MOUNTS.lock();
        // Mounts of sticks that went away.
        for slot in m.iter_mut() {
            if let Some(mt) = slot {
                if let Dev::Usb(id) = mt.dev {
                    if !ids.contains(&id) {
                        blockdev::forget(mt.dev);
                        *slot = None;
                    }
                }
            }
        }
        let held = HELD_BACK.lock().clone();
        for id in ids {
            let dev = Dev::Usb(id);
            if held.contains(&id) || m.iter().flatten().any(|mt| mt.dev == dev) {
                continue;
            }
            let Some(free) = m[..2].iter().position(|s| s.is_none()) else { break };
            if let Some(mt) = first_handled(dev, false) {
                crate::kprintln!("{}: mounted ({}, partition {}).", NAMES[free], kind(&mt.fs), mt.number);
                m[free] = Some(mt);
            }
        }
    }
}

/// DH1: from the first disk, the first time it is asked for.
fn look_for_dh1() {
    if DH1_LOOKED.swap(true, Ordering::Relaxed) {
        return;
    }
    if MOUNTS.lock()[2].is_some() {
        return;
    }
    let mut devs: Vec<Dev> = other_system_disk().into_iter().collect();
    // Then the SATA disks (step 684), when the first disk has nothing to read.
    #[cfg(target_arch = "x86_64")]
    devs.extend((0..crate::ahci::count()).map(|i| Dev::Sata(i as u8)));
    let Some((dev, mut mt)) = devs.into_iter().find_map(|d| first_handled(d, true).map(|m| (d, m))) else { return };
    {
        crate::kprintln!("DH1: mounted ({}, partition {} of {}, read only).", kind(&mt.fs), mt.number, dev_name(dev));
        mt.read_only = true;
        MOUNTS.lock()[2] = Some(mt);
    }
}

/// DH2: from the next disk with files (a DATA disk), the first time it is
/// asked for: the other NVMe drives, the namespaces, then the SATA disks,
/// leaving out DH1:'s disk.
fn look_for_dh2() {
    look_for_dh1();
    if DH2_LOOKED.swap(true, Ordering::Relaxed) {
        return;
    }
    let taken: Vec<Dev> = MOUNTS.lock().iter().flatten().map(|m| m.dev).collect();
    if MOUNTS.lock()[3].is_some() {
        return;
    }
    #[allow(unused_mut)]
    let mut devs: Vec<Dev> = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        devs.extend(crate::nvme::other_drives().into_iter().map(Dev::NvmeDrive));
        devs.extend(crate::nvme::extra_namespaces().into_iter().map(Dev::NvmeNs));
        devs.extend((0..crate::ahci::count()).map(|i| Dev::Sata(i as u8)));
    }
    devs.retain(|d| !taken.contains(d) && Some(*d) != other_system_disk());
    let found = devs.into_iter().find_map(|d| first_handled(d, true).map(|m| (d, m))).or_else(|| {
        // No other disk: a second partition of the first disk (a DATA
        // partition beside Windows), not the one DH1: holds.
        let dev = other_system_disk()?;
        let dh1 = MOUNTS.lock()[2].as_ref().filter(|m| m.dev == dev).map(|m| m.number);
        let mut parts = blockdev::partitions(dev).ok()?;
        parts.retain(|p| p.fs.handled() && Some(p.number) != dh1 && p.number != 0);
        parts.sort_by_key(|p| core::cmp::Reverse((p.fs == Fs::Ntfs, p.part.len)));
        parts.iter().find_map(|p| mount_part(dev, p).ok()).map(|m| (dev, m))
    });
    let Some((dev, mut mt)) = found else { return };
    crate::kprintln!("DH2: mounted ({}, partition {} of {}, read only).", kind(&mt.fs), mt.number, dev_name(dev));
    mt.read_only = true;
    MOUNTS.lock()[3] = Some(mt);
}

/// The volumes there now, one a line, for the desk's icons (HW 55):
/// `USB0 FAT32 "LABEL"` or `DH1 NTFS "Windows" ro`. Mounts the sticks
/// plugged in and looks for DH1: and DH2: once, as MOUNT does.
pub fn volumes() -> String {
    use core::fmt::Write;
    refresh();
    look_for_dh2();
    let mut s = String::new();
    for (k, mt) in MOUNTS.lock().iter().enumerate() {
        if let Some(mt) = mt {
            let label = match &mt.fs {
                Handler::Fat(f) => f.label.clone(),
                Handler::Exfat(x) => x.label.clone(),
                Handler::Ntfs(n) => n.label.clone(),
            };
            let _ = writeln!(
                s,
                "{} {} \"{}\"{}",
                NAMES[k],
                kind(&mt.fs),
                label.trim(),
                if mt.read_only { " ro" } else { "" }
            );
        }
    }
    s
}

/// The disk another system lives on: the PC's NVMe disk when DH0: is a
/// memory disk beside it, otherwise DH0: itself.
fn other_system_disk() -> Option<Dev> {
    #[cfg(target_arch = "x86_64")]
    if crate::virtio_blk::ram_disk() || crate::virtio_blk::window().is_some() {
        // DH0: is in memory or on Neo's partition: the PC's own disk is the
        // NVMe one; SATA disks (step 684) are listed by themselves.
        return crate::nvme::sectors().map(|_| Dev::Nvme);
    }
    crate::virtio_blk::sectors().map(|_| Dev::Dh0)
}

fn kind(h: &Handler) -> &'static str {
    match h {
        Handler::Fat(f) if f.bits == 32 => "FAT32",
        Handler::Fat(f) if f.bits == 16 => "FAT16",
        Handler::Fat(_) => "FAT12",
        Handler::Exfat(_) => "exFAT",
        Handler::Ntfs(_) => "NTFS",
    }
}

fn with_mount<R>(i: usize, f: impl FnOnce(&mut Mount) -> Result<R, &'static str>) -> Result<R, &'static str> {
    refresh();
    if i == 2 {
        look_for_dh1();
    }
    if i == 3 {
        look_for_dh2();
    }
    let mut m = MOUNTS.lock();
    let mt = m.get_mut(i).and_then(|s| s.as_mut()).ok_or("nothing mounted there")?;
    f(mt)
}

fn listing_of(mt: &mut Mount) -> Result<&Vec<(String, u64, u64)>, &'static str> {
    if mt.list.is_none() {
        let l = match &mt.fs {
            Handler::Fat(f) => f.list(MAX_LIST)?,
            Handler::Exfat(x) => x.list(MAX_LIST)?,
            Handler::Ntfs(n) => n.list()?,
        };
        mt.list = Some(l);
    }
    mt.list.as_ref().ok_or("no listing")
}

/// HW 47 (step 1353): "<USB0|USB1|DH1> <dir/>": the names in one
/// directory, one a line, directories ending in "/". NTFS walks to the
/// directory itself; FAT and exFAT take the names from their listing.
pub fn list_under(args: &str) -> String {
    let (vol, dir) = args.trim().split_once(' ').unwrap_or((args.trim(), ""));
    let Some(i) = NAMES.iter().position(|n| n.eq_ignore_ascii_case(vol.trim_end_matches(':'))) else {
        return String::from("error no such volume\n");
    };
    let dir = dir.trim().trim_start_matches('/');
    let r = with_mount(i, |mt| {
        if let Handler::Ntfs(n) = &mt.fs {
            return n.list_dir(dir);
        }
        Ok(listing_of(mt)?
            .iter()
            .filter_map(|e| {
                let rest = e.0.strip_prefix(dir)?;
                let inner = rest.trim_end_matches('/');
                (!inner.is_empty() && !inner.contains('/')).then(|| String::from(rest))
            })
            .collect())
    });
    match r {
        Ok(names) => {
            let mut t = String::new();
            for n in names {
                t.push_str(&n);
                t.push('\n');
            }
            t
        }
        Err(e) => alloc::format!("error {}\n", e),
    }
}

/// Whether volume `i` has something mounted.
pub fn present(i: usize) -> bool {
    with_mount(i, |_| Ok(())).is_ok()
}

/// The `index`th name on volume `i`.
pub fn name_at(i: usize, index: usize) -> Result<String, &'static str> {
    with_mount(i, |mt| listing_of(mt)?.get(index).map(|e| e.0.clone()).ok_or("no more files"))
}

pub fn read_file(i: usize, name: &str) -> Result<Vec<u8>, &'static str> {
    with_mount(i, |mt| match &mt.fs {
        Handler::Fat(f) => f.read_file(name, MAX_FILE),
        Handler::Exfat(x) => x.read_file(name, MAX_FILE),
        Handler::Ntfs(n) => n.read_file(name, MAX_FILE),
    })
}

/// A file of more than 2 MB to read piece by piece (step 1749), so a song
/// plays at once from a slow stick and a film needs no memory.
pub fn far(i: usize, name: &str) -> Option<crate::blockdev::Far> {
    const LEAST: u64 = 2 << 20;
    with_mount(i, |mt| {
        match &mt.fs {
            Handler::Fat(f) => f.far(name, LEAST),
            Handler::Exfat(x) => x.far(name, LEAST),
            Handler::Ntfs(n) => n.far(name, LEAST),
        }
        .ok_or("short")
    })
    .ok()
}

pub fn mtime(i: usize, name: &str) -> Result<u64, &'static str> {
    with_mount(i, |mt| {
        match &mt.fs {
            Handler::Fat(f) => f.mtime(name),
            Handler::Exfat(x) => x.mtime(name),
            Handler::Ntfs(n) => n.mtime(name),
        }
        .ok_or("no such file")
    })
}

pub fn write_file(i: usize, name: &str, data: &[u8]) -> Result<(), &'static str> {
    with_mount(i, |mt| {
        if mt.read_only {
            return Err("the disk is read-only");
        }
        mt.list = None;
        let r = match &mut mt.fs {
            Handler::Fat(f) => f.write_file(name, data),
            Handler::Exfat(x) => x.write_file(name, data),
            Handler::Ntfs(_) => Err("the disk is read-only"),
        };
        flush(mt.dev);
        r
    })
}

pub fn delete_file(i: usize, name: &str) -> Result<(), &'static str> {
    with_mount(i, |mt| {
        if mt.read_only {
            return Err("the disk is read-only");
        }
        mt.list = None;
        let r = match &mut mt.fs {
            Handler::Fat(f) => f.delete_file(name),
            Handler::Exfat(x) => x.delete_file(name),
            Handler::Ntfs(_) => Err("the disk is read-only"),
        };
        flush(mt.dev);
        r
    })
}

fn flush(_dev: Dev) {
    #[cfg(target_arch = "x86_64")]
    if let Dev::Usb(id) = _dev {
        if let Some(i) = crate::usbstore::find(id) {
            crate::usbstore::flush(i);
        }
    }
}

/// (writable, free bytes).
pub fn status(i: usize) -> Result<(bool, u64), &'static str> {
    with_mount(i, |mt| {
        let free = match &mut mt.fs {
            Handler::Fat(f) => f.free_bytes(),
            Handler::Exfat(x) => x.free_bytes(),
            Handler::Ntfs(n) => n.free_bytes(),
        };
        Ok((!mt.read_only, free))
    })
}

/// How much volume `i` holds (its partition's size less the free bytes).
pub fn size(i: usize) -> u64 {
    with_mount(i, |mt| Ok(mt.part.len)).unwrap_or(0)
}

fn dev_name(dev: Dev) -> String {
    match dev {
        Dev::Dh0 => String::from("DH0"),
        #[cfg(target_arch = "x86_64")]
        Dev::Nvme => String::from("NVMe"),
        #[cfg(target_arch = "x86_64")]
        Dev::NvmeNs(n) => alloc::format!("NVME{}", n),
        #[cfg(target_arch = "x86_64")]
        Dev::Sata(i) => alloc::format!("SATA{}", i),
        #[cfg(target_arch = "x86_64")]
        Dev::NvmeDrive(n) => alloc::format!("DISK{}", n),
        #[cfg(target_arch = "x86_64")]
        Dev::Usb(id) => {
            let i = crate::usbstore::find(id).unwrap_or(99);
            alloc::format!("USB stick {}", i)
        }
    }
}

/// MOUNT: every disk, its partitions, what they hold, and the volumes.
pub fn listing() -> String {
    use core::fmt::Write;
    refresh();
    look_for_dh1();
    let mut s = String::new();
    let mut disks: Vec<(Dev, String)> = Vec::new();
    match other_system_disk() {
        #[cfg(target_arch = "x86_64")]
        Some(Dev::Nvme) => {
            disks.push((Dev::Nvme, String::from("NVMe (the PC's own disk; DH0: is in memory beside it)")))
        }
        Some(_) => disks.push((Dev::Dh0, String::from("DH0 (the first disk)"))),
        None => {}
    }
    // The NVMe controller's other namespaces (step 301).
    #[cfg(target_arch = "x86_64")]
    for n in crate::nvme::extra_namespaces() {
        let size = crate::nvme::ns_sectors(n).unwrap_or(0) * 512;
        disks
            .push((Dev::NvmeNs(n), alloc::format!("NVME{} (NVMe namespace {}, {}, read only)", n, n, size_text(size))));
    }
    // The other NVMe drives (a DATA disk), read only.
    #[cfg(target_arch = "x86_64")]
    for n in crate::nvme::other_drives() {
        let size = size_text(crate::nvme::drive_sectors(n).unwrap_or(0) * 512);
        disks.push((Dev::NvmeDrive(n), alloc::format!("DISK{} (another NVMe drive, {}, read only)", n, size)));
    }
    // SATA disks (step 684), read only.
    #[cfg(target_arch = "x86_64")]
    for i in 0..crate::ahci::count() {
        if let Some(d) = crate::ahci::info(i) {
            let size = size_text(d.sectors * 512);
            disks.push((
                Dev::Sata(i as u8),
                alloc::format!(
                    "SATA{} \"{}\" on port {}, {}, {}, read only{}",
                    i,
                    d.model,
                    d.port,
                    size,
                    crate::ahci::ncq_text(d.ncq),
                    if d.gone { ", pulled out" } else { "" }
                ),
            ));
        }
    }
    #[cfg(target_arch = "x86_64")]
    for i in 0..crate::usbstore::count() {
        if let Some((id, name, blocks, block, ro, port)) = crate::usbstore::info(i) {
            let size = crate::usbstore::size_text(blocks * block as u64);
            let ro = if ro { ", write-protected" } else { "" };
            disks.push((Dev::Usb(id), alloc::format!("USB{} \"{}\" on port {}, {}{}", i, name, port, size, ro)));
        }
    }
    if disks.is_empty() {
        s.push_str("No disks.\n");
    }
    let m = MOUNTS.lock();
    for (dev, title) in &disks {
        let _ = writeln!(s, "{}", title);
        match blockdev::partitions(*dev) {
            Ok(parts) => {
                for p in parts {
                    let on = m.iter().position(|x| x.as_ref().is_some_and(|x| x.dev == *dev && x.number == p.number));
                    let size = size_text(p.part.len);
                    let _ = writeln!(
                        s,
                        "  {} {:>9}  {:<10} {}{}",
                        if p.number == 0 { String::from("all") } else { alloc::format!("{:>3}", p.number) },
                        size,
                        p.fs.name(),
                        p.kind,
                        match on {
                            Some(k) => alloc::format!("  -> {}:", NAMES[k]),
                            None if p.fs.handled() => String::new(),
                            None => String::from("  (no handler yet)"),
                        }
                    );
                }
            }
            Err(e) => {
                let _ = writeln!(s, "  {}", e);
            }
        }
    }
    for (k, mt) in m.iter().enumerate() {
        if let Some(mt) = mt {
            let label = match &mt.fs {
                Handler::Fat(f) => f.label.clone(),
                Handler::Exfat(x) => x.label.clone(),
                Handler::Ntfs(n) => n.label.clone(),
            };
            let _ = writeln!(
                s,
                "{}: {} on {} partition {}{}{}",
                NAMES[k],
                kind(&mt.fs),
                dev_name(mt.dev),
                mt.number,
                if label.is_empty() { String::new() } else { alloc::format!(", \"{}\"", label) },
                if mt.read_only { ", read only" } else { "" }
            );
        }
    }
    drop(m);
    let (n, max, hits, misses) = blockdev::cache_stats();
    let pct = (hits * 100).checked_div(hits + misses).unwrap_or(0);
    let us = blockdev::AHEAD_US.load(Ordering::Relaxed);
    let speed = if us > 0 { alloc::format!(", last 64 KiB read at {} MB/s", 65536 / us) } else { String::new() };
    let _ = writeln!(
        s,
        "Cache: {} of {} pieces of 4 KiB ({} KiB of {} KiB), {} % found in it{}.",
        n,
        max,
        n * 4,
        max * 4,
        pct,
        speed
    );
    s
}

fn size_text(bytes: u64) -> String {
    if bytes >= 1 << 30 {
        alloc::format!("{}.{} GiB", bytes >> 30, (bytes % (1 << 30)) * 10 >> 30)
    } else {
        alloc::format!("{} MiB", bytes >> 20)
    }
}

/// MOUNT <vol> <disk> <partition>: "DH1 DH0 3" or "USB0 USB1 1".
pub fn mount(args: &str) -> String {
    // Step 1265: MOUNT RESCAN looks at every SATA port again.
    if args.trim().eq_ignore_ascii_case("rescan") {
        #[cfg(target_arch = "x86_64")]
        {
            let (new, gone) = crate::ahci::rescan();
            return alloc::format!(
                "SATA ports looked at again: {} new disk(s), {} pulled out. MOUNT lists them.\n",
                new,
                gone
            );
        }
        #[cfg(not(target_arch = "x86_64"))]
        return String::from("No SATA disks on this computer.\n");
    }
    refresh();
    let w: Vec<&str> = args.split_whitespace().map(|w| w.trim_end_matches(':')).collect();
    let (Some(vol), Some(disk), Some(num)) = (w.first(), w.get(1), w.get(2).and_then(|n| n.parse::<u32>().ok())) else {
        return String::from(
            "MOUNT <USB0|USB1|DH1|DH2> <DH0|NVME|NVME2..|DISK2..|SATA0..|USB0|USB1> <partition number>\n",
        );
    };
    let Some(k) = NAMES.iter().position(|n| n.eq_ignore_ascii_case(vol)) else {
        return alloc::format!("{}: not a volume MOUNT can fill (USB0, USB1, DH1 or DH2)\n", vol);
    };
    let ns = disk.to_ascii_uppercase().strip_prefix("NVME").and_then(|n| n.parse::<u32>().ok()).filter(|&n| n >= 2);
    let sata = disk.to_ascii_uppercase().strip_prefix("SATA").and_then(|n| n.parse::<u8>().ok());
    let drive = disk.to_ascii_uppercase().strip_prefix("DISK").and_then(|n| n.parse::<u8>().ok());
    let dev = if disk.eq_ignore_ascii_case("DH0") || disk.eq_ignore_ascii_case("NVME") {
        other_system_disk()
    } else if let Some(_i) = sata {
        #[cfg(target_arch = "x86_64")]
        {
            ((_i as usize) < crate::ahci::count()).then_some(Dev::Sata(_i))
        }
        #[cfg(not(target_arch = "x86_64"))]
        None
    } else if let Some(_d) = drive {
        #[cfg(target_arch = "x86_64")]
        {
            crate::nvme::other_drives().contains(&_d).then_some(Dev::NvmeDrive(_d))
        }
        #[cfg(not(target_arch = "x86_64"))]
        None
    } else if let Some(_n) = ns {
        #[cfg(target_arch = "x86_64")]
        {
            crate::nvme::extra_namespaces().contains(&_n).then_some(Dev::NvmeNs(_n))
        }
        #[cfg(not(target_arch = "x86_64"))]
        None
    } else {
        #[cfg(target_arch = "x86_64")]
        {
            disk.to_ascii_uppercase()
                .strip_prefix("USB")
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(crate::usbstore::info)
                .map(|i| Dev::Usb(i.0))
        }
        #[cfg(not(target_arch = "x86_64"))]
        None
    };
    let Some(dev) = dev else { return alloc::format!("{}: no such disk\n", disk) };
    let parts = match blockdev::partitions(dev) {
        Ok(p) => p,
        Err(e) => return alloc::format!("{}: {}\n", disk, e),
    };
    let Some(p) = parts.iter().find(|p| p.number == num) else {
        return alloc::format!("{} has no partition {}\n", disk, num);
    };
    match mount_part(dev, p) {
        Ok(mut mt) => {
            mt.by_hand = true;
            if dev == Dev::Dh0 || Some(dev) == other_system_disk() {
                // The first disk's partitions are only read (Windows may be
                // hibernated, and DH0: itself may be a Neo disk).
                mt.read_only = true;
            }
            let text = alloc::format!(
                "{}: {} on {} partition {}{}\n",
                NAMES[k],
                kind(&mt.fs),
                disk.to_ascii_uppercase(),
                num,
                if mt.read_only { ", read only" } else { "" }
            );
            if k == 2 {
                DH1_LOOKED.store(true, Ordering::Relaxed);
            }
            if k == 3 {
                DH2_LOOKED.store(true, Ordering::Relaxed);
            }
            MOUNTS.lock()[k] = Some(mt);
            text
        }
        Err(e) => alloc::format!("{} partition {}: {}\n", disk, num, e),
    }
}

/// DISMOUNT <vol>: the volume goes; a stick can be pulled out then.
/// IMAGE WRITE (step 763): the buffer holds `w <stick> <block>`, a newline
/// and whole blocks of the image; each piece is read back and compared.
/// `f <stick>` asks the stick to put its cache on the flash at the end.
/// A stick that is mounted as a volume is refused: DISMOUNT it first.
#[cfg(target_arch = "x86_64")]
pub fn image_write(b: &[u8]) -> String {
    let nl = b.iter().position(|&c| c == b'\n').unwrap_or(b.len());
    let head = core::str::from_utf8(&b[..nl]).unwrap_or("");
    let mut w = head.split_whitespace();
    let kind = w.next().unwrap_or("");
    let Some(i) = w.next().and_then(|x| x.parse::<usize>().ok()) else {
        return String::from("error w <stick> <block>\n");
    };
    let Some((id, _, blocks, block, ro, _)) = crate::usbstore::info(i) else {
        return String::from("error no such stick\n");
    };
    if kind == "f" {
        crate::usbstore::flush(i);
        blockdev::forget(Dev::Usb(id));
        return String::from("ok flushed\n");
    }
    let Some(lba) = w.next().and_then(|x| x.parse::<u64>().ok()) else {
        return String::from("error w <stick> <block>\n");
    };
    if ro {
        return String::from("error the stick is write-protected\n");
    }
    refresh();
    if MOUNTS.lock().iter().any(|m| m.as_ref().is_some_and(|m| m.dev == Dev::Usb(id))) {
        return String::from("error mounted\n");
    }
    let data = if nl < b.len() { &b[nl + 1..] } else { &[][..] };
    let block = block as usize;
    if data.is_empty() || data.len() % block != 0 {
        return String::from("error not whole blocks\n");
    }
    if lba + (data.len() / block) as u64 > blocks {
        return String::from("error the image is larger than the stick\n");
    }
    if let Err(e) = crate::usbstore::write(i, lba, data) {
        return alloc::format!("error {}\n", e);
    }
    let mut back = alloc::vec![0u8; data.len()];
    if let Err(e) = crate::usbstore::read(i, lba, &mut back) {
        return alloc::format!("error reading back: {}\n", e);
    }
    if back != data {
        return alloc::format!("error block {} reads back different\n", lba);
    }
    alloc::format!("ok {}\n", data.len() / block)
}

pub fn dismount(args: &str) -> String {
    let vol = args.trim().trim_end_matches(':');
    let Some(k) = NAMES.iter().position(|n| n.eq_ignore_ascii_case(vol)) else {
        return String::from("DISMOUNT <USB0|USB1|DH1|DH2>\n");
    };
    refresh();
    let gone = MOUNTS.lock()[k].take();
    match gone {
        Some(mt) => {
            flush(mt.dev);
            blockdev::forget(mt.dev);
            #[cfg(target_arch = "x86_64")]
            if let Dev::Usb(id) = mt.dev {
                HELD_BACK.lock().push(id);
                return alloc::format!("{}: dismounted. You can pull the stick out now.\n", NAMES[k]);
            }
            alloc::format!("{}: dismounted.\n", NAMES[k])
        }
        None => alloc::format!("{}: nothing is mounted there.\n", NAMES[k]),
    }
}

/// The disks for the installer (steps 230, 231 and 673): the disk another
/// system lives on and the other NVMe namespaces (USB sticks are not
/// install targets).
fn install_disks() -> Vec<(Dev, String)> {
    let mut disks = Vec::new();
    match other_system_disk() {
        #[cfg(target_arch = "x86_64")]
        Some(Dev::Nvme) => disks.push((Dev::Nvme, String::from("NVMe"))),
        Some(d) => disks.push((d, String::from("DH0"))),
        None => {}
    }
    #[cfg(target_arch = "x86_64")]
    for n in crate::nvme::extra_namespaces() {
        disks.push((Dev::NvmeNs(n), alloc::format!("NVME{}", n)));
    }
    // SATA disks (steps 684 and 685): install targets like the NVMe disk.
    #[cfg(target_arch = "x86_64")]
    for i in 0..crate::ahci::count() {
        disks.push((Dev::Sata(i as u8), alloc::format!("SATA{}", i)));
    }
    disks
}

/// Which table a disk has: "gpt", "mbr" or "none".
fn table_of(dev: Dev) -> &'static str {
    let mut mbr = [0u8; 512];
    if blockdev::read_bytes(dev, 0, &mut mbr).is_err() || mbr[510] != 0x55 || mbr[511] != 0xAA {
        return "none";
    }
    if (0..4).any(|i| mbr[446 + 16 * i + 4] == 0xEE) {
        "gpt"
    } else if (0..4).any(|i| mbr[446 + 16 * i + 4] != 0) {
        "mbr"
    } else {
        "none"
    }
}

/// What an EFI system partition starts: the Windows Boot Manager, a
/// Linux loader (by its folder's name), Neo's own folder. Read with the
/// FAT handler, never written.
fn esp_systems(part: blockdev::Part) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(fat) = Fat::mount(part) else { return out };
    let Ok(list) = fat.list(MAX_LIST) else { return out };
    for (name, _, _) in &list {
        let low = name.to_ascii_lowercase();
        let Some(rest) = low.strip_prefix("efi/") else { continue };
        let Some((folder, file)) = rest.split_once('/') else { continue };
        let what = if folder == "microsoft" && file == "boot/bootmgfw.efi" {
            String::from("windows")
        } else if folder == "neo" && file.ends_with(".efi") {
            String::from("neo")
        } else if folder != "boot"
            && folder != "microsoft"
            && folder != "neo"
            && matches!(file, "shimx64.efi" | "grubx64.efi" | "systemd-bootx64.efi" | "shimaa64.efi" | "grubaa64.efi")
        {
            alloc::format!("linux:{}", folder)
        } else {
            continue;
        };
        if !out.contains(&what) {
            out.push(what);
        }
    }
    out
}

/// The disk map for the installer (HW 34, steps 230, 231 and 673), one
/// record a line, for programs to read:
///   disk <name> <bytes> <table> <sector size>
///   part <number> <first byte> <bytes> <file system> <kind>
///   esp <number> <what>   (windows, neo, linux:<folder>)
/// Nothing here writes to a disk.
pub fn disk_map() -> String {
    use core::fmt::Write;
    let mut s = String::new();
    for (dev, name) in install_disks() {
        let Ok((bs, blocks)) = blockdev::geometry(dev) else { continue };
        let _ = writeln!(s, "disk {} {} {} {}", name, blocks * bs as u64, table_of(dev), bs);
        let Ok(parts) = blockdev::partitions(dev) else { continue };
        for p in &parts {
            let _ = writeln!(
                s,
                "part {} {} {} {} {}",
                p.number,
                p.part.start,
                p.part.len,
                p.fs.name().replace(' ', "_"),
                p.kind
            );
        }
        for p in parts.iter().filter(|p| p.kind == "EFI system" && p.fs == Fs::Fat) {
            for what in esp_systems(p.part) {
                let _ = writeln!(s, "esp {} {}", p.number, what);
            }
        }
    }
    s
}
