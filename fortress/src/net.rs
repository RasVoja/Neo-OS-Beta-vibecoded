//! The network, the first slice (step 625, the owner's rule of 4 December
//! 2026: LAN and Wi-Fi drivers for the board are a must, on x86_64 first,
//! then on ARM).
//!
//! - Every network controller on the PCI bus is found and named: Ethernet
//!   (class 02/00) and Wi-Fi (02/80), with the driver it needs and what is
//!   still missing for it.
//! - **LAN** works on the Intel e1000 family (82540, 82545, 82574, I217,
//!   I218, I219: QEMU's network cards and many PC boards) and, since part
//!   2, on igb (82576, I350, I210, I211) and igc (I225, I226 2.5 GbE)
//!   with their advanced descriptors and queue registers: a bootstrap
//!   driver in the kernel, like the NVMe and sound ones, by polling. On
//!   it a tiny IPv4 stack: ARP, DHCP for the address, and ICMP echo for
//!   `NET PING`. The real stack (TCP:, UDP:, step 276) is a user-mode
//!   service later.
//! - **Marvell AQtion AQC113** (10 GbE, the owner's WRX80 board, part
//!   3): its own driver in `net/aq2.rs`, written from the register
//!   facts and not yet tried on a real card (QEMU has none).
//! - **Wi-Fi** cards need their maker's firmware and WPA2/WPA3; they come
//!   through the Linux driver box (iwlwifi, mt76, rtw89), the next part.
//!
//! Inspired by: the Amiga's SANA-II network drivers (1992), Roadshow
//! (Amiga, 2005), lwIP (2001), the Linux e1000 driver (1999).

mod aq2;
mod rtl;
pub mod tcp;

use crate::mem::{frame, PAGE_SIZE};
use crate::pci;
use crate::sync::SpinLock;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, Ordering};

// e1000 registers (Intel 8254x/8257x software developer's manuals).
const CTRL: usize = 0x0000;
const STATUS: usize = 0x0008;
const EERD: usize = 0x0014;
const ICR: usize = 0x00C0;
const IMC: usize = 0x00D8;
const RCTL: usize = 0x0100;
const TCTL: usize = 0x0400;
const TIPG: usize = 0x0410;
// Queue 0 (the rest follow: base high +4, length +8, head +0x10, tail +0x18).
const RDBAL: usize = 0x2800;
const TDBAL: usize = 0x3800;
const MTA: usize = 0x5200;
// igb and igc (82576, I210, I225 manuals).
const EECD: usize = 0x0010;
const MDIC: usize = 0x0020;
const EIMC: usize = 0x1528;
const SRRCTL: usize = 0xC00C;
const RXDCTL: usize = 0xC028;
const TXDCTL: usize = 0xE028;
const RAL0: usize = 0x5400;
const RAH0: usize = 0x5404;

const RX_N: usize = 32;
const TX_N: usize = 8;
const BUF: usize = 2048;

/// What a network controller is, by its PCI id.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The e1000 driver here, in four generations.
    E1000(Gen),
    /// Marvell AQtion AQC113 family (net/aq2.rs).
    Aq2,
    /// Realtek RTL8111/8168 (false) and RTL8125 (true) (net/rtl.rs).
    Rtl(bool),
    /// Found and named; the driver comes later.
    Later(&'static str),
    Wifi(&'static str),
}

/// The generations the driver here knows (step 625, parts 1 and 2).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Gen {
    /// 8254x: e1000.
    Classic,
    /// 82574 and the I217/I218/I219 on boards: e1000e (another EEPROM
    /// register layout).
    Newer,
    /// 82576, I350, I210, I211: igb (queues at 0xC000, advanced descriptors).
    Igb,
    /// I225 and I226 2.5 GbE: igc (as igb, its own reset bit, 2.5 Gb/s).
    Igc,
}

/// The name and kind of a network controller.
fn known(id: u32, class: u32) -> (&'static str, Kind) {
    let (vendor, device) = (id & 0xFFFF, id >> 16);
    let later = Kind::Later;
    match (vendor, device) {
        (0x8086, 0x100E) => ("Intel 82540EM (e1000)", Kind::E1000(Gen::Classic)),
        (0x8086, 0x100F) | (0x8086, 0x1004) | (0x8086, 0x1026) => ("Intel 8254x (e1000)", Kind::E1000(Gen::Classic)),
        (0x8086, 0x10D3) => ("Intel 82574L (e1000e)", Kind::E1000(Gen::Newer)),
        (0x8086, 0x153A) | (0x8086, 0x153B) => ("Intel I217 (e1000e)", Kind::E1000(Gen::Newer)),
        (0x8086, 0x15A0..=0x15A3) => ("Intel I218 (e1000e)", Kind::E1000(Gen::Newer)),
        (0x8086, 0x156F | 0x1570 | 0x15B7..=0x15BE | 0x15D6..=0x15D8 | 0x15E3 | 0x0D4C..=0x0D4F | 0x15F9..=0x15FC)
        | (0x8086, 0x1A1E | 0x1A1F | 0x0DC5..=0x0DC8 | 0x550A..=0x550D) => {
            ("Intel I219 (e1000e)", Kind::E1000(Gen::Newer))
        }
        (0x8086, 0x1533 | 0x1536..=0x1538 | 0x157B | 0x157C) => ("Intel I210 (igb)", Kind::E1000(Gen::Igb)),
        (0x8086, 0x1539) => ("Intel I211 (igb)", Kind::E1000(Gen::Igb)),
        (0x8086, 0x10C9 | 0x10E6..=0x10E8 | 0x150A | 0x1518 | 0x1526 | 0x150D) => {
            ("Intel 82576 (igb)", Kind::E1000(Gen::Igb))
        }
        (0x8086, 0x1521..=0x1524) => ("Intel I350 (igb)", Kind::E1000(Gen::Igb)),
        (0x8086, 0x15F2 | 0x15F3 | 0x0D9F | 0x125B..=0x125D | 0x3100 | 0x3102 | 0x5502) => {
            ("Intel I225/I226 2.5 GbE (igc)", Kind::E1000(Gen::Igc))
        }
        (0x8086, 0x1528 | 0x1563 | 0x15D1 | 0x15FF | 0x1572 | 0x1581..=0x1584 | 0x1589 | 0x158A | 0x158B | 0x37D2) => {
            ("Intel 10 GbE (X540, X550 or X710)", later("ixgbe or i40e, next part"))
        }
        (0x1D6A, d) if aq2::is_aq2(d) => ("Marvell AQtion AQC113 10 GbE", Kind::Aq2),
        (0x1D6A, _) => ("Marvell AQtion 10 GbE (AQC107 family)", later("atlantic AQC107, next part")),
        (0x10EC, 0x8168 | 0x8161) => ("Realtek RTL8111/8168 1 GbE", Kind::Rtl(false)),
        (0x10EC, 0x8136) => ("Realtek RTL810x 100 Mb/s", later("r8169 fast Ethernet, next part")),
        (0x10EC, 0x8125 | 0x3000) => ("Realtek RTL8125 2.5 GbE", Kind::Rtl(true)),
        (0x1AF4, 0x1000 | 0x1041) => ("virtio network card (QEMU)", later("virtio-net, next part")),
        (0x8086, 0x2723) => ("Intel Wi-Fi 6 AX200", Kind::Wifi("iwlwifi, firmware iwlwifi-cc-a0")),
        (0x8086, 0x2725) => ("Intel Wi-Fi 6E AX210", Kind::Wifi("iwlwifi, firmware iwlwifi-ty-a0-gf-a0")),
        (0x8086, 0x272B) => ("Intel Wi-Fi 7 BE200", Kind::Wifi("iwlwifi, firmware iwlwifi-gl")),
        (0x8086, 0x51F0 | 0x51F1 | 0x54F0 | 0x7AF0 | 0x7A70 | 0xA840 | 0x06F0 | 0x02F0 | 0xA0F0 | 0x34F0 | 0x43F0) => {
            ("Intel Wi-Fi (CNVi, AX201 or AX211)", Kind::Wifi("iwlwifi, firmware by model"))
        }
        (0x8086, 0x2526 | 0x24FD | 0x24F3) => ("Intel Wireless-AC (9260, 8265 or 8260)", Kind::Wifi("iwlwifi")),
        (0x14C3, 0x0608 | 0x0616 | 0x7961) => {
            ("MediaTek Wi-Fi 6/6E (MT7921 or MT7922)", Kind::Wifi("mt7921e, firmware WIFI_RAM_CODE_MT7961"))
        }
        (0x10EC, 0xB852 | 0xC852 | 0x8852) => ("Realtek Wi-Fi 6 (RTL8852)", Kind::Wifi("rtw89, firmware rtw8852")),
        (0x10EC, 0xC822 | 0xB822) => ("Realtek Wi-Fi 5 (RTL8822)", Kind::Wifi("rtw88, firmware rtw8822")),
        (0x168C, _) | (0x17CB, _) => ("Qualcomm Atheros Wi-Fi", Kind::Wifi("ath9k, ath10k or ath11k")),
        _ if class >> 8 == 0x0280 => ("Wi-Fi or other wireless", Kind::Wifi("driver by model")),
        _ => ("network controller", later("not known yet")),
    }
}

fn rd(regs: usize, off: usize) -> u32 {
    unsafe { read_volatile((regs + off) as *const u32) }
}
fn wr(regs: usize, off: usize, v: u32) {
    unsafe { write_volatile((regs + off) as *mut u32, v) }
}

/// Writes PHY register `reg` through MDIC (PHY address 1).
fn mdi_write(regs: usize, reg: u32, v: u32) {
    wr(regs, MDIC, v & 0xFFFF | reg << 16 | 1 << 21 | 1 << 26);
    for _ in 0..1000 {
        if rd(regs, MDIC) & 1 << 28 != 0 {
            return;
        }
        crate::arch::delay_us(10);
    }
}

/// Waits (up to 10 ms) for `bit` of register `off` to be set.
fn wait_bit(regs: usize, off: usize, bit: u32) {
    for _ in 0..100 {
        if rd(regs, off) & bit != 0 {
            return;
        }
        crate::arch::delay_us(100);
    }
}

fn zeroed(pages: usize) -> Option<u64> {
    let p = if pages == 1 { frame::alloc() } else { frame::alloc_contiguous(pages) }?;
    // RAM is identity mapped for the kernel.
    unsafe { (p as *mut u8).write_bytes(0, pages * PAGE_SIZE as usize) };
    Some(p)
}

/// One e1000 card, set up and running (by polling).
struct E1000 {
    gen: Gen,
    regs: usize,
    mac: [u8; 6],
    rx_ring: u64,
    rx_bufs: u64,
    rx_next: usize,
    tx_ring: u64,
    tx_bufs: u64,
    tx_next: usize,
}

impl E1000 {
    /// Queue 0's registers: (RDBAL, TDBAL); the others follow at the same
    /// offsets (BAH +4, LEN +8, H +0x10, T +0x18).
    fn queues(&self) -> (usize, usize) {
        match self.gen {
            Gen::Igb | Gen::Igc => (0xC000, 0xE000),
            _ => (RDBAL, TDBAL),
        }
    }

    fn advanced(&self) -> bool {
        matches!(self.gen, Gen::Igb | Gen::Igc)
    }

    fn init(f: &pci::Function, gen: Gen) -> Result<E1000, &'static str> {
        let newer = gen != Gen::Classic;
        f.enable(0x6);
        let bar = f.mem_bar(0).ok_or("no register block")?;
        let regs = pci::map(bar)?;
        // Reset; interrupts masked (this driver polls).
        wr(regs, IMC, 0xFFFF_FFFF);
        if matches!(gen, Gen::Igb | Gen::Igc) {
            wr(regs, EIMC, 0xFFFF_FFFF);
        }
        // igc resets with DEV_RST (bit 29), the others with RST (bit 26).
        let reset = if gen == Gen::Igc { 1 << 29 } else { 1 << 26 };
        wr(regs, CTRL, rd(regs, CTRL) | reset);
        crate::arch::delay_us(if gen == Gen::Classic || gen == Gen::Newer { 2_000 } else { 20_000 });
        for _ in 0..1000 {
            if rd(regs, CTRL) & reset == 0 {
                break;
            }
            crate::arch::delay_us(100);
        }
        // igb and igc load their settings from the NVM after a reset.
        if matches!(gen, Gen::Igb | Gen::Igc) {
            for _ in 0..1000 {
                if rd(regs, EECD) & 1 << 9 != 0 {
                    break;
                }
                crate::arch::delay_us(100);
            }
            wr(regs, EIMC, 0xFFFF_FFFF);
        }
        wr(regs, IMC, 0xFFFF_FFFF);
        let _ = rd(regs, ICR);
        // Set link up, speed by itself; no link or PHY reset, no VLANs.
        let ctrl = rd(regs, CTRL) & !(1 << 3 | 1 << 31 | 1 << 7 | 1 << 30);
        wr(regs, CTRL, ctrl | 1 << 6 | 1 << 5);
        // The address: the receive address register (the firmware loads
        // it from the EEPROM), or the EEPROM itself.
        let (lo, hi) = (rd(regs, RAL0), rd(regs, RAH0));
        let mut mac = [lo as u8, (lo >> 8) as u8, (lo >> 16) as u8, (lo >> 24) as u8, hi as u8, (hi >> 8) as u8];
        if mac == [0; 6] || mac == [0xFF; 6] {
            for k in 0..3u32 {
                let (shift, done) = if newer { (2, 1 << 1) } else { (8, 1 << 4) };
                wr(regs, EERD, k << shift | 1);
                let mut word = 0;
                for _ in 0..10_000 {
                    let v = rd(regs, EERD);
                    if v & done != 0 {
                        word = v >> 16;
                        break;
                    }
                    crate::arch::delay_us(1);
                }
                mac[2 * k as usize] = word as u8;
                mac[2 * k as usize + 1] = (word >> 8) as u8;
            }
        }
        if mac == [0; 6] {
            return Err("no hardware address");
        }
        wr(regs, RAL0, u32::from_le_bytes([mac[0], mac[1], mac[2], mac[3]]));
        wr(regs, RAH0, u16::from_le_bytes([mac[4], mac[5]]) as u32 | 1 << 31);
        for k in 0..128 {
            wr(regs, MTA + 4 * k, 0);
        }
        if matches!(gen, Gen::Igb | Gen::Igc) {
            // The PHY (address 1): auto-negotiation on and started again,
            // as the Linux igb and igc drivers do after a reset.
            mdi_write(regs, 0, 1 << 12 | 1 << 9 | 1 << 6);
        }
        let e = E1000 {
            gen,
            regs,
            mac,
            rx_ring: zeroed(1).ok_or("no memory")?,
            rx_bufs: zeroed(RX_N * BUF / PAGE_SIZE as usize).ok_or("no memory")?,
            rx_next: 0,
            tx_ring: zeroed(1).ok_or("no memory")?,
            tx_bufs: zeroed(TX_N * BUF / PAGE_SIZE as usize).ok_or("no memory")?,
            tx_next: 0,
        };
        // Receive: 32 descriptors of 16 bytes, each a 2 KiB buffer.
        for i in 0..RX_N {
            e.give_rx(i);
        }
        let (rq, tq) = e.queues();
        wr(regs, rq, e.rx_ring as u32);
        wr(regs, rq + 4, (e.rx_ring >> 32) as u32);
        wr(regs, rq + 8, (RX_N * 16) as u32);
        if e.advanced() {
            // Advanced one-buffer descriptors, 2 KiB buffers, drop when
            // full; then the queue is switched on and waited for.
            wr(regs, SRRCTL, 2 | 1 << 25 | 1 << 31);
            wr(regs, RXDCTL, rd(regs, RXDCTL) | 1 << 25);
            wait_bit(regs, RXDCTL, 1 << 25);
        }
        wr(regs, rq + 0x10, 0);
        wr(regs, rq + 0x18, (RX_N - 1) as u32);
        // On, broadcasts too, 2 KiB buffers, the CRC stripped.
        wr(regs, RCTL, 1 << 1 | 1 << 15 | 1 << 26);
        wr(regs, tq, e.tx_ring as u32);
        wr(regs, tq + 4, (e.tx_ring >> 32) as u32);
        wr(regs, tq + 8, (TX_N * 16) as u32);
        wr(regs, tq + 0x10, 0);
        wr(regs, tq + 0x18, 0);
        if e.advanced() {
            wr(regs, TXDCTL, rd(regs, TXDCTL) | 1 << 25);
            wait_bit(regs, TXDCTL, 1 << 25);
        }
        // On, short packets padded, the collision values of the manual.
        wr(regs, TCTL, 1 << 1 | 1 << 3 | 0x0F << 4 | 0x40 << 12);
        wr(regs, TIPG, 0x0060_200A);
        Ok(e)
    }

    /// Hands receive descriptor `i` its buffer (again).
    fn give_rx(&self, i: usize) {
        let d = (self.rx_ring + 16 * i as u64) as *mut u64;
        unsafe {
            d.write_volatile(self.rx_bufs + (i * BUF) as u64);
            // The second half: the status (legacy) or the header address
            // (advanced), cleared either way.
            d.add(1).write_volatile(0);
        }
    }

    /// Link up, and its speed in Mb/s.
    fn link(&self) -> Option<u32> {
        let s = rd(self.regs, STATUS);
        if self.gen == Gen::Igc && s & 2 != 0 && s & 1 << 22 != 0 {
            return Some(2500);
        }
        (s & 2 != 0).then(|| match s >> 6 & 3 {
            0 => 10,
            1 => 100,
            _ => 1000,
        })
    }

    fn send(&mut self, frame: &[u8]) -> bool {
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
            if self.advanced() {
                // Advanced data descriptor: length, type 3, end of packet,
                // insert the CRC, report status, extended; payload length.
                let cmd = len as u32 | 3 << 20 | 1 << 24 | 1 << 25 | 1 << 27 | 1 << 29;
                (d.add(8) as *mut u32).write_volatile(cmd);
                (d.add(12) as *mut u32).write_volatile((len as u32) << 14);
            } else {
                (d.add(8) as *mut u16).write_volatile(len as u16);
                // End of packet, insert the CRC, report status.
                d.add(11).write_volatile(1 | 2 | 8);
                d.add(12).write_volatile(0);
            }
        }
        fence(Ordering::SeqCst);
        self.tx_next = (i + 1) % TX_N;
        wr(self.regs, self.queues().1 + 0x18, self.tx_next as u32);
        let status = (self.tx_ring + 16 * i as u64 + 12) as *const u8;
        for _ in 0..100_000 {
            if unsafe { status.read_volatile() } & 1 != 0 {
                return true;
            }
            crate::arch::delay_us(1);
        }
        false
    }

    /// The next frame received, if one is there.
    fn recv(&mut self, out: &mut [u8; BUF]) -> Option<usize> {
        let i = self.rx_next;
        let d = (self.rx_ring + 16 * i as u64) as *mut u8;
        // Legacy: status at byte 12, length at 8. Advanced write-back:
        // status at 8 (bit 0 done), length at 12.
        let (status_at, len_at) = if self.advanced() { (8, 12) } else { (12, 8) };
        let status = unsafe { d.add(status_at).read_volatile() };
        if status & 1 == 0 {
            return None;
        }
        fence(Ordering::SeqCst);
        let len = unsafe { (d.add(len_at) as *const u16).read_volatile() } as usize;
        let len = len.min(BUF);
        unsafe {
            core::ptr::copy_nonoverlapping((self.rx_bufs + (i * BUF) as u64) as *const u8, out.as_mut_ptr(), len);
        }
        self.give_rx(i);
        self.rx_next = (i + 1) % RX_N;
        wr(self.regs, self.queues().0 + 0x18, i as u32);
        Some(len)
    }
}

/// The card Neo drives: an Intel e1000 family one or an AQC113.
enum Hw {
    Intel(E1000),
    Aq(aq2::Aq2),
    Rtl(rtl::Rtl),
}

/// A card that is up, with its address.
struct Card {
    mac: [u8; 6],
    hw: Hw,
}

impl Card {
    fn link(&self) -> Option<u32> {
        match &self.hw {
            Hw::Intel(e) => e.link(),
            Hw::Aq(a) => a.link(),
            Hw::Rtl(r) => r.link(),
        }
    }
    fn send(&mut self, frame: &[u8]) -> bool {
        match &mut self.hw {
            Hw::Intel(e) => e.send(frame),
            Hw::Aq(a) => a.send(frame),
            Hw::Rtl(r) => r.send(frame),
        }
    }
    fn recv(&mut self, out: &mut [u8; BUF]) -> Option<usize> {
        match &mut self.hw {
            Hw::Intel(e) => e.recv(out),
            Hw::Aq(a) => a.recv(out),
            Hw::Rtl(r) => r.recv(out),
        }
    }
}

/// One controller found on the bus.
struct Found {
    func: pci::Function,
    name: &'static str,
    kind: Kind,
}

/// The address the card got (DHCP).
#[derive(Clone, Copy, Default)]
struct Lease {
    ip: [u8; 4],
    mask: [u8; 4],
    gateway: [u8; 4],
    dns: [u8; 4],
    server: [u8; 4],
}

struct Net {
    found: Vec<Found>,
    card: Option<(usize, Card)>,
    trouble: Option<&'static str>,
    lease: Option<Lease>,
    gateway_mac: Option<[u8; 6]>,
}

static NET: SpinLock<Option<Net>> = SpinLock::new(None);

/// Finds every network controller and sets up the first e1000 one.
/// Returns the boot log's lines (empty without a network controller).
pub fn init() -> String {
    let funcs = pci::find_all(|f| f.class >> 16 == 0x02);
    let mut found = Vec::new();
    for f in funcs {
        let (name, kind) = known(f.id, f.class);
        found.push(Found { func: f, name, kind });
    }
    let mut net = Net { found, card: None, trouble: None, lease: None, gateway_mac: None };
    for (k, f) in net.found.iter().enumerate() {
        let up = match f.kind {
            Kind::E1000(gen) => E1000::init(&f.func, gen).map(|e| Card { mac: e.mac, hw: Hw::Intel(e) }),
            Kind::Aq2 => aq2::Aq2::init(&f.func).map(|a| Card { mac: a.mac, hw: Hw::Aq(a) }),
            Kind::Rtl(fast) => rtl::Rtl::init(&f.func, fast).map(|r| Card { mac: r.mac, hw: Hw::Rtl(r) }),
            _ => continue,
        };
        match up {
            Ok(c) => {
                net.card = Some((k, c));
                break;
            }
            Err(e) => net.trouble = Some(e),
        }
    }
    let mut text = String::new();
    describe(&net, &mut text);
    *NET.lock() = Some(net);
    text
}

fn mac_text(m: &[u8; 6]) -> String {
    alloc::format!("{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}", m[0], m[1], m[2], m[3], m[4], m[5])
}
fn ip_text(a: &[u8; 4]) -> String {
    alloc::format!("{}.{}.{}.{}", a[0], a[1], a[2], a[3])
}

fn describe(net: &Net, t: &mut String) {
    for (k, f) in net.found.iter().enumerate() {
        let (vendor, device) = (f.func.id & 0xFFFF, f.func.id >> 16);
        let place = alloc::format!("{:02x}:{:02x}.{}", f.func.bus, f.func.dev, f.func.func);
        match f.kind {
            Kind::Wifi(driver) => {
                let _ = writeln!(
                    t,
                    "Wi-Fi: {:04x}:{:04x} {} at {}: found; it needs its maker's firmware ({}) and WPA2/WPA3, which come next (step 625, part 2).",
                    vendor, device, f.name, place, driver
                );
            }
            Kind::Later(driver) => {
                let _ = writeln!(
                    t,
                    "LAN: {:04x}:{:04x} {} at {}: found; its driver ({}) comes next. Neo drives the Intel e1000, e1000e, igb and igc families, the Marvell AQC113 and the Realtek RTL8111/8168 and RTL8125 today.",
                    vendor, device, f.name, place, driver
                );
            }
            Kind::E1000(_) | Kind::Aq2 | Kind::Rtl(_) => match &net.card {
                Some((c, e)) if *c == k => {
                    let link = match e.link() {
                        Some(speed) => alloc::format!("link up, {} Mb/s", speed),
                        None => String::from("no link yet (is the cable in? it can take a few seconds)"),
                    };
                    let _ = write!(
                        t,
                        "LAN: {:04x}:{:04x} {} at {}, MAC {}, {}",
                        vendor,
                        device,
                        f.name,
                        place,
                        mac_text(&e.mac),
                        link
                    );
                    if let Hw::Aq(a) = &e.hw {
                        let (ma, mi, b) = a.firmware;
                        let _ = write!(t, ", card firmware {}.{}.{} (driver not yet tried on a real card)", ma, mi, b);
                    }
                    if let Hw::Rtl(_) = &e.hw {
                        let _ = write!(t, " (driver not yet tried on a real chip)");
                    }
                    match &net.lease {
                        Some(l) => {
                            let bits = l.mask.iter().map(|b| b.count_ones()).sum::<u32>();
                            let _ = writeln!(
                                t,
                                ", address {}/{}, gateway {}, DNS {} (DHCP).",
                                ip_text(&l.ip),
                                bits,
                                ip_text(&l.gateway),
                                ip_text(&l.dns)
                            );
                        }
                        None => {
                            let _ = writeln!(t, ".");
                        }
                    }
                }
                _ => {
                    let _ = writeln!(
                        t,
                        "LAN: {:04x}:{:04x} {} at {}: not set up ({}).",
                        vendor,
                        device,
                        f.name,
                        place,
                        net.trouble.unwrap_or("another card is used")
                    );
                }
            },
        }
    }
}

// The tiny stack: Ethernet, ARP, IPv4, UDP (DHCP) and ICMP (echo).
const BROADCAST: [u8; 6] = [0xFF; 6];

fn checksum(data: &[u8]) -> u16 {
    let mut sum = 0u32;
    for pair in data.chunks(2) {
        sum += u16::from_be_bytes([pair[0], *pair.get(1).unwrap_or(&0)]) as u32;
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

/// An Ethernet frame around `payload`.
fn ether(to: [u8; 6], from: [u8; 6], kind: u16, payload: &[u8]) -> Vec<u8> {
    let mut f = Vec::with_capacity(14 + payload.len());
    f.extend_from_slice(&to);
    f.extend_from_slice(&from);
    f.extend_from_slice(&kind.to_be_bytes());
    f.extend_from_slice(payload);
    f
}

/// An IPv4 packet around `payload`.
fn ipv4(proto: u8, from: [u8; 4], to: [u8; 4], payload: &[u8]) -> Vec<u8> {
    ipv4_ttl(proto, from, to, payload, 64)
}

/// An IPv4 packet with its own time to live (TRACE, step 250).
fn ipv4_ttl(proto: u8, from: [u8; 4], to: [u8; 4], payload: &[u8], ttl: u8) -> Vec<u8> {
    let len = 20 + payload.len();
    let mut p = alloc::vec![0x45, 0, (len >> 8) as u8, len as u8, 0, 1, 0x40, 0, ttl, proto, 0, 0];
    p.extend_from_slice(&from);
    p.extend_from_slice(&to);
    let sum = checksum(&p);
    p[10..12].copy_from_slice(&sum.to_be_bytes());
    p.extend_from_slice(payload);
    p
}

/// A UDP datagram (checksum 0: allowed on IPv4).
fn udp(from: u16, to: u16, payload: &[u8]) -> Vec<u8> {
    let len = 8 + payload.len();
    let mut u = Vec::with_capacity(len);
    u.extend_from_slice(&from.to_be_bytes());
    u.extend_from_slice(&to.to_be_bytes());
    u.extend_from_slice(&(len as u16).to_be_bytes());
    u.extend_from_slice(&[0, 0]);
    u.extend_from_slice(payload);
    u
}

/// A DHCP message (RFC 2131): `kind` 1 discover, 3 request.
fn dhcp(mac: [u8; 6], xid: u32, kind: u8, want: Option<([u8; 4], [u8; 4])>) -> Vec<u8> {
    let mut d = alloc::vec![0u8; 240];
    d[0] = 1; // request
    d[1] = 1; // Ethernet
    d[2] = 6;
    d[4..8].copy_from_slice(&xid.to_be_bytes());
    d[10] = 0x80; // answer by broadcast, we have no address yet
    d[28..34].copy_from_slice(&mac);
    d[236..240].copy_from_slice(&[99, 130, 83, 99]);
    d.extend_from_slice(&[53, 1, kind]);
    if let Some((ip, server)) = want {
        d.extend_from_slice(&[50, 4]);
        d.extend_from_slice(&ip);
        d.extend_from_slice(&[54, 4]);
        d.extend_from_slice(&server);
    }
    d.extend_from_slice(&[55, 3, 1, 3, 6, 255]);
    d
}

/// Reads a DHCP answer for `xid`: its kind and the lease it offers.
fn dhcp_answer(frame: &[u8], xid: u32) -> Option<(u8, Lease)> {
    if frame.len() < 14 + 20 + 8 + 240 || frame[12..14] != [8, 0] || frame[23] != 17 {
        return None;
    }
    let ihl = (frame[14] & 0xF) as usize * 4;
    let u = &frame[14 + ihl..];
    if u.len() < 8 + 240 || u16::from_be_bytes([u[2], u[3]]) != 68 {
        return None;
    }
    let d = &u[8..];
    if d[0] != 2 || u32::from_be_bytes([d[4], d[5], d[6], d[7]]) != xid {
        return None;
    }
    let mut l = Lease { ip: [d[16], d[17], d[18], d[19]], ..Default::default() };
    let mut kind = 0;
    let mut at = 240;
    while at + 1 < d.len() && d[at] != 255 {
        if d[at] == 0 {
            at += 1;
            continue;
        }
        let (code, len) = (d[at], d[at + 1] as usize);
        let v = &d[(at + 2).min(d.len())..(at + 2 + len).min(d.len())];
        let four = |v: &[u8]| (v.len() >= 4).then(|| [v[0], v[1], v[2], v[3]]);
        match code {
            53 if !v.is_empty() => kind = v[0],
            1 => l.mask = four(v).unwrap_or_default(),
            3 => l.gateway = four(v).unwrap_or_default(),
            6 => l.dns = four(v).unwrap_or_default(),
            54 => l.server = four(v).unwrap_or_default(),
            _ => {}
        }
        at += 2 + len;
    }
    Some((kind, l))
}

/// Waits up to `ms` for a frame `pick` accepts; answers ARP questions for
/// our address on the way.
///
/// The time is the processor's clock (boot_ms), not a count of port
/// writes: under QEMU a port write takes far less than a microsecond, so
/// the five DHCP tries were over in about a second, before QEMU's e1000
/// had finished bringing its link up, and NET got no lease (CI and the
/// local boot test, 24 December 2026).
fn wait_for<T>(e: &mut Card, me: Option<[u8; 4]>, ms: u64, mut pick: impl FnMut(&[u8]) -> Option<T>) -> Option<T> {
    let mut buf = [0u8; BUF];
    let until = crate::arch::boot_ms().map(|now| now + ms);
    for k in 0.. {
        match until {
            Some(t) if crate::arch::boot_ms().is_some_and(|now| now >= t) => break,
            None if k >= ms * 10 => break,
            _ => {}
        }
        while let Some(n) = e.recv(&mut buf) {
            let f = &buf[..n];
            if let Some(ip) = me {
                // Someone asks who has our address: we do.
                if n >= 42 && f[12..14] == [8, 6] && f[20..22] == [0, 1] && f[38..42] == ip {
                    let mut a = alloc::vec![0, 1, 8, 0, 6, 4, 0, 2];
                    a.extend_from_slice(&e.mac);
                    a.extend_from_slice(&ip);
                    a.extend_from_slice(&f[22..28]);
                    a.extend_from_slice(&f[28..32]);
                    let asker = [f[6], f[7], f[8], f[9], f[10], f[11]];
                    let mac = e.mac;
                    e.send(&ether(asker, mac, 0x0806, &a));
                    continue;
                }
            }
            if let Some(v) = pick(f) {
                return Some(v);
            }
        }
        crate::arch::delay_us(100);
    }
    None
}

/// DHCP: discover, offer, request, acknowledge. Returns the lease.
fn get_lease(e: &mut Card) -> Result<Lease, &'static str> {
    let xid = (crate::clock::unix_seconds() as u32) ^ 0x4E45_4F21;
    let mac = e.mac;
    let send = |e: &mut Card, msg: Vec<u8>| {
        let p = ipv4(17, [0; 4], [255; 4], &udp(68, 67, &msg));
        e.send(&ether(BROADCAST, mac, 0x0800, &p))
    };
    // Five tries: QEMU's e1000 sometimes drops the first frames after
    // the receiver starts (seen once in CI, 10.12.2026).
    for _ in 0..5 {
        if !send(e, dhcp(mac, xid, 1, None)) {
            return Err("the card did not send");
        }
        let Some(offer) = wait_for(e, None, 1_500, |f| dhcp_answer(f, xid).filter(|a| a.0 == 2).map(|a| a.1)) else {
            continue;
        };
        send(e, dhcp(mac, xid, 3, Some((offer.ip, offer.server))));
        if let Some((kind, lease)) = wait_for(e, None, 1_000, |f| dhcp_answer(f, xid).filter(|a| a.0 == 5 || a.0 == 6))
        {
            if kind == 6 {
                return Err("the DHCP server said no");
            }
            return Ok(lease);
        }
    }
    Err("no DHCP server answered")
}

/// ARP: the hardware address of `ip`.
fn arp(e: &mut Card, me: [u8; 4], ip: [u8; 4]) -> Option<[u8; 6]> {
    let mut a = alloc::vec![0, 1, 8, 0, 6, 4, 0, 1];
    a.extend_from_slice(&e.mac);
    a.extend_from_slice(&me);
    a.extend_from_slice(&[0; 6]);
    a.extend_from_slice(&ip);
    let mac = e.mac;
    for _ in 0..3 {
        e.send(&ether(BROADCAST, mac, 0x0806, &a));
        let got = wait_for(e, Some(me), 500, |f| {
            (f.len() >= 42 && f[12..14] == [8, 6] && f[20..22] == [0, 2] && f[28..32] == ip)
                .then(|| [f[22], f[23], f[24], f[25], f[26], f[27]])
        });
        if got.is_some() {
            return got;
        }
    }
    None
}

/// Takes the network out of its lock for slow work (the lock is never
/// held while waiting), and puts it back.
fn with_net<T>(f: impl FnOnce(&mut Net) -> T) -> Option<T> {
    let mut net = NET.lock().take()?;
    let out = f(&mut net);
    *NET.lock() = Some(net);
    Some(out)
}

/// Gets an address by DHCP once, if a card is up and has a link.
fn ensure_lease(net: &mut Net) -> Result<(), &'static str> {
    if net.lease.is_some() {
        return Ok(());
    }
    let Some((_, e)) = net.card.as_mut() else { return Err("no card Neo drives") };
    if e.link().is_none() {
        // A link can take a moment after the reset (a 10 GbE one up to
        // about five seconds; QEMU's igb on a busy machine longer).
        for _ in 0..120 {
            crate::arch::delay_us(100_000);
            if e.link().is_some() {
                break;
            }
        }
        if e.link().is_none() {
            return Err("no link (is the cable in?)");
        }
    }
    net.lease = Some(get_lease(e)?);
    Ok(())
}

/// What `NET` shows (kernel call 28, `which` 20): every controller, and
/// the address, asked for by DHCP the first time.
pub fn listing() -> String {
    let mut t = String::new();
    let done = with_net(|net| {
        if net.found.is_empty() {
            t.push_str("Network: no network controller found on the PCI bus (USB ones come later).\n");
            return;
        }
        let tried = net.card.is_some().then(|| ensure_lease(net));
        describe(net, &mut t);
        if let Some(Err(e)) = tried {
            let _ = writeln!(t, "DHCP: {}.", e);
        }
    });
    if done.is_none() {
        t.push_str("Network: busy just now, or not started.\n");
    }
    t
}

/// `NET PING` (`which` 21): an echo to the gateway, and how long it took.
pub fn ping() -> String {
    let mut t = String::new();
    let done = with_net(|net| {
        if let Err(e) = ensure_lease(net) {
            let _ = writeln!(t, "NET PING: {}.", e);
            return;
        }
        let lease = net.lease.unwrap_or_default();
        let Some((_, e)) = net.card.as_mut() else { return };
        let gw = lease.gateway;
        let mac = match net.gateway_mac {
            Some(m) => m,
            None => match arp(e, lease.ip, gw) {
                Some(m) => {
                    net.gateway_mac = Some(m);
                    m
                }
                None => {
                    let _ = writeln!(t, "NET PING: the gateway {} did not answer ARP.", ip_text(&gw));
                    return;
                }
            },
        };
        let _ = writeln!(t, "Gateway {} is at {} (ARP).", ip_text(&gw), mac_text(&mac));
        let mut icmp = alloc::vec![8, 0, 0, 0, 0x4E, 0x45, 0, 1];
        icmp.extend_from_slice(b"Neo Boing Platinum OS ping, woof");
        let sum = checksum(&icmp);
        icmp[2..4].copy_from_slice(&sum.to_be_bytes());
        let me = e.mac;
        let start = crate::sched::TICKS.load(Ordering::Relaxed);
        e.send(&ether(mac, me, 0x0800, &ipv4(1, lease.ip, gw, &icmp)));
        let got = wait_for(e, Some(lease.ip), 1_000, |f| {
            let ihl = (f.get(14).copied().unwrap_or(0) & 0xF) as usize * 4;
            (f.len() >= 14 + ihl + 8
                && f[12..14] == [8, 0]
                && f[23] == 1
                && f[14 + ihl] == 0
                && f[14 + ihl + 4..14 + ihl + 6] == [0x4E, 0x45])
            .then_some(())
        });
        let ms = (crate::sched::TICKS.load(Ordering::Relaxed) - start) * 1000 / crate::arch::HZ as u64;
        match got {
            Some(()) => {
                let _ = writeln!(t, "Reply from {}: under {} ms.", ip_text(&gw), ms.max(10));
            }
            None => {
                let _ = writeln!(t, "No echo from {} (ARP works, so the cable and the card do).", ip_text(&gw));
            }
        }
    });
    if done.is_none() {
        t.push_str("Network: busy just now, or not started.\n");
    }
    t
}

// ---- Step 250: NTP, DNS, ROUTE, TRACE -------------------------------

/// The gateway's hardware address (ARP once, then kept).
fn gateway_mac(net: &mut Net) -> Result<[u8; 6], String> {
    let lease = net.lease.unwrap_or_default();
    if let Some(m) = net.gateway_mac {
        return Ok(m);
    }
    let Some((_, e)) = net.card.as_mut() else { return Err(String::from("no card Neo drives")) };
    match arp(e, lease.ip, lease.gateway) {
        Some(m) => {
            net.gateway_mac = Some(m);
            Ok(m)
        }
        None => Err(alloc::format!("the gateway {} did not answer ARP", ip_text(&lease.gateway))),
    }
}

fn parse_ip(text: &str) -> Option<[u8; 4]> {
    let mut ip = [0u8; 4];
    let mut parts = text.split('.');
    for b in ip.iter_mut() {
        *b = parts.next()?.parse().ok()?;
    }
    parts.next().is_none().then_some(ip)
}

/// Sends a UDP datagram through the gateway and waits for the answer
/// from `to`'s port `port` to our port `mine`.
fn udp_ask(net: &mut Net, to: [u8; 4], port: u16, mine: u16, msg: &[u8], ms: u64) -> Result<Vec<u8>, String> {
    let lease = net.lease.unwrap_or_default();
    let mac = gateway_mac(net)?;
    let Some((_, e)) = net.card.as_mut() else { return Err(String::from("no card Neo drives")) };
    let me = e.mac;
    for _ in 0..3 {
        e.send(&ether(mac, me, 0x0800, &ipv4(17, lease.ip, to, &udp(mine, port, msg))));
        let got = wait_for(e, Some(lease.ip), ms, |f| {
            let ihl = (f.get(14).copied().unwrap_or(0) & 0xF) as usize * 4;
            let u = 14 + ihl;
            (f.len() >= u + 8
                && f[12..14] == [8, 0]
                && f[23] == 17
                && f[26..30] == to
                && f[u..u + 2] == port.to_be_bytes()
                && f[u + 2..u + 4] == mine.to_be_bytes())
            .then(|| f[u + 8..].to_vec())
        });
        if let Some(g) = got {
            return Ok(g);
        }
    }
    Err(alloc::format!("{} did not answer", ip_text(&to)))
}

/// DNS: the first IPv4 address of `name` (an A question to the lease's
/// DNS server, or the gateway).
fn resolve(net: &mut Net, name: &str) -> Result<[u8; 4], String> {
    resolve_via(net, name, None)
}

/// As `resolve`, asking `server` if given (NSLOOKUP <name> <server>).
fn resolve_via(net: &mut Net, name: &str, server: Option<[u8; 4]>) -> Result<[u8; 4], String> {
    if let Some(ip) = parse_ip(name) {
        return Ok(ip);
    }
    let lease = net.lease.unwrap_or_default();
    let dns = server.unwrap_or(if lease.dns == [0; 4] { lease.gateway } else { lease.dns });
    let id = (crate::clock::unix_seconds() as u16) ^ 0x4E4F;
    let mut q = alloc::vec![(id >> 8) as u8, id as u8, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in name.trim_end_matches('.').split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(alloc::format!("{}: not a host name", name));
        }
        q.push(label.len() as u8);
        q.extend_from_slice(label.as_bytes());
    }
    q.extend_from_slice(&[0, 0, 1, 0, 1]);
    let a = udp_ask(net, dns, 53, 40053, &q, 1_500)?;
    if a.len() < 12 || a[0..2] != id.to_be_bytes() {
        return Err(String::from("a strange DNS answer"));
    }
    let answers = u16::from_be_bytes([a[6], a[7]]);
    // Skip the question.
    let mut at = 12;
    while at < a.len() && a[at] != 0 {
        at += 1 + a[at] as usize;
    }
    at += 5;
    for _ in 0..answers {
        // The name: a pointer (2 bytes) or labels.
        if at >= a.len() {
            break;
        }
        if a[at] & 0xC0 == 0xC0 {
            at += 2;
        } else {
            while at < a.len() && a[at] != 0 {
                at += 1 + a[at] as usize;
            }
            at += 1;
        }
        if at + 10 > a.len() {
            break;
        }
        let kind = u16::from_be_bytes([a[at], a[at + 1]]);
        let len = u16::from_be_bytes([a[at + 8], a[at + 9]]) as usize;
        at += 10;
        if kind == 1 && len == 4 && at + 4 <= a.len() {
            return Ok([a[at], a[at + 1], a[at + 2], a[at + 3]]);
        }
        at += len;
    }
    Err(alloc::format!("{}: no address (DNS {})", name, ip_text(&dns)))
}

/// What Neo DOS asks with kernel call 28, `which` 42: `ntp [server]`,
/// `route`, `trace <host>`, `dns <name>`.
pub fn tools(args: &str) -> String {
    let mut t = String::new();
    let mut w = args.split_whitespace();
    let what = w.next().unwrap_or("");
    let arg = w.next();
    let done = with_net(|net| {
        if let Err(e) = ensure_lease(net) {
            let _ = writeln!(t, "error {}", e);
            return;
        }
        let lease = net.lease.unwrap_or_default();
        match what {
            "route" => {
                let mut prefix = 0;
                for b in lease.mask {
                    prefix += b.count_ones();
                }
                let net_ip = [0, 1, 2, 3].map(|k| lease.ip[k] & lease.mask[k]);
                let _ = writeln!(t, "net {}/{} lan0 {}", ip_text(&net_ip), prefix, ip_text(&lease.ip));
                let _ = writeln!(t, "default {} lan0", ip_text(&lease.gateway));
                let _ = writeln!(t, "dns {}", ip_text(&lease.dns));
            }
            "dns" => match resolve_via(net, arg.unwrap_or(""), w.next().and_then(parse_ip)) {
                Ok(ip) => {
                    let _ = writeln!(t, "ip {}", ip_text(&ip));
                }
                Err(e) => {
                    let _ = writeln!(t, "error {}", e);
                }
            },
            "ntp" => {
                let server = arg.unwrap_or("pool.ntp.org");
                let ip = match resolve(net, server) {
                    Ok(ip) => ip,
                    Err(e) => {
                        let _ = writeln!(t, "error {}", e);
                        return;
                    }
                };
                let mut msg = [0u8; 48];
                msg[0] = 0x23;
                match udp_ask(net, ip, 123, 40123, &msg, 1_500) {
                    Ok(a) if a.len() >= 48 && a[0] & 7 == 4 => {
                        let s = u32::from_be_bytes([a[40], a[41], a[42], a[43]]) as u64;
                        if s < 2_208_988_800 + 1_700_000_000 {
                            let _ = writeln!(t, "error the server's time is not plausible");
                            return;
                        }
                        let unix = s - 2_208_988_800;
                        let off = crate::clock::correct(unix);
                        let _ = writeln!(t, "server {} {}\nunix {}\noffset {}", server, ip_text(&ip), unix, off);
                    }
                    Ok(_) => {
                        let _ = writeln!(t, "error a strange NTP answer");
                    }
                    Err(e) => {
                        let _ = writeln!(t, "error {}", e);
                    }
                }
            }
            "trace" => {
                let target = match resolve(net, arg.unwrap_or("")) {
                    Ok(ip) => ip,
                    Err(e) => {
                        let _ = writeln!(t, "error {}", e);
                        return;
                    }
                };
                let mac = match gateway_mac(net) {
                    Ok(m) => m,
                    Err(e) => {
                        let _ = writeln!(t, "error {}", e);
                        return;
                    }
                };
                let Some((_, e)) = net.card.as_mut() else { return };
                let me = e.mac;
                for ttl in 1..=15u8 {
                    let mut icmp = alloc::vec![8, 0, 0, 0, 0x4E, 0x54, 0, ttl];
                    icmp.extend_from_slice(b"Neo TRACE");
                    let sum = checksum(&icmp);
                    icmp[2..4].copy_from_slice(&sum.to_be_bytes());
                    let start = crate::sched::TICKS.load(Ordering::Relaxed);
                    e.send(&ether(mac, me, 0x0800, &ipv4_ttl(1, lease.ip, target, &icmp, ttl)));
                    // Time exceeded (11) from a router on the way, or the echo reply (0).
                    let got = wait_for(e, Some(lease.ip), 1_000, |f| {
                        let ihl = (f.get(14).copied().unwrap_or(0) & 0xF) as usize * 4;
                        let i = 14 + ihl;
                        (f.len() >= i + 8 && f[12..14] == [8, 0] && f[23] == 1 && (f[i] == 11 || f[i] == 0))
                            .then(|| ([f[26], f[27], f[28], f[29]], f[i]))
                    });
                    let ms = (crate::sched::TICKS.load(Ordering::Relaxed) - start) * 1000 / crate::arch::HZ as u64;
                    match got {
                        Some((from, kind)) => {
                            let _ = writeln!(t, "hop {} {} {}", ttl, ip_text(&from), ms.max(10));
                            if kind == 0 || from == target {
                                break;
                            }
                        }
                        None => {
                            let _ = writeln!(t, "hop {} * 0", ttl);
                        }
                    }
                }
            }
            _ => {
                let _ = writeln!(t, "error ntp [server] | route | trace <host> | dns <name>");
            }
        }
    });
    if done.is_none() {
        t.push_str("error the network is busy just now, or not started\n");
    }
    t
}
