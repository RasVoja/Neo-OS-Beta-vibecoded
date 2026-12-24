//! SATA disks on an AHCI controller (PCI class 01/06/01), step 684.
//!
//! Many PCs still carry a SATA SSD or hard disk beside the NVMe one (the
//! ASUS WRX80 has eight SATA ports). Like the NVMe driver this is a
//! bootstrap driver in the kernel: it finds every controller, takes over
//! from the firmware (BIOS/OS handoff), starts every port that has a disk
//! (CD and DVD drives, ATAPI, are left alone), asks the disk who it is
//! (IDENTIFY DEVICE) and moves data with READ and WRITE DMA EXT, one
//! command slot at a time, finding completions by polling.
//!
//! A SATA disk usually holds someone's own system, so it is read only:
//! `MOUNT` lists it as `SATA0`, `SATA1`... and mounts its FAT, exFAT or
//! NTFS partitions. Only the Installer writes, inside the ranges its plan
//! allows (blockdev, steps 674 and 685), and DH0: when it lives on Neo's
//! own partition of the disk (`neo.root`, step 685).
//!
//! Step 1265 (first part, round 19): the disk says whether it can queue
//! commands (NCQ, and how deep), and `MOUNT RESCAN` looks at every port
//! again: a disk plugged in while Neo runs gets its `SATAn` name, a disk
//! pulled out is marked gone and every read says so instead of waiting.
//! Commands still go one at a time; queued reads are the next part.
//!
//! Inspired by: AHCI 1.0 (Intel, 2004), the Amiga's `scsi.device` with one
//! unit per drive (Commodore, 1990), and Linux's libata (2003).

use crate::mem::{frame, PAGE_SIZE};
use crate::pci;
use crate::sync::SpinLock;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, Ordering};

pub const SECTOR: usize = 512;

// Host registers.
const HOST_CAP: usize = 0x00;
const HOST_GHC: usize = 0x04;
const HOST_PI: usize = 0x0C;
const HOST_CAP2: usize = 0x24;
const HOST_BOHC: usize = 0x28;
const GHC_AE: u32 = 1 << 31;

// Port registers (at 0x100 + port * 0x80).
const P_CLB: usize = 0x00;
const P_FB: usize = 0x08;
const P_IS: usize = 0x10;
const P_IE: usize = 0x14;
const P_CMD: usize = 0x18;
const P_TFD: usize = 0x20;
const P_SIG: usize = 0x24;
const P_SSTS: usize = 0x28;
const P_SERR: usize = 0x30;
const P_CI: usize = 0x38;
const CMD_ST: u32 = 1;
const CMD_FRE: u32 = 1 << 4;
const CMD_FR: u32 = 1 << 14;
const CMD_CR: u32 = 1 << 15;
const TFD_ERR: u32 = 1;
const TFD_DRQ: u32 = 1 << 3;
const TFD_BSY: u32 = 1 << 7;
const IS_TFES: u32 = 1 << 30;
/// A SATA disk (ATAPI drives say 0xEB140101).
const SIG_ATA: u32 = 0x0000_0101;

// ATA commands.
const ATA_IDENTIFY: u8 = 0xEC;
const ATA_READ_DMA_EXT: u8 = 0x25;
const ATA_WRITE_DMA_EXT: u8 = 0x35;

/// Pages a command moves at most (one PRD entry each): 64 KiB.
const PAGES: usize = 16;

/// One disk on one port.
struct Disk {
    regs: usize,
    port: u32,
    /// One page: the command list (1 KiB), the received FISes (256 bytes at
    /// 1 KiB) and the command table (at 2 KiB).
    page: u64,
    bounce: [u64; PAGES],
    sectors: u64,
    model: String,
    /// Queue depth when both the controller and the disk can queue (NCQ).
    ncq: u8,
    /// Pulled out (found by a read or by `MOUNT RESCAN`).
    gone: bool,
}

pub struct Info {
    pub port: u32,
    pub sectors: u64,
    pub model: String,
    pub ncq: u8,
    pub gone: bool,
}

/// The controllers' registers, for `MOUNT RESCAN`.
static CTRLS: SpinLock<Vec<usize>> = SpinLock::new(Vec::new());
const CAP_SNCQ: u32 = 1 << 30;

static DISKS: SpinLock<Vec<SpinLock<Disk>>> = SpinLock::new(Vec::new());
/// Controllers found and ports that had a CD/DVD drive (for the log).
static SEEN: SpinLock<(usize, usize)> = SpinLock::new((0, 0));

fn reg(regs: usize, off: usize) -> u32 {
    unsafe { read_volatile((regs + off) as *const u32) }
}
fn set(regs: usize, off: usize, v: u32) {
    unsafe { write_volatile((regs + off) as *mut u32, v) }
}

/// Waits until `done` holds, about `ms` milliseconds (counted in reads).
fn wait(ms: u64, mut done: impl FnMut() -> bool) -> bool {
    for _ in 0..ms * 1000 {
        if done() {
            return true;
        }
        core::hint::spin_loop();
    }
    done()
}

fn zeroed_page() -> Option<u64> {
    let p = frame::alloc()?;
    unsafe { (p as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
    Some(p)
}

impl Disk {
    fn port_reg(&self, off: usize) -> u32 {
        reg(self.regs, 0x100 + self.port as usize * 0x80 + off)
    }
    fn port_set(&self, off: usize, v: u32) {
        set(self.regs, 0x100 + self.port as usize * 0x80 + off, v)
    }

    /// Runs one ATA command in slot 0: `count` sectors at `lba` through the
    /// bounce pages (`bytes` of them), writing when `write`.
    fn command(&mut self, cmd: u8, lba: u64, count: u16, bytes: usize, write: bool) -> Result<(), &'static str> {
        if !wait(1000, || self.port_reg(P_TFD) & (TFD_BSY | TFD_DRQ) == 0) {
            return Err("the SATA disk is busy");
        }
        let list = self.page as *mut u32;
        let table = self.page + 2048;
        let entries = bytes.div_ceil(PAGE_SIZE as usize).max(1);
        unsafe {
            // Command header 0: a 5-dword FIS, write or read, PRD entries.
            write_volatile(list, 5 | (write as u32) << 6 | (entries as u32) << 16);
            write_volatile(list.add(1), 0);
            write_volatile(list.add(2), table as u32);
            write_volatile(list.add(3), (table >> 32) as u32);
            let t = table as *mut u8;
            t.write_bytes(0, 0x80 + 16 * PAGES);
            // Register FIS, host to device.
            let fis = [
                0x27,
                0x80,
                cmd,
                0,
                lba as u8,
                (lba >> 8) as u8,
                (lba >> 16) as u8,
                0x40,
                (lba >> 24) as u8,
                (lba >> 32) as u8,
                (lba >> 40) as u8,
                0,
                count as u8,
                (count >> 8) as u8,
                0,
                0,
            ];
            for (i, b) in fis.iter().enumerate() {
                write_volatile(t.add(i), *b);
            }
            let mut left = bytes;
            for (i, page) in self.bounce.iter().take(entries).enumerate() {
                let n = left.min(PAGE_SIZE as usize);
                let prd = t.add(0x80 + 16 * i) as *mut u32;
                write_volatile(prd, *page as u32);
                write_volatile(prd.add(1), (*page >> 32) as u32);
                write_volatile(prd.add(3), (n as u32).max(2) - 1);
                left -= n;
            }
        }
        self.port_set(P_IS, u32::MAX);
        fence(Ordering::SeqCst);
        self.port_set(P_CI, 1);
        let ok = wait(5000, || self.port_reg(P_CI) & 1 == 0 || self.port_reg(P_IS) & IS_TFES != 0);
        fence(Ordering::SeqCst);
        if !ok {
            return Err("the SATA disk did not answer");
        }
        if self.port_reg(P_IS) & IS_TFES != 0 || self.port_reg(P_TFD) & TFD_ERR != 0 {
            self.port_set(P_IS, u32::MAX);
            return Err("the SATA disk reported an error");
        }
        Ok(())
    }

    fn transfer(&mut self, mut lba: u64, read: Option<&mut [u8]>, data: Option<&[u8]>) -> Result<(), &'static str> {
        if self.gone || self.port_reg(P_SSTS) & 0xF != 3 {
            self.gone = true;
            return Err("the SATA disk was pulled out (MOUNT RESCAN finds it again)");
        }
        let len = read.as_ref().map_or_else(|| data.map_or(0, |d| d.len()), |r| r.len());
        if len % SECTOR != 0 {
            return Err("not whole sectors");
        }
        if lba + (len / SECTOR) as u64 > self.sectors {
            return Err("sector out of range");
        }
        let chunk = PAGES * PAGE_SIZE as usize;
        let mut done = 0;
        let mut read = read;
        while done < len {
            let n = (len - done).min(chunk);
            if let Some(d) = data {
                for (i, page) in self.bounce.iter().enumerate() {
                    let from = done + i * PAGE_SIZE as usize;
                    if from >= done + n {
                        break;
                    }
                    let k = (done + n - from).min(PAGE_SIZE as usize);
                    unsafe { core::ptr::copy_nonoverlapping(d[from..].as_ptr(), *page as *mut u8, k) };
                }
            }
            let write = data.is_some();
            let cmd = if write { ATA_WRITE_DMA_EXT } else { ATA_READ_DMA_EXT };
            self.command(cmd, lba, (n / SECTOR) as u16, n, write)?;
            if let Some(r) = read.as_deref_mut() {
                for (i, page) in self.bounce.iter().enumerate() {
                    let from = done + i * PAGE_SIZE as usize;
                    if from >= done + n {
                        break;
                    }
                    let k = (done + n - from).min(PAGE_SIZE as usize);
                    unsafe { core::ptr::copy_nonoverlapping(*page as *const u8, r[from..].as_mut_ptr(), k) };
                }
            }
            done += n;
            lba += (n / SECTOR) as u64;
        }
        Ok(())
    }
}

/// Stops a port's engines so its memory can be set (AHCI 1.3, 10.1.2).
fn stop(regs: usize, port: usize) -> bool {
    let p = 0x100 + port * 0x80;
    set(regs, p + P_CMD, reg(regs, p + P_CMD) & !CMD_ST);
    let a = wait(500, || reg(regs, p + P_CMD) & CMD_CR == 0);
    set(regs, p + P_CMD, reg(regs, p + P_CMD) & !CMD_FRE);
    a && wait(500, || reg(regs, p + P_CMD) & CMD_FR == 0)
}

fn start_port(regs: usize, port: u32) -> Result<Disk, &'static str> {
    let p = 0x100 + port as usize * 0x80;
    if !stop(regs, port as usize) {
        return Err("the port did not stop");
    }
    let page = zeroed_page().ok_or("no memory for the SATA port")?;
    let mut bounce = [0u64; PAGES];
    for b in bounce.iter_mut() {
        *b = zeroed_page().ok_or("no memory for the SATA port")?;
    }
    set(regs, p + P_CLB, page as u32);
    set(regs, p + P_CLB + 4, (page >> 32) as u32);
    set(regs, p + P_FB, (page + 1024) as u32);
    set(regs, p + P_FB + 4, ((page + 1024) >> 32) as u32);
    set(regs, p + P_SERR, u32::MAX);
    set(regs, p + P_IS, u32::MAX);
    set(regs, p + P_IE, 0);
    set(regs, p + P_CMD, reg(regs, p + P_CMD) | CMD_FRE);
    wait(1000, || reg(regs, p + P_TFD) & (TFD_BSY | TFD_DRQ) == 0);
    set(regs, p + P_CMD, reg(regs, p + P_CMD) | CMD_ST);
    let mut d = Disk { regs, port, page, bounce, sectors: 1, model: String::new(), ncq: 0, gone: false };
    d.command(ATA_IDENTIFY, 0, 0, SECTOR, false)?;
    let id = unsafe { core::slice::from_raw_parts(d.bounce[0] as *const u16, 256) };
    let lba48 = id[83] & (1 << 10) != 0;
    d.sectors = if lba48 {
        id[100] as u64 | (id[101] as u64) << 16 | (id[102] as u64) << 32 | (id[103] as u64) << 48
    } else {
        id[60] as u64 | (id[61] as u64) << 16
    };
    // Bigger logical sectors (word 106 bit 12) are not read yet.
    if id[106] & 0xC000 == 0x4000 && id[106] & (1 << 12) != 0 {
        return Err("the disk has sectors bigger than 512 bytes (not read yet)");
    }
    let mut model = String::new();
    for w in &id[27..47] {
        model.push((*w >> 8) as u8 as char);
        model.push((*w & 0xFF) as u8 as char);
    }
    d.model = String::from(model.trim());
    // Words 75 and 76: queue depth and NCQ (ATA8-ACS 7.16).
    if reg(regs, HOST_CAP) & CAP_SNCQ != 0 && id[76] & (1 << 8) != 0 {
        d.ncq = (id[75] & 31) as u8 + 1;
    }
    if d.sectors == 0 {
        return Err("the disk says it has no sectors");
    }
    Ok(d)
}

/// Looks for AHCI controllers and their disks; returns how many disks.
pub fn init() -> usize {
    let funcs = pci::find_all(|f| f.class == 0x01_06_01);
    let mut found = Vec::new();
    let mut atapi = 0;
    for f in &funcs {
        f.enable(0x6);
        let Some(bar) = f.mem_bar(5) else { continue };
        let Ok(regs) = pci::map(bar) else { continue };
        // Take the controller over from the firmware, if it asks.
        if reg(regs, HOST_CAP2) & 1 != 0 {
            set(regs, HOST_BOHC, reg(regs, HOST_BOHC) | 2);
            wait(30, || reg(regs, HOST_BOHC) & 1 == 0);
        }
        set(regs, HOST_GHC, reg(regs, HOST_GHC) | GHC_AE);
        if reg(regs, HOST_CAP) >> 31 == 0 {
            // 32-bit addresses only: our pages may be above 4 GiB.
            crate::kprintln!("SATA: a controller without 64-bit addresses is left alone.");
            continue;
        }
        CTRLS.lock().push(regs);
        let pi = reg(regs, HOST_PI);
        for port in 0..32u32 {
            if pi & (1 << port) == 0 {
                continue;
            }
            let p = 0x100 + port as usize * 0x80;
            if reg(regs, p + P_SSTS) & 0xF != 3 {
                continue;
            }
            if reg(regs, p + P_SIG) != SIG_ATA {
                atapi += 1;
                continue;
            }
            match start_port(regs, port) {
                Ok(d) => found.push(SpinLock::new(d)),
                Err(e) => crate::kprintln!("SATA: port {}: {}", port, e),
            }
        }
    }
    *SEEN.lock() = (funcs.len(), atapi);
    let n = found.len();
    *DISKS.lock() = found;
    n
}

/// Controllers found and CD/DVD drives left alone.
pub fn seen() -> (usize, usize) {
    *SEEN.lock()
}

pub fn count() -> usize {
    DISKS.lock().len()
}

pub fn info(i: usize) -> Option<Info> {
    let disks = DISKS.lock();
    let d = disks.get(i)?.lock();
    Some(Info { port: d.port, sectors: d.sectors, model: d.model.clone(), ncq: d.ncq, gone: d.gone })
}

/// `MOUNT RESCAN`: marks pulled-out disks gone and starts new ones. A new
/// disk takes the place of a gone one on the same port, so its `SATAn`
/// name comes back; else it is added at the end. Returns (new, gone).
pub fn rescan() -> (usize, usize) {
    let ctrls = CTRLS.lock().clone();
    let mut disks = DISKS.lock();
    let mut gone = 0;
    for d in disks.iter() {
        let mut d = d.lock();
        if !d.gone && d.port_reg(P_SSTS) & 0xF != 3 {
            d.gone = true;
        }
        gone += d.gone as usize;
    }
    let mut new = 0;
    for &regs in &ctrls {
        let pi = reg(regs, HOST_PI);
        for port in 0..32u32 {
            let p = 0x100 + port as usize * 0x80;
            if pi & (1 << port) == 0 || reg(regs, p + P_SSTS) & 0xF != 3 || reg(regs, p + P_SIG) != SIG_ATA {
                continue;
            }
            let here = disks.iter().position(|d| {
                let d = d.lock();
                d.regs == regs && d.port == port
            });
            if here.is_some_and(|i| !disks[i].lock().gone) {
                continue;
            }
            match start_port(regs, port) {
                Ok(d) => {
                    new += 1;
                    match here {
                        Some(i) => {
                            gone -= 1;
                            *disks[i].lock() = d;
                        }
                        None => disks.push(SpinLock::new(d)),
                    }
                }
                Err(e) => crate::kprintln!("SATA: port {}: {}", port, e),
            }
        }
    }
    (new, gone)
}

pub fn sectors(i: usize) -> Option<u64> {
    let disks = DISKS.lock();
    let n = disks.get(i)?.lock().sectors;
    Some(n)
}

pub fn read(i: usize, sector: u64, buf: &mut [u8]) -> Result<(), &'static str> {
    let t = crate::iostat::now();
    let disks = DISKS.lock();
    let r = disks.get(i).ok_or("no such SATA disk")?.lock().transfer(sector, Some(buf), None);
    crate::iostat::record(crate::iostat::Kind::Sata, false, buf.len(), t);
    r
}

/// Writes: callers check the Installer's allowed ranges or DH0:'s window.
pub fn write_any(i: usize, sector: u64, buf: &[u8]) -> Result<(), &'static str> {
    let t = crate::iostat::now();
    let disks = DISKS.lock();
    let r = disks.get(i).ok_or("no such SATA disk")?.lock().transfer(sector, None, Some(buf));
    crate::iostat::record(crate::iostat::Kind::Sata, true, buf.len(), t);
    r
}

/// A line per disk for the boot log.
pub fn lines() -> Vec<String> {
    (0..count())
        .filter_map(info)
        .enumerate()
        .map(|(i, d)| {
            alloc::format!(
                "SATA{}: port {}, \"{}\", {} MiB, {}, read only (step 684){}",
                i,
                d.port,
                d.model,
                d.sectors * SECTOR as u64 >> 20,
                ncq_text(d.ncq),
                if d.gone { ", pulled out" } else { "" }
            )
        })
        .collect()
}

/// "NCQ, 32 deep" or "no NCQ".
pub fn ncq_text(n: u8) -> String {
    if n > 0 {
        alloc::format!("NCQ, {} deep", n)
    } else {
        String::from("no NCQ")
    }
}
