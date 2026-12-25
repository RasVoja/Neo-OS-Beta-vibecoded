//! The Marvell AQtion AQC113 family (10 GbE, "Antigua", also AQC113C,
//! AQC113CS, AQC114CS, AQC115C, AQC116C): the LAN of the owner's ASRock
//! WRX80 Creator R2.0 and of many 10 GbE cards (step 625, test machine
//! row 4).
//!
//! **Written from the card's register facts, not yet tried on a real
//! card**: QEMU has no AQtion model, so the boot test only checks that
//! the code builds and that the other cards still work. The owner's
//! WRX80 is the first real test (REAL-PC-TEST 4dv).
//!
//! How it works, in short:
//! - The card has its own firmware in flash. Neo restarts it (MIF boot
//!   register), waits until it says it is ready, and then talks to it
//!   through two shared windows: one Neo writes (the "in" window: MTU,
//!   link mode, the rates to offer) and one the firmware writes (the
//!   "out" window: version, link state, filter layout). After each
//!   write Neo rings a bell and waits for the firmware to have read it.
//! - Frames go through one receive ring (32 buffers of 2 KiB) and one
//!   send ring (8), polled, as the Intel driver here does.
//! - Receive filters: the unicast filter holds Neo's address, broadcasts
//!   are taken, and the action table sends every frame to queue 0
//!   (promiscuous, which is fine for DHCP, ARP and PING; the real
//!   stack in user mode chooses later).
//!
//! Own code under GPLv3, written from register addresses and the order
//! of steps; no driver code was copied.
//!
//! Inspired by: the SANA-II drivers of the Amiga (1992), the shared
//! mailbox firmware interface of Aquantia's own drivers (2017).

use super::{rd, wr, zeroed, BUF};
use crate::mem::PAGE_SIZE;
use crate::pci;
use core::sync::atomic::{fence, Ordering};

const RX_N: usize = 32;
const TX_N: usize = 8;

// The firmware mailbox.
const MIF_IN: usize = 0x12000;
const MIF_OUT: usize = 0x13000;
const HOST_FINISHED_WRITE: usize = 0x0E00;
const MCP_FINISHED_READ: usize = 0x0E04;
const MIF_BOOT: usize = 0x3040;
const HOST_REQ_INT: usize = 0x0F00;
const HOST_REQ_INT_CLR: usize = 0x0F08;
// Boot register bits.
const BOOT_STARTED: u32 = 1 << 24;
const BOOT_FAILED: u32 = 1 << 27 | 1 << 28 | 1 << 29;
const BOOT_DONE: u32 = BOOT_FAILED | 1 << 31;

// The "in" window (bytes).
const IN_MTU: usize = 0;
const IN_MAC: usize = 8;
const IN_LINK_CONTROL: usize = 16;
const IN_LINK_OPTIONS: usize = 24;
// The "out" window (bytes).
const OUT_TRANSACTION: usize = 0;
const OUT_VERSION: usize = 4;
const OUT_LINK_STATUS: usize = 20;
const OUT_FILTER_CAPS: usize = 1908;

// The data path (shared with the older AQC107 layout).
const TX_BUF_EN: usize = 0x7900;
const RX_BUF_EN: usize = 0x5700;
const TX_BUF_SIZE_TC0: usize = 0x7910;
const TX_BUF_THRESH_TC0: usize = 0x7914;
const RX_BUF_SIZE_TC0: usize = 0x5710;
const RX_BUF_THRESH_TC0: usize = 0x5714;
const RX_RING0: usize = 0x5B00; // base lo, +4 base hi, +8 control, +0xC head, +0x10 tail, +0x18 buffer size
const TX_RING0: usize = 0x7C00; // base lo, +4 base hi, +8 control, +0xC head, +0x10 tail
const L2_CONTROL: usize = 0x5100;
const RPF_NEW: usize = 0x5104;
const L2_UC_LO: usize = 0x5110; // + 8 * filter; hi word at +4
const L2_BC_TAG: usize = 0x50F0;
const VLAN_CONTROL: usize = 0x5280;
const MCAST_MASK: usize = 0x5270;
const ART_SECTIONS: usize = 0x6FF0;
const ART: usize = 0x14000; // + 0x10 * entry: tag, mask, action
const ART_SEMAPHORE: usize = 0x03AC;
const IRQ_MASK_CLEAR: usize = 0x2070;

// The action table: an action word (valid bit 0, queue in bits 2-7, the
// "assign" action in bits 8-9).
const ACTION_OFF: u32 = 0;
const ACTION_QUEUE0: u32 = 1 << 8 | 1;
// The entries Neo writes, from the table's own start.
const ART_L2_PROMISC_OFF: usize = 0;
const ART_VLAN_PROMISC_OFF: usize = 1;
const ART_PCP: usize = 56;

/// What went wrong while bringing the card up, for `NET` and the boot log.
pub type Trouble = &'static str;

/// One AQC113 card, set up and running (by polling).
pub struct Aq2 {
    regs: usize,
    pub mac: [u8; 6],
    /// The firmware version (major, minor, build).
    pub firmware: (u8, u8, u16),
    rx_ring: u64,
    rx_bufs: u64,
    rx_next: usize,
    tx_ring: u64,
    tx_bufs: u64,
    tx_next: usize,
}

/// Is this PCI device one of the AQC113 family (device ids ending in C0)?
pub fn is_aq2(device: u32) -> bool {
    device & 0xFF == 0xC0
}

impl Aq2 {
    fn r(&self, off: usize) -> u32 {
        rd(self.regs, off)
    }
    fn w(&self, off: usize, v: u32) {
        wr(self.regs, off, v)
    }

    /// Rings the bell after a write to the "in" window and waits (up to
    /// a second) for the firmware to have read it.
    fn finish_write(regs: usize) -> Result<(), Trouble> {
        wr(regs, HOST_FINISHED_WRITE, 1);
        for _ in 0..10_000 {
            if rd(regs, MCP_FINISHED_READ) == 0 {
                return Ok(());
            }
            crate::arch::delay_us(100);
        }
        Err("the card's firmware did not read Neo's request")
    }

    /// Reads one 32-bit word of the "out" window when the firmware is
    /// not writing it (the two halves of the transaction count match and
    /// do not change across the read).
    fn read_out(regs: usize, at: usize) -> Option<u32> {
        for _ in 0..1000 {
            let t1 = rd(regs, MIF_OUT + OUT_TRANSACTION);
            if t1 & 0xFFFF != t1 >> 16 {
                crate::arch::delay_us(10);
                continue;
            }
            let v = rd(regs, MIF_OUT + at);
            if rd(regs, MIF_OUT + OUT_TRANSACTION) == t1 {
                return Some(v);
            }
        }
        None
    }

    /// Restarts the card's firmware and waits for it.
    fn restart_firmware(regs: usize) -> Result<(), Trouble> {
        wr(regs, HOST_REQ_INT_CLR, 1);
        wr(regs, MIF_BOOT, 1);
        let mut started = false;
        for _ in 0..20_000 {
            let s = rd(regs, MIF_BOOT);
            if s != 0xFFFF_FFFF && s & BOOT_STARTED != 0 {
                started = true;
                break;
            }
            crate::arch::delay_us(10);
        }
        if !started {
            return Err("the card's boot code did not start");
        }
        let mut done = false;
        for _ in 0..20_000 {
            if rd(regs, MIF_BOOT) & BOOT_DONE != 0 || rd(regs, HOST_REQ_INT) & 1 != 0 {
                done = true;
                break;
            }
            crate::arch::delay_us(100);
        }
        if !done {
            return Err("the card's firmware did not finish starting (2 s)");
        }
        if rd(regs, MIF_BOOT) & BOOT_FAILED != 0 {
            return Err("the card's firmware failed to start");
        }
        if rd(regs, HOST_REQ_INT) & 1 != 0 {
            return Err("the card has no firmware in its flash");
        }
        Ok(())
    }

    /// Writes one action table entry, holding the table's semaphore.
    fn art_set(&self, entry: usize, tag: u32, mask: u32, action: u32) {
        for _ in 0..10_000 {
            if self.r(ART_SEMAPHORE) == 1 {
                break;
            }
            crate::arch::delay_us(1);
        }
        self.w(ART + 0x10 * entry, tag);
        self.w(ART + 0x10 * entry + 4, mask);
        self.w(ART + 0x10 * entry + 8, action);
        self.w(ART_SEMAPHORE, 1);
    }

    pub fn init(f: &pci::Function) -> Result<Aq2, Trouble> {
        f.enable(0x6);
        let bar = f.mem_bar(0).ok_or("no register block")?;
        if bar.size < 0x15000 {
            return Err("its register block is too small for an AQC113");
        }
        let regs = pci::map(bar)?;
        // All interrupts off (this driver polls).
        wr(regs, IRQ_MASK_CLEAR, 0xFFFF_FFFF);
        Self::restart_firmware(regs)?;

        // Link mode "active" and the MTU, then the address the firmware
        // read from the card's flash.
        let lc = rd(regs, MIF_IN + IN_LINK_CONTROL);
        wr(regs, MIF_IN + IN_LINK_CONTROL, lc & !0xF | 1);
        wr(regs, MIF_IN + IN_MTU, 2000);
        Self::finish_write(regs)?;
        let (lo, hi) = (rd(regs, MIF_IN + IN_MAC), rd(regs, MIF_IN + IN_MAC + 4));
        let mac = [lo as u8, (lo >> 8) as u8, (lo >> 16) as u8, (lo >> 24) as u8, hi as u8, (hi >> 8) as u8];
        if mac == [0; 6] || mac == [0xFF; 6] {
            return Err("no hardware address from the card's firmware");
        }
        let v = Self::read_out(regs, OUT_VERSION).unwrap_or(0);
        let caps = Self::read_out(regs, OUT_FILTER_CAPS).unwrap_or(0);
        let caps2 = Self::read_out(regs, OUT_FILTER_CAPS + 8).unwrap_or(0);
        // The first unicast filter Neo may use, and the first action
        // table entry (the firmware keeps the ones before it).
        let uc = match caps & 0x3F {
            n if n < 38 => n as usize,
            _ => 0,
        };
        let art_base = ((caps2 >> 16) & 0xFF) as usize * 8;
        let art_count = match ((caps2 >> 24) & 0xFF) as usize * 8 {
            0 => 128,
            n => n,
        };

        let a = Aq2 {
            regs,
            mac,
            firmware: (v as u8, (v >> 8) as u8, (v >> 16) as u16),
            rx_ring: zeroed(1).ok_or("no memory")?,
            rx_bufs: zeroed(RX_N * BUF / PAGE_SIZE as usize).ok_or("no memory")?,
            rx_next: 0,
            tx_ring: zeroed(1).ok_or("no memory")?,
            tx_bufs: zeroed(TX_N * BUF / PAGE_SIZE as usize).ok_or("no memory")?,
            tx_next: 0,
        };

        // Packet buffers: all of them to traffic class 0, with the
        // thresholds at 66 % and 50 % (in 32-byte units).
        let (txk, rxk) = (128u32, 172u32);
        a.w(TX_BUF_SIZE_TC0, a.r(TX_BUF_SIZE_TC0) & !0xFF | txk);
        a.w(TX_BUF_THRESH_TC0, (txk * 32 * 66 / 100) << 16 | (txk * 32 * 50 / 100));
        a.w(RX_BUF_SIZE_TC0, a.r(RX_BUF_SIZE_TC0) & !0x1FF | rxk);
        a.w(RX_BUF_THRESH_TC0, (rxk * 32 * 66 / 100) << 16 | (rxk * 32 * 50 / 100));
        // The send path's "SCP insert" on, as the card's own bring-up
        // order has it.
        a.w(TX_BUF_EN, a.r(TX_BUF_EN) | 1 << 2);

        // Receive filters: broadcasts to the host, every unicast filter
        // off but Neo's own, no multicast mask, untagged frames taken.
        let l2 = a.r(L2_CONTROL) & !(0xFFFF_0000 | 0x7000 | 1 << 3 | 1);
        a.w(L2_CONTROL, l2 | 0xFFFF << 16 | 1 << 12 | 1 << 3 | 1);
        for k in 0..38 {
            let hi = L2_UC_LO + 8 * k + 4;
            a.w(hi, a.r(hi) & !(1 << 31));
        }
        a.w(L2_UC_LO + 8 * uc, u32::from_be_bytes([mac[2], mac[3], mac[4], mac[5]]));
        // High word: address bytes 0-1, action "to host" (bits 16-18),
        // tag 1 (bits 22-27), on (bit 31).
        let hiw = u16::from_be_bytes([mac[0], mac[1]]) as u32 | 1 << 16 | 1 << 22 | 1 << 31;
        a.w(L2_UC_LO + 8 * uc + 4, hiw);
        a.w(L2_BC_TAG, a.r(L2_BC_TAG) & !0x3F | 1);
        a.w(MCAST_MASK, 0);
        a.w(VLAN_CONTROL, a.r(VLAN_CONTROL) & !0x3E | 1 << 1 | 1 << 2 | 1 << 3);

        // The action table: the sections Neo's entries are in switched
        // on; "drop when not for us" switched off (promiscuous); every
        // frame, whatever its priority, to queue 0.
        let first = (art_base / 8).min(16);
        let last = ((art_base + art_count) / 8).min(16);
        let mask = match ((1u32 << last) - 1) & !((1u32 << first) - 1) {
            0 => 0xFFFF,
            m => m,
        };
        a.w(ART_SECTIONS, a.r(ART_SECTIONS) | mask);
        a.art_set(art_base + ART_L2_PROMISC_OFF, 0, 0x3F | 1 << 6, ACTION_OFF);
        a.art_set(art_base + ART_VLAN_PROMISC_OFF, 0, 0xF << 10 | 1 << 14, ACTION_OFF);
        for prio in 0..8u32 {
            a.art_set(art_base + ART_PCP + prio as usize, prio << 29, 7 << 29, ACTION_QUEUE0);
        }
        a.w(RPF_NEW, a.r(RPF_NEW) | 1 << 11);

        // Receive ring 0: 32 descriptors of 16 bytes, 2 KiB buffers.
        a.w(RX_RING0 + 8, 0);
        a.w(RX_RING0, a.rx_ring as u32);
        a.w(RX_RING0 + 4, (a.rx_ring >> 32) as u32);
        a.w(RX_RING0 + 0x18, (BUF / 1024) as u32);
        for i in 0..RX_N {
            a.give_rx(i);
        }
        a.w(RX_RING0 + 8, ((RX_N / 8) as u32) << 3 | 1 << 31);
        a.w(RX_RING0 + 0x10, (RX_N - 1) as u32);
        // Send ring 0: 8 descriptors.
        a.w(TX_RING0, a.tx_ring as u32);
        a.w(TX_RING0 + 4, (a.tx_ring >> 32) as u32);
        a.w(TX_RING0 + 0x10, 0);
        a.w(TX_RING0 + 8, ((TX_N / 8) as u32) << 3 | 1 << 31);
        // The packet buffers on.
        a.w(TX_BUF_EN, a.r(TX_BUF_EN) | 1);
        a.w(RX_BUF_EN, a.r(RX_BUF_EN) | 1);

        // Last, ask the firmware to bring the link up, offering every
        // rate from 10 Mb/s to 10 Gb/s.
        let lo = rd(regs, MIF_IN + IN_LINK_OPTIONS);
        let rates = 1u32 | 1 << 1 | 1 << 2 | 1 << 3 | 1 << 5 | 1 << 7;
        wr(regs, MIF_IN + IN_LINK_OPTIONS, lo & !0xFF00 | 1 | rates << 8);
        Self::finish_write(regs)?;
        Ok(a)
    }

    /// Hands receive descriptor `i` its buffer (again).
    fn give_rx(&self, i: usize) {
        let d = (self.rx_ring + 16 * i as u64) as *mut u64;
        unsafe {
            d.write_volatile(self.rx_bufs + (i * BUF) as u64);
            // The header address (none), which is also where the card
            // writes the status back.
            d.add(1).write_volatile(0);
        }
    }

    /// Link up, and its speed in Mb/s, as the firmware reports it.
    pub fn link(&self) -> Option<u32> {
        let s = Self::read_out(self.regs, OUT_LINK_STATUS)?;
        match s >> 4 & 0xF {
            1 => Some(10),
            2 => Some(100),
            3 => Some(1000),
            4 => Some(2500),
            5 => Some(5000),
            6 => Some(10_000),
            _ => None,
        }
    }

    pub fn send(&mut self, frame: &[u8]) -> bool {
        let i = self.tx_next;
        let buf = self.tx_bufs + (i * BUF) as u64;
        let n = frame.len().min(BUF);
        let len = n.max(60);
        unsafe {
            core::ptr::copy_nonoverlapping(frame.as_ptr(), buf as *mut u8, n);
            if len > n {
                (buf as *mut u8).add(n).write_bytes(0, len - n);
            }
            let d = (self.tx_ring + 16 * i as u64) as *mut u8;
            (d as *mut u64).write_volatile(buf);
            // A data descriptor (type 1), the buffer length in bits 4-19,
            // end of packet (bit 21), write the status back (bit 27);
            // the packet length in bits 14-31 of the second word.
            let ctl = 1 | (len as u32) << 4 | 1 << 21 | 1 << 27;
            (d.add(8) as *mut u32).write_volatile(ctl);
            (d.add(12) as *mut u32).write_volatile((len as u32) << 14);
        }
        fence(Ordering::SeqCst);
        self.tx_next = (i + 1) % TX_N;
        self.w(TX_RING0 + 0x10, self.tx_next as u32);
        // Done when the card sets "descriptor done" (bit 20).
        let ctl = (self.tx_ring + 16 * i as u64 + 8) as *const u32;
        for _ in 0..100_000 {
            if unsafe { ctl.read_volatile() } & 1 << 20 != 0 {
                return true;
            }
            crate::arch::delay_us(1);
        }
        false
    }

    /// The next frame received, if one is there. A frame longer than one
    /// buffer (only with jumbo frames) is skipped.
    pub fn recv(&mut self, out: &mut [u8; BUF]) -> Option<usize> {
        loop {
            let i = self.rx_next;
            let d = (self.rx_ring + 16 * i as u64) as *mut u8;
            // Write-back: status (u16) at byte 8, bit 0 done, bit 1 end
            // of packet; length (u16) at byte 10.
            let status = unsafe { (d.add(8) as *const u16).read_volatile() };
            if status & 1 == 0 {
                return None;
            }
            fence(Ordering::SeqCst);
            let len = unsafe { (d.add(10) as *const u16).read_volatile() } as usize;
            let whole = status & 2 != 0 && len <= BUF;
            if whole {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        (self.rx_bufs + (i * BUF) as u64) as *const u8,
                        out.as_mut_ptr(),
                        len,
                    );
                }
            }
            self.give_rx(i);
            self.rx_next = (i + 1) % RX_N;
            self.w(RX_RING0 + 0x10, i as u32);
            if whole {
                return Some(len);
            }
        }
    }
}
