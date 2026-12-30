//! Realtek RTL8111/8168 (1 GbE) and RTL8125 (2.5 GbE, also the Killer
//! E3000): the LAN of very many boards and cheap cards (step 1275, test
//! machine row 5).
//!
//! **Written from the chip's register facts, not yet tried on a real
//! chip**: QEMU has no model of these chips (only the old RTL8139, a
//! different design), so the boot test only checks that the code builds
//! and that the other cards still work. REAL-PC-TEST 4dy is the first
//! real test.
//!
//! How it works, in short:
//! - The registers sit in the memory block of BAR 2 (BAR 1 on some
//!   older boards). Neo resets the chip, takes the hardware address the
//!   board's firmware loaded, and gives it one receive ring (32 buffers
//!   of 2 KiB) and one send ring (8), polled, as the Intel driver here
//!   does.
//! - The PHY is left as the board's firmware set it (auto-negotiation
//!   on). The RTL8125's own PHY firmware patch is not loaded yet: most
//!   chips link without it, a few may link only at 1 Gb/s.
//! - Receive: broadcasts, Neo's own address and all multicasts.
//!
//! Own code under GPLv3, written from register addresses and the order
//! of steps; no driver code was copied.
//!
//! Inspired by: the SANA-II drivers of the Amiga (1992), the Realtek
//! "C+" descriptor rings (2001).

use super::{zeroed, BUF};
use crate::mem::PAGE_SIZE;
use crate::pci;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, Ordering};

const RX_N: usize = 32;
const TX_N: usize = 8;

// Registers (byte offsets in the memory block).
const MAC0: usize = 0x00;
const MAR0: usize = 0x08;
const TX_DESC: usize = 0x20;
const COMMAND: usize = 0x37;
const TX_POLL_8168: usize = 0x38;
const IRQ_MASK_8168: usize = 0x3C; // u16; the RTL8125 has a u32 at 0x38
const IRQ_MASK_8125: usize = 0x38;
const TX_CONFIG: usize = 0x40;
const RX_CONFIG: usize = 0x44;
const LOCK_9346: usize = 0x50;
const PHY_STATUS: usize = 0x6C;
const RX_MAX_SIZE: usize = 0xDA;
const RX_DESC: usize = 0xE4;
const MAX_TX_PACKET: usize = 0xEC;
const MISC: usize = 0xF0;
const TX_POLL_8125: usize = 0x90;
const INT_CFG0_8125: usize = 0x34;
const INT_CFG1_8125: usize = 0x7A;

// Command register bits.
const CMD_RESET: u8 = 0x10;
const CMD_RX_ON: u8 = 0x08;
const CMD_TX_ON: u8 = 0x04;
// Descriptor bits (first word).
const OWN: u32 = 1 << 31;
const RING_END: u32 = 1 << 30;
const FIRST: u32 = 1 << 29;
const LAST: u32 = 1 << 28;
const RX_ERROR: u32 = 1 << 21;
// Receive configuration: broadcasts, own address, multicasts, DMA bursts
// without limit.
const RX_ACCEPT: u32 = 0x08 | 0x02 | 0x04;
const RX_DMA_BURST: u32 = 7 << 8;
const RX_FIFO_NONE: u32 = 7 << 13;
const RX_FETCH_8125: u32 = 8 << 27;
// Send configuration: DMA bursts without limit, the normal gap.
const TX_DMA_BURST: u32 = 7 << 8;
const TX_GAP: u32 = 3 << 24;
// The "receive data gated" bit of MISC: some boards leave it set, and
// then no frame comes in.
const RXDV_GATED: u32 = 1 << 19;

/// What went wrong while bringing the chip up, for `NET` and the boot log.
pub type Trouble = &'static str;

/// One RTL8111/8168 or RTL8125, set up and running (by polling).
pub struct Rtl {
    regs: usize,
    pub mac: [u8; 6],
    /// The 2.5 GbE RTL8125 (other places for the interrupt mask and the
    /// send bell, and a 2.5 Gb/s bit in the link status).
    pub fast: bool,
    rx_ring: u64,
    rx_bufs: u64,
    rx_next: usize,
    tx_ring: u64,
    tx_bufs: u64,
    tx_next: usize,
}

impl Rtl {
    fn r8(&self, off: usize) -> u8 {
        unsafe { read_volatile((self.regs + off) as *const u8) }
    }
    fn w8(&self, off: usize, v: u8) {
        unsafe { write_volatile((self.regs + off) as *mut u8, v) }
    }
    fn r16(&self, off: usize) -> u16 {
        unsafe { read_volatile((self.regs + off) as *const u16) }
    }
    fn w16(&self, off: usize, v: u16) {
        unsafe { write_volatile((self.regs + off) as *mut u16, v) }
    }
    fn r32(&self, off: usize) -> u32 {
        unsafe { read_volatile((self.regs + off) as *const u32) }
    }
    fn w32(&self, off: usize, v: u32) {
        unsafe { write_volatile((self.regs + off) as *mut u32, v) }
    }

    /// Brings the chip up. `fast` is true for the RTL8125.
    pub fn init(f: &pci::Function, fast: bool) -> Result<Rtl, Trouble> {
        f.enable(0x6);
        let bar = f.mem_bar(2).or_else(|| f.mem_bar(1)).ok_or("no register block in memory")?;
        if bar.size < 0x100 {
            return Err("its register block is too small for a Realtek LAN chip");
        }
        let regs = pci::map(bar)?;
        let mut t = Rtl {
            regs,
            mac: [0; 6],
            fast,
            rx_ring: zeroed(1).ok_or("no memory")?,
            rx_bufs: zeroed(RX_N * BUF / PAGE_SIZE as usize).ok_or("no memory")?,
            rx_next: 0,
            tx_ring: zeroed(1).ok_or("no memory")?,
            tx_bufs: zeroed(TX_N * BUF / PAGE_SIZE as usize).ok_or("no memory")?,
            tx_next: 0,
        };
        // Interrupts off (this driver polls), then a reset.
        t.irqs_off();
        t.w8(COMMAND, CMD_RESET);
        let mut ok = false;
        for _ in 0..1000 {
            if t.r8(COMMAND) & CMD_RESET == 0 {
                ok = true;
                break;
            }
            crate::arch::delay_us(100);
        }
        if !ok {
            return Err("the chip did not finish its reset");
        }
        for (i, b) in t.mac.iter_mut().enumerate() {
            *b = unsafe { read_volatile((regs + MAC0 + i) as *const u8) };
        }
        if t.mac == [0; 6] || t.mac == [0xFF; 6] {
            return Err("no hardware address from the board");
        }

        // The rings: every receive descriptor owned by the chip, the last
        // of each ring marked.
        for i in 0..RX_N {
            t.give_rx(i);
        }
        let tx_end = (t.tx_ring + 16 * (TX_N as u64 - 1)) as *mut u32;
        unsafe { tx_end.write_volatile(RING_END) };
        fence(Ordering::SeqCst);

        // Setup registers are written with the 93C46 lock open.
        t.w8(LOCK_9346, 0xC0);
        if fast {
            t.w32(INT_CFG0_8125, t.r32(INT_CFG0_8125) & !0x7);
            t.w16(INT_CFG1_8125, 0);
        } else {
            t.w8(MAX_TX_PACKET, 0x3F);
        }
        t.w16(RX_MAX_SIZE, BUF as u16);
        t.w32(TX_DESC, t.tx_ring as u32);
        t.w32(TX_DESC + 4, (t.tx_ring >> 32) as u32);
        t.w32(RX_DESC, t.rx_ring as u32);
        t.w32(RX_DESC + 4, (t.rx_ring >> 32) as u32);
        t.w32(MISC, t.r32(MISC) & !RXDV_GATED);
        t.w8(COMMAND, CMD_RX_ON | CMD_TX_ON);
        let rx = if fast { RX_FETCH_8125 | RX_DMA_BURST } else { RX_FIFO_NONE | RX_DMA_BURST };
        t.w32(RX_CONFIG, rx | RX_ACCEPT);
        t.w32(TX_CONFIG, TX_DMA_BURST | TX_GAP);
        // Every multicast (IPv6 and mDNS need some; the stack filters).
        t.w32(MAR0, 0xFFFF_FFFF);
        t.w32(MAR0 + 4, 0xFFFF_FFFF);
        t.w8(LOCK_9346, 0);
        t.irqs_off();
        Ok(t)
    }

    fn irqs_off(&self) {
        if self.fast {
            self.w32(IRQ_MASK_8125, 0);
            self.w32(IRQ_MASK_8125 + 4, 0xFFFF_FFFF);
        } else {
            self.w16(IRQ_MASK_8168, 0);
            self.w16(IRQ_MASK_8168 + 2, 0xFFFF);
        }
    }

    /// Hands receive descriptor `i` its buffer (again) and gives it to
    /// the chip.
    fn give_rx(&self, i: usize) {
        let d = (self.rx_ring + 16 * i as u64) as *mut u32;
        let end = if i == RX_N - 1 { RING_END } else { 0 };
        unsafe {
            (d.add(2) as *mut u64).write_volatile(self.rx_bufs + (i * BUF) as u64);
            d.add(1).write_volatile(0);
            fence(Ordering::SeqCst);
            d.write_volatile(OWN | end | BUF as u32);
        }
    }

    /// Link up, and its speed in Mb/s, from the PHY status register.
    pub fn link(&self) -> Option<u32> {
        let s = if self.fast { self.r16(PHY_STATUS) as u32 } else { self.r8(PHY_STATUS) as u32 };
        if s & 0x02 == 0 {
            return None;
        }
        Some(if self.fast && s & 0x400 != 0 {
            2500
        } else if s & 0x10 != 0 {
            1000
        } else if s & 0x08 != 0 {
            100
        } else {
            10
        })
    }

    pub fn send(&mut self, frame: &[u8]) -> bool {
        let i = self.tx_next;
        let buf = self.tx_bufs + (i * BUF) as u64;
        let n = frame.len().min(BUF);
        let len = n.max(60);
        let d = (self.tx_ring + 16 * i as u64) as *mut u32;
        unsafe {
            core::ptr::copy_nonoverlapping(frame.as_ptr(), buf as *mut u8, n);
            if len > n {
                (buf as *mut u8).add(n).write_bytes(0, len - n);
            }
            (d.add(2) as *mut u64).write_volatile(buf);
            d.add(1).write_volatile(0);
            fence(Ordering::SeqCst);
            let end = if i == TX_N - 1 { RING_END } else { 0 };
            d.write_volatile(OWN | end | FIRST | LAST | len as u32);
        }
        fence(Ordering::SeqCst);
        self.tx_next = (i + 1) % TX_N;
        if self.fast {
            self.w8(TX_POLL_8125, 0x01);
        } else {
            self.w8(TX_POLL_8168, 0x40);
        }
        // Done when the chip gives the descriptor back.
        for _ in 0..100_000 {
            if unsafe { d.read_volatile() } & OWN == 0 {
                return true;
            }
            crate::arch::delay_us(1);
        }
        false
    }

    /// The next frame received, if one is there. Frames with errors, and
    /// frames longer than one buffer, are skipped.
    pub fn recv(&mut self, out: &mut [u8; BUF]) -> Option<usize> {
        loop {
            let i = self.rx_next;
            let d = (self.rx_ring + 16 * i as u64) as *const u32;
            let s = unsafe { d.read_volatile() };
            if s & OWN != 0 {
                return None;
            }
            fence(Ordering::SeqCst);
            // The length counts the 4 bytes of the frame check.
            let len = ((s & 0x3FFF) as usize).saturating_sub(4);
            let whole = s & (FIRST | LAST) == FIRST | LAST && s & RX_ERROR == 0 && len <= BUF;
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
            if whole {
                return Some(len);
            }
        }
    }
}
