//! USB devices on an xHCI controller: setting one up (enumeration).
//!
//! For each root port with something plugged in: reset the port (USB 2
//! devices need it to be enabled), ask the controller for a device slot,
//! give the device an address with a context for its control endpoint,
//! then read its device and configuration descriptors over that endpoint.
//! A keyboard or mouse that speaks the HID boot protocol is configured and
//! switched to that protocol, so its reports have the simple fixed layout
//! a BIOS would read. Its reports then feed the keyboard input and the
//! pointer, as the PS/2 and virtio drivers do.
//!
//! A hub is set up like any device, told to the controller as a hub, and
//! then each of its ports is powered, reset and set up in turn, with the
//! route through the hubs in the device's slot. Low- and full-speed
//! devices behind a high-speed hub also name the hub's transaction
//! translator. USB 3 hubs are counted but not walked yet: their keyboards
//! and mice show on the USB 2 side of the same hub.
//!
//! Devices can come and go while the system runs (hot-plug): on a root
//! port the controller reports a port status change; behind a hub, the
//! hub reports which of its ports changed on its own interrupt endpoint
//! (a bitmap, bit n for port n), read like a keyboard's reports. Either
//! way the USB thread sets up what was plugged in, or forgets what was
//! pulled out (and everything behind it, when it was a hub) and gives the
//! slots and memory back.

use crate::mem::{frame, PAGE_SIZE};
use crate::xhci::{Controller, ProducerRing, Trb, COMPLETION_SUCCESS};
use crate::xhci::{PORT_CONNECTED, PORT_ENABLED, PORT_KEEP, PORT_RESET, PORT_RESET_CHANGE};

const TRB_SETUP: u32 = 2;
const TRB_DATA: u32 = 3;
const TRB_STATUS: u32 = 4;
const TRB_ENABLE_SLOT: u32 = 9;
const TRB_DISABLE_SLOT: u32 = 10;
const TRB_PORT_CHANGE: u32 = 34;
/// The port status bits that report a change (write 1 to clear).
const PORT_CHANGES: u32 = 0x7F << 17;
const TRB_ADDRESS_DEVICE: u32 = 11;
const TRB_EVALUATE_CONTEXT: u32 = 13;
pub(crate) const TRB_RESET_ENDPOINT: u32 = 14;
pub(crate) const TRB_SET_DEQUEUE: u32 = 16;
pub(crate) const TRB_TRANSFER_DONE: u32 = 32;
const COMPLETION_SHORT: u32 = 13;
const IDT: u32 = 1 << 6;
const IOC: u32 = 1 << 5;
const DIR_IN: u32 = 1 << 16;

/// What a device is to Neo, from its interface descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Keyboard,
    Mouse,
    /// A hub with this many ports.
    Hub(u8),
    /// A USB stick or disk (mass storage, Bulk-Only; step 526).
    Storage,
    Other,
}

/// A device that was set up (or why not).
#[derive(Debug)]
pub struct Device {
    /// The root port, then the hub port at each tier: "3" or "3.2".
    pub path: alloc::string::String,
    /// The root port it is on (through hubs or not).
    pub root_port: u32,
    /// Memory given to it (contexts, rings, buffers), freed when it goes.
    pages: alloc::vec::Vec<u64>,
    pub speed: u32,
    pub slot: u32,
    pub vendor: u16,
    pub product: u16,
    pub kind: Kind,
    /// The boot interface's interrupt IN endpoint: (address, packet size, interval).
    pub endpoint: Option<(u8, u16, u8)>,
    /// A mouse read in its own report protocol: where its fields are.
    pub pointer: Option<crate::hid::Pointer>,
    pub error: Option<&'static str>,
    /// The first three words of its slot context: route and speed, root
    /// port, transaction translator. Configure Endpoint repeats them.
    slot_ctx: [u32; 3],
    /// For a hub that was walked: what it takes to read its ports later.
    hub: Option<HubState>,
    /// Class, subclass and protocol of each interface, for the boot log.
    interfaces: alloc::string::String,
    /// A stick's endpoints and control ring, until usbstore takes them.
    pub storage: Option<StorageEps>,
    /// How a stick is driven once set up ("UAS", "Bulk-Only"), step 1407.
    pub storage_how: &'static str,
    /// Step 689: its sound is played by usbaudio.
    pub audio: bool,
    /// Step 627: a Bluetooth adapter that usbblue drives.
    bluetooth: bool,
    /// It has a USB Audio setting that plays out (not only a microphone,
    /// as a webcam has).
    sound_out: bool,
}

/// What a USB stick needs (step 526): its interface, bulk IN and OUT
/// endpoints (address, packet size) and its control ring, for clearing
/// a stalled endpoint.
#[derive(Debug)]
pub struct StorageEps {
    pub iface: u8,
    /// Bulk-Only endpoints (address, max packet), if the device has them.
    pub bulk_in: (u8, u16),
    pub bulk_out: (u8, u16),
    pub bot: bool,
    /// UAS (USB Attached SCSI, step 1407), if the device offers it.
    pub uas: Option<UasEps>,
    pub ring: ProducerRing,
    pub slot_ctx: [u32; 3],
    /// The device's speed (xHCI speed id: 3 high, 4 and up SuperSpeed).
    pub speed: u32,
}

/// A UAS interface (class 08, SCSI 06, protocol 62): its alternate
/// setting and its four pipes by their pipe usage descriptors.
#[derive(Clone, Copy, Debug)]
pub struct UasEps {
    pub iface: u8,
    pub alt: u8,
    pub command: (u8, u16),
    pub status: (u8, u16),
    pub data_in: (u8, u16),
    pub data_out: (u8, u16),
    /// The most streams the bulk pipes have (log2; 0 = none, USB 2).
    pub streams: u8,
}

/// A hub's control endpoint and where it is, kept for hot-plug behind it.
#[derive(Debug)]
struct HubState {
    ring: ProducerRing,
    /// Its buffer page (owned by the hub's device, like the ring).
    buf: u64,
    place: Place,
    ports: u8,
}

impl Device {
    pub fn speed_name(&self) -> &'static str {
        match self.speed {
            1 => "full speed",
            2 => "low speed",
            3 => "high speed",
            4 | 5 => "SuperSpeed",
            _ => "unknown speed",
        }
    }
}

fn zeroed_page() -> Option<u64> {
    let p = frame::alloc()?;
    unsafe { (p as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
    Some(p)
}

/// USB printers seen (step 708): one line each, `path|vid:pid|protocol|
/// Device ID`, for HW 45 (Neo DOS PRINTERS).
pub static PRINTERS: crate::sync::SpinLock<alloc::vec::Vec<alloc::string::String>> =
    crate::sync::SpinLock::new(alloc::vec::Vec::new());

fn printer_found(d: &Device, proto: u8, id: &str) {
    let line = alloc::format!("{}|{:04x}:{:04x}|{}|{}", d.path, d.vendor, d.product, proto, id.trim());
    crate::kprintln!("  USB port {}: printer, Device ID: {}", d.path, if id.is_empty() { "(none)" } else { id.trim() });
    let mut list = PRINTERS.lock();
    if !list.iter().any(|l| *l == line) && list.len() < 8 {
        list.push(line);
    }
}

/// A USB Audio device (interface class 01) was seen: the board's sound
/// may be on USB instead of HD Audio.
pub static AUDIO_SEEN: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

impl Device {
    fn is_audio(&self) -> bool {
        self.sound_out
    }

    /// One line for the boot log: what it is and how it is read.
    pub fn describe(&self) -> alloc::string::String {
        if let Some(e) = self.error {
            return alloc::format!("USB port {}: {}", self.path, e);
        }
        alloc::format!(
            "USB port {}: {:04x}:{:04x}, {}, slot {}, {}{}",
            self.path,
            self.vendor,
            self.product,
            self.speed_name(),
            self.slot,
            match self.kind {
                Kind::Keyboard => "keyboard (boot protocol)".into(),
                Kind::Mouse => match self.pointer {
                    None => "mouse (boot protocol)".into(),
                    Some(p) => alloc::format!(
                        "{} (report protocol{}, {}-bit {}{})",
                        if p.absolute { "tablet" } else { "mouse" },
                        p.report_id.map_or(alloc::string::String::new(), |id| alloc::format!(", report ID {}", id)),
                        p.x.size,
                        if p.absolute { "positions" } else { "movement" },
                        if p.wheel.is_some() { ", wheel" } else { "" }
                    ),
                },
                Kind::Hub(0) => "hub (its ports could not be read)".into(),
                Kind::Hub(n) => alloc::format!("hub, {} ports", n),
                Kind::Storage => match (&self.storage, self.storage_how) {
                    (_, how) if !how.is_empty() => alloc::format!("USB stick or disk (mass storage, {})", how),
                    (Some(e), _) if e.uas.is_some() && !e.bot => "USB stick or disk (mass storage, UAS)".into(),
                    (Some(e), _) if e.uas.is_some() => "USB stick or disk (mass storage, Bulk-Only and UAS)".into(),
                    _ => "USB stick or disk (mass storage, Bulk-Only)".into(),
                },
                // Class e0, subclass 01, protocol 01 (step 627).
                Kind::Other if self.bluetooth => {
                    alloc::format!("Bluetooth adapter (BLUETOOTH shows what is near; interfaces{})", self.interfaces)
                }
                Kind::Other if self.interfaces.contains(" e0.01.01") => {
                    alloc::format!("Bluetooth adapter (not started; interfaces{})", self.interfaces)
                }
                // Class 01: USB Audio. Boards like ASRock's TRX40 and WRX80
                // Creator wire their back jacks to a Realtek ALC1220-VB on
                // USB, not to HD Audio (S-162 test: "no codec").
                // Class 07: a printer (step 708); its Device ID is in PRINTERS.
                // Class 0e: USB Video Class, a webcam (step 738): found and
                // CAMERA lists its pictures, Snaps shows them.
                Kind::Other if self.interfaces.contains(" 0e.01.") => {
                    alloc::format!("webcam (USB Video Class; CAMERA and Snaps show it; interfaces{})", self.interfaces)
                }
                // 07.01.04: IPP over USB (step 721), driverless printers such as
                // the HP LaserJet MFP M139-M142.
                Kind::Other if self.interfaces.contains(" 07.01.04") => {
                    alloc::format!(
                        "printer, IPP over USB (driverless; PRINTERS shows it; interfaces{})",
                        self.interfaces
                    )
                }
                Kind::Other if self.interfaces.contains(" 07.01.") => {
                    alloc::format!("printer (USB printer class; PRINTERS shows it; interfaces{})", self.interfaces)
                }
                Kind::Other if self.audio => {
                    alloc::format!(
                        "USB sound (USB Audio Class, played by Neo: step 689; interfaces{})",
                        self.interfaces
                    )
                }
                Kind::Other if self.is_audio() => {
                    alloc::format!(
                        "USB sound (USB Audio Class, not started: SOUND says why; interfaces{})",
                        self.interfaces
                    )
                }
                Kind::Other => alloc::format!("not a boot keyboard or mouse (interfaces{})", self.interfaces),
            },
            match self.endpoint {
                Some((a, size, _)) => alloc::format!(", reports on endpoint {:#04x}, {} bytes", a, size),
                None => alloc::string::String::new(),
            }
        )
    }
}

/// Resets a USB 2 port so the device behind it is enabled; USB 3 ports
/// enable themselves.
fn reset_port(c: &Controller, port: u32) -> Result<u32, &'static str> {
    let ps = c.port_status(port);
    if ps & PORT_ENABLED == 0 {
        c.port_write(port, (ps & PORT_KEEP) | PORT_RESET);
        let mut done = false;
        for _ in 0..50_000 {
            if c.port_status(port) & PORT_RESET_CHANGE != 0 {
                done = true;
                break;
            }
            crate::arch::delay_us(10);
        }
        if !done {
            return Err("port reset did not finish");
        }
        c.port_write(port, (c.port_status(port) & PORT_KEEP) | PORT_RESET_CHANGE);
        // A device needs 10 ms after reset before it answers.
        crate::arch::delay_us(10_000);
    }
    let ps = c.port_status(port);
    if ps & (PORT_CONNECTED | PORT_ENABLED) != PORT_CONNECTED | PORT_ENABLED {
        return Err("port not enabled after reset");
    }
    Ok((ps >> 10) & 0xF)
}

/// A control transfer on endpoint 0; `data` is the buffer page for IN data.
/// Returns the length asked for (descriptors say their own length).
pub(crate) fn control(
    c: &mut Controller,
    ring: &mut ProducerRing,
    slot: u32,
    setup: (u8, u8, u16, u16, u16),
    data: u64,
) -> Result<usize, &'static str> {
    let (request_type, request, value, index, length) = setup;
    let packet = request_type as u64
        | (request as u64) << 8
        | (value as u64) << 16
        | (index as u64) << 32
        | (length as u64) << 48;
    let into = request_type & 0x80 != 0;
    let transfer_type = if length == 0 {
        0
    } else if into {
        3
    } else {
        2
    };
    let first = ring.push(Trb { param: packet, status: 8, control: TRB_SETUP << 10 | IDT | transfer_type << 16 });
    let data_at = (length > 0).then(|| {
        ring.push(Trb { param: data, status: length as u32, control: TRB_DATA << 10 | if into { DIR_IN } else { 0 } })
    });
    // The status stage goes the other way from the data (IN when there is none).
    let status_in = length == 0 || !into;
    let at =
        ring.push(Trb { param: 0, status: 0, control: TRB_STATUS << 10 | IOC | if status_in { DIR_IN } else { 0 } });
    c.doorbell(slot, 1);
    // A stall is reported on the TRB that stalled, not on the last one.
    let ours = |p: u64| p == at || p == first || Some(p) == data_at;
    let ev =
        c.wait_event(|ev| ev.kind() == TRB_TRANSFER_DONE && ours(ev.param)).ok_or("no answer to a control transfer")?;
    match ev.code() {
        COMPLETION_SUCCESS | COMPLETION_SHORT if ev.param == at => Ok(length as usize),
        COMPLETION_SUCCESS | COMPLETION_SHORT => {
            // A short data stage: the status stage still follows.
            let _ = c.wait_event(|ev| ev.kind() == TRB_TRANSFER_DONE && ev.param == at);
            Ok(length as usize)
        }
        _ => {
            // The device said no (a stall): the controller halted endpoint
            // 0. Reset it and move its ring past the failed transfer, so
            // the next request works.
            let _ = c.command(Trb { param: 0, status: 0, control: TRB_RESET_ENDPOINT << 10 | 1 << 16 | slot << 24 });
            let _ = c.command(Trb {
                param: ring.enqueue(),
                status: 0,
                control: TRB_SET_DEQUEUE << 10 | 1 << 16 | slot << 24,
            });
            Err("control transfer failed")
        }
    }
}

/// Where a device is plugged in.
#[derive(Clone, Debug)]
struct Place {
    root_port: u32,
    route: u32,
    depth: u32,
    speed: u32,
    /// The high-speed hub (slot, port) whose translator a low- or
    /// full-speed device talks through; (0, 0) when there is none.
    tt: (u32, u32),
    path: alloc::string::String,
}

/// Sets up the device on root port `port`, and everything behind it when
/// it is a hub. Never fails as a whole: problems end up in `error`, so the
/// boot log can say what happened on each port.
pub fn enumerate(c: &mut Controller, port: u32) -> alloc::vec::Vec<Device> {
    let mut out = alloc::vec::Vec::new();
    let path = alloc::format!("{}", port);
    match reset_port(c, port) {
        Ok(speed) => attach(c, Place { root_port: port, route: 0, depth: 0, speed, tt: (0, 0), path }, &mut out),
        Err(e) => {
            let mut d = Device::new(path, port, 0);
            d.error = Some(e);
            out.push(d);
        }
    }
    out
}

impl Device {
    fn new(path: alloc::string::String, root_port: u32, speed: u32) -> Device {
        Device {
            path,
            root_port,
            pages: alloc::vec::Vec::new(),
            speed,
            slot: 0,
            vendor: 0,
            product: 0,
            kind: Kind::Other,
            endpoint: None,
            pointer: None,
            error: None,
            slot_ctx: [0; 3],
            hub: None,
            interfaces: alloc::string::String::new(),
            storage: None,
            storage_how: "",
            audio: false,
            bluetooth: false,
            sound_out: false,
        }
    }
}

fn attach(c: &mut Controller, place: Place, out: &mut alloc::vec::Vec<Device>) {
    let at = out.len();
    out.push(Device::new(place.path.clone(), place.root_port, place.speed));
    if let Err(e) = setup(c, &place, at, out) {
        out[at].error = Some(e);
    }
}

fn setup(c: &mut Controller, place: &Place, at: usize, out: &mut alloc::vec::Vec<Device>) -> Result<(), &'static str> {
    let ev =
        c.command(Trb { param: 0, status: 0, control: TRB_ENABLE_SLOT << 10 }).ok_or("no answer to Enable Slot")?;
    if ev.code() != COMPLETION_SUCCESS {
        return Err("no free device slot");
    }
    let slot = ev.control >> 24;
    out[at].slot = slot;

    // The device's output context, where the controller keeps its state.
    let output = zeroed_page().ok_or("no memory")?;
    out[at].pages.push(output);
    unsafe { (c.dcbaa as *mut u64).add(slot as usize).write_volatile(output) };

    // Input context: control context, slot context, endpoint 0 context.
    let input = zeroed_page().ok_or("no memory")?;
    out[at].pages.push(input);
    let mut ring = ProducerRing::new().ok_or("no memory")?;
    out[at].pages.push(ring.base);
    let cs = c.ctx_size;
    let speed = place.speed;
    let mut packet0: u32 = match speed {
        3 => 64,
        4 | 5 => 512,
        _ => 8,
    };
    let slot_ctx = [place.route | speed << 20, place.root_port << 16, place.tt.0 | place.tt.1 << 8];
    out[at].slot_ctx = slot_ctx;
    let w = |ctx: u64, dword: u64, v: u32| unsafe { ((input + ctx * cs + 4 * dword) as *mut u32).write_volatile(v) };
    w(0, 1, 0b11); // add the slot and endpoint 0
    w(1, 0, slot_ctx[0] | 1 << 27); // route, speed, one context entry
    w(1, 1, slot_ctx[1]); // root hub port
    w(1, 2, slot_ctx[2]); // transaction translator
    w(2, 1, 3 << 1 | 4 << 3 | packet0 << 16); // 3 retries, control endpoint, packet size
    w(2, 2, ring.base as u32 | 1); // dequeue pointer, cycle 1
    w(2, 3, (ring.base >> 32) as u32);
    w(2, 4, 8); // average TRB length

    // A device behind a hub's transaction translator can take longer than
    // the usual second to answer SET_ADDRESS (the WRX80 test, 24 December
    // 2026): wait up to three seconds for this command.
    let ev = c
        .command_patient(Trb { param: input, status: 0, control: TRB_ADDRESS_DEVICE << 10 | slot << 24 }, 3)
        .ok_or("no answer to Address Device (3 s)")?;
    if ev.code() != COMPLETION_SUCCESS {
        return Err("the device took no address");
    }

    let buf = zeroed_page().ok_or("no memory")?;
    out[at].pages.push(buf);
    // A full-speed device may take 8 to 64 bytes per packet on endpoint 0;
    // the first 8 bytes of its descriptor say which, and the controller is
    // told before anything longer is read (Evaluate Context).
    if speed == 1 {
        control(c, &mut ring, slot, (0x80, 6, 0x0100, 0, 8), buf)?;
        let size = unsafe { (buf as *const u8).add(7).read_volatile() } as u32;
        if size != packet0 && matches!(size, 8 | 16 | 32 | 64) {
            packet0 = size;
            w(0, 1, 0b10); // endpoint 0 only
            w(2, 1, 3 << 1 | 4 << 3 | packet0 << 16);
            let ev = c
                .command(Trb { param: input, status: 0, control: TRB_EVALUATE_CONTEXT << 10 | slot << 24 })
                .ok_or("no answer to Evaluate Context")?;
            if ev.code() != COMPLETION_SUCCESS {
                return Err("endpoint 0 packet size not taken");
            }
        }
    }
    let d = &mut out[at];
    // Device descriptor.
    let n = control(c, &mut ring, slot, (0x80, 6, 0x0100, 0, 18), buf)?;
    if n < 12 {
        return Err("short device descriptor");
    }
    let desc = unsafe { core::slice::from_raw_parts(buf as *const u8, 18) };
    d.vendor = u16::from_le_bytes([desc[8], desc[9]]);
    d.product = u16::from_le_bytes([desc[10], desc[11]]);
    let hub = desc[4] == 9;

    // Configuration descriptor: its header first, then the whole thing.
    control(c, &mut ring, slot, (0x80, 6, 0x0200, 0, 9), buf)?;
    let total = unsafe { ((buf + 2) as *const u16).read_unaligned() }.min(PAGE_SIZE as u16);
    let n = control(c, &mut ring, slot, (0x80, 6, 0x0200, 0, total), buf)?;
    let cfg = unsafe { core::slice::from_raw_parts(buf as *const u8, n) };
    let config_value = cfg[5];

    // The HID interfaces (number, subclass, protocol, interrupt IN
    // endpoint): a boot keyboard or mouse is taken first; a HID interface
    // without the boot subclass may still be a mouse (its report
    // descriptor says so, below).
    let mut hids: [(u8, u8, u8, Option<(u8, u16, u8)>); 4] = [(0, 0, 0, None); 4];
    let mut n_hids = 0;
    let mut in_hid = false;
    // Report descriptor lengths from the HID descriptors, per interface.
    let mut hid_lens = [0u16; 4];
    let mut i = 0;
    // The first interrupt IN endpoint of any interface: a hub's status change.
    let mut any_interrupt_in = None;
    // A mass storage interface (class 08, SCSI 06, Bulk-Only 50) and its
    // bulk endpoints (step 526).
    let mut in_storage = false;
    let mut storage: Option<(u8, Option<(u8, u16)>, Option<(u8, u16)>)> = None;
    // Step 1407: a UAS interface (protocol 62), its pipes by pipe id
    // (1 command, 2 status, 3 data in, 4 data out), the last endpoint seen
    // (the pipe usage descriptor follows it) and the most streams.
    let mut in_uas = false;
    let mut uas: Option<(u8, u8, [Option<(u8, u16)>; 4], u8)> = None;
    let mut last_bulk: Option<(u8, u16)> = None;
    // A printer interface (class 07, subclass 01; step 708): number,
    // alternate setting, protocol (1 one-way, 2 bidirectional, 4 IPP over USB).
    let mut printer: Option<(u8, u8, u8)> = None;
    // Step 689: USB Audio interfaces, settings and units.
    let mut audio = crate::usbaudio::Found::default();
    let mut video = crate::usbvideo::Found::default();
    let mut blue = crate::usbblue::Found::default();
    while i + 2 <= cfg.len() && cfg[i] >= 2 {
        let (len, kind) = (cfg[i] as usize, cfg[i + 1]);
        if i + len > cfg.len() {
            break;
        }
        audio.descriptor(&cfg[i..i + len]);
        video.descriptor(&cfg[i..i + len]);
        blue.descriptor(&cfg[i..i + len]);
        if kind == 4 && len >= 9 {
            use core::fmt::Write;
            let _ = write!(d.interfaces, " {:02x}.{:02x}.{:02x}", cfg[i + 5], cfg[i + 6], cfg[i + 7]);
        }
        match kind {
            4 if len >= 9 => {
                // Alternate settings other than 0 are not used.
                in_hid = cfg[i + 5] == 3 && cfg[i + 3] == 0 && n_hids < hids.len();
                in_storage = cfg[i + 5] == 8 && cfg[i + 6] == 6 && cfg[i + 7] == 0x50 && cfg[i + 3] == 0;
                in_uas = cfg[i + 5] == 8 && cfg[i + 6] == 6 && cfg[i + 7] == 0x62 && uas.is_none();
                if in_uas {
                    uas = Some((cfg[i + 2], cfg[i + 3], [None; 4], 0));
                }
                if cfg[i + 5] == 7 && cfg[i + 6] == 1 {
                    // Prefer the bidirectional interface (protocol 2) for PCL.
                    if printer.is_none_or(|p| p.2 != 2) {
                        printer = Some((cfg[i + 2], cfg[i + 3], cfg[i + 7]));
                    }
                }
                if in_storage && storage.is_none() {
                    storage = Some((cfg[i + 2], None, None));
                }
                if in_hid {
                    hids[n_hids] = (cfg[i + 2], cfg[i + 6], cfg[i + 7], None);
                    n_hids += 1;
                }
            }
            0x21 if len >= 9 && in_hid => hid_lens[n_hids - 1] = u16::from_le_bytes([cfg[i + 7], cfg[i + 8]]),
            5 if len >= 7 && in_uas && cfg[i + 3] & 3 == 2 => {
                let size = u16::from_le_bytes([cfg[i + 4], cfg[i + 5]]) & 0x7FF;
                last_bulk = Some((cfg[i + 2], size));
            }
            // The SuperSpeed endpoint companion: MaxStreams of a bulk pipe.
            0x30 if len >= 4 && in_uas => {
                if let Some(u) = uas.as_mut() {
                    u.3 = u.3.max(cfg[i + 3] & 0x1F);
                }
            }
            // The UAS pipe usage descriptor names the endpoint before it.
            0x24 if len >= 4 && in_uas => {
                if let (Some(u), 1..=4) = (uas.as_mut(), cfg[i + 2]) {
                    u.2[cfg[i + 2] as usize - 1] = last_bulk;
                }
            }
            5 if len >= 7 && in_storage && cfg[i + 3] & 3 == 2 => {
                let address = cfg[i + 2];
                let size = u16::from_le_bytes([cfg[i + 4], cfg[i + 5]]) & 0x7FF;
                if let Some(s) = storage.as_mut() {
                    if address & 0x80 != 0 {
                        s.1.get_or_insert((address, size));
                    } else {
                        s.2.get_or_insert((address, size));
                    }
                }
            }
            5 if len >= 7 => {
                let address = cfg[i + 2];
                if address & 0x80 != 0 && cfg[i + 3] & 3 == 3 {
                    let size = u16::from_le_bytes([cfg[i + 4], cfg[i + 5]]) & 0x7FF;
                    let ep = Some((address, size, cfg[i + 6]));
                    if in_hid && hids[n_hids - 1].3.is_none() {
                        hids[n_hids - 1].3 = ep;
                    }
                    if any_interrupt_in.is_none() {
                        any_interrupt_in = ep;
                    }
                }
            }
            _ => {}
        }
        i += len;
    }
    let hids = &hids[..n_hids];
    let boot = hids.iter().find(|h| h.1 == 1 && matches!(h.2, 1 | 2) && h.3.is_some());
    let interface = boot.or_else(|| hids.iter().find(|h| h.3.is_some())).copied();
    let hid_len = interface.and_then(|f| hids.iter().position(|h| h.0 == f.0)).map(|k| hid_lens[k]);
    if let Some((_, sub, proto, ep)) = interface {
        d.kind = match (sub, proto) {
            (1, 1) => Kind::Keyboard,
            (1, 2) => Kind::Mouse,
            _ => Kind::Other,
        };
        d.endpoint = ep;
    }

    control(c, &mut ring, slot, (0x00, 9, config_value as u16, 0, 0), buf)?;
    if hub {
        d.kind = Kind::Hub(0);
        d.endpoint = None;
        walk_hub(c, &mut ring, place, at, out, input, buf)?;
        // Its status change endpoint tells later which ports changed.
        if let Kind::Hub(ports) = out[at].kind {
            out[at].endpoint = any_interrupt_in;
            out[at].hub = Some(HubState { ring, buf, place: place.clone(), ports });
        }
        return Ok(());
    }
    if interface.is_none() && blue.is_adapter() {
        let vendor = (d.vendor as u32) << 16 | d.product as u32;
        let (slot_ctx, speed, path) = (d.slot_ctx, d.speed, d.path.clone());
        match crate::usbblue::keep(c, slot, slot_ctx, speed, &blue, ring, &path, vendor, buf) {
            Ok(()) => out[at].bluetooth = true,
            Err(e) => crate::kprintln!("  USB port {}: Bluetooth not started: {}", path, e),
        }
        return Ok(());
    }
    if let Some((iface, alt, proto)) = printer.filter(|_| interface.is_none()) {
        // GET_DEVICE_ID (USB printer class 1.1, 4.2.1): two bytes of length
        // (big-endian, counting themselves), then the IEEE 1284 Device ID.
        unsafe { (buf as *mut u8).write_bytes(0, 1024) };
        let wanted = (0xA1, 0, 0, (iface as u16) << 8 | alt as u16, 1023);
        let id = match control(c, &mut ring, slot, wanted, buf) {
            Ok(n) if n > 2 => {
                let raw = unsafe { core::slice::from_raw_parts(buf as *const u8, n.min(1023)) };
                let len = (u16::from_be_bytes([raw[0], raw[1]]) as usize).clamp(2, raw.len());
                alloc::string::String::from_utf8_lossy(&raw[2..len]).into_owned()
            }
            _ => alloc::string::String::new(),
        };
        printer_found(&d, proto, &id);
        return Ok(());
    }
    if interface.is_none() && !audio.alts.is_empty() && !audio.plays() {
        // A webcam's or a headset's microphone only (the WRX80 test on
        // 24 December 2026: the webcam 1d6c:a586 was taken for the board's
        // sound and hid it). Sonic Catcher records from it (step 889).
        crate::kprintln!("  USB port {}: a microphone only (USB Audio Class), not a sound card", d.path);
        let vendor = (d.vendor as u32) << 16 | d.product as u32;
        let ring: crate::usbvideo::Ring0 = alloc::sync::Arc::new(crate::sync::SpinLock::new(ring));
        if video.is_camera() {
            let ring = ring.clone();
            crate::usbvideo::keep(c.id, slot, d.slot_ctx, d.speed, video, ring, &d.path, vendor, buf);
        }
        crate::usbaudio::keep_mic(c.id, slot, d.slot_ctx, d.speed, audio, ring, &d.path, vendor, buf);
        return Ok(());
    }
    // A sound card with a HID interface for its volume buttons (the WRX80's
    // board sound 26ce:0a05: USB Audio 2.0 plus HID 03.00.00, the owner's
    // S-178 test on 25 December 2026) is a sound card first; only a boot
    // keyboard or mouse wins over it.
    let sound_first = audio.plays() && boot.is_none();
    if (interface.is_none() || sound_first) && !audio.alts.is_empty() {
        d.sound_out = true;
        d.kind = Kind::Other;
        d.endpoint = None;
        // Step 689: USB sound. The board's sound on ASRock TRX40/WRX80.
        let vendor = (d.vendor as u32) << 16 | d.product as u32;
        let (slot_ctx, speed, path) = (d.slot_ctx, d.speed, d.path.clone());
        match crate::usbaudio::start(c, &mut ring, slot, slot_ctx, speed, &audio, &path, vendor, buf) {
            Ok(said) => {
                crate::kprintln!("  USB port {}: {}", path, said);
                out[at].audio = true;
                // Step 1389: SOUND OUT moves it to another setting later.
                let ring = alloc::sync::Arc::new(crate::sync::SpinLock::new(ring));
                crate::usbaudio::keep(c.id, slot, slot_ctx, speed, audio, ring, &path, vendor, buf);
            }
            Err(e) => {
                crate::kprintln!("  USB port {}: USB sound not started: {}", path, e);
                crate::usbaudio::trouble(&path, e);
            }
        }
        return Ok(());
    }
    if interface.is_none() && video.is_camera() {
        // A camera without a microphone (step 738).
        let vendor = (d.vendor as u32) << 16 | d.product as u32;
        let ring = alloc::sync::Arc::new(crate::sync::SpinLock::new(ring));
        crate::usbvideo::keep(c.id, slot, d.slot_ctx, d.speed, video, ring, &d.path, vendor, buf);
        return Ok(());
    }
    let uas = match uas {
        Some((iface, alt, [Some(command), Some(status), Some(data_in), Some(data_out)], streams)) => {
            Some(UasEps { iface, alt, command, status, data_in, data_out, streams })
        }
        _ => None,
    };
    let bot = storage.and_then(|s| Some((s.0, s.1?, s.2?)));
    if interface.is_none() && (bot.is_some() || uas.is_some()) {
        let (iface, bulk_in, bulk_out) = bot.unwrap_or((0, (0, 0), (0, 0)));
        d.kind = Kind::Storage;
        d.storage = Some(StorageEps {
            iface,
            bulk_in,
            bulk_out,
            bot: bot.is_some(),
            uas,
            ring,
            slot_ctx: d.slot_ctx,
            speed: d.speed,
        });
        return Ok(());
    }
    let Some((iface, ..)) = interface else { return Ok(()) };
    if d.kind != Kind::Keyboard {
        // A mouse (or a HID device that may be one): its report descriptor
        // says where its buttons and movement are. If it has X and Y, the
        // device stays in its own report protocol (wheel, 16-bit movement,
        // tablets); otherwise a boot mouse is switched to the boot protocol.
        // The buffer still holds the configuration: clear it, so a short
        // answer is followed by zeros (which the parser skips).
        unsafe { (buf as *mut u8).write_bytes(0, 1024) };
        let want = hid_len.filter(|&l| l > 0).unwrap_or(1024).min(1024);
        let n = control(c, &mut ring, slot, (0x81, 6, 0x2200, iface as u16, want), buf).unwrap_or(0);
        let desc = unsafe { core::slice::from_raw_parts(buf as *const u8, n.min(1024)) };
        d.pointer = crate::hid::parse_pointer(desc);
        if d.pointer.is_some() {
            d.kind = Kind::Mouse;
            // SET_PROTOCOL(report); a device that has only one protocol may
            // refuse it, which is fine.
            let _ = control(c, &mut ring, slot, (0x21, 0x0B, 1, iface as u16, 0), buf);
            let _ = control(c, &mut ring, slot, (0x21, 0x0A, 0, iface as u16, 0), buf);
            return Ok(());
        }
    }
    if matches!(d.kind, Kind::Keyboard | Kind::Mouse) {
        // SET_PROTOCOL(boot); SET_IDLE(0) so a keyboard reports only changes.
        // A device that stalls either is still read: many are in the boot
        // layout already.
        if control(c, &mut ring, slot, (0x21, 0x0B, 0, iface as u16, 0), buf).is_err() {
            crate::kprintln!("  USB port {}: SET_PROTOCOL(boot) refused; reading it anyway", d.path);
        }
        if d.kind == Kind::Keyboard {
            let _ = control(c, &mut ring, slot, (0x21, 0x0A, 0, iface as u16, 0), buf);
        }
    }
    Ok(())
}

// Hub class requests and port features (USB 2.0 chapter 11).
const PORT_POWER: u16 = 8;
const PORT_RESET_FEATURE: u16 = 4;
const C_PORT_CONNECTION: u16 = 16;
const C_PORT_RESET: u16 = 20;

/// A hub port's status and change bits.
fn hub_port_status(
    c: &mut Controller,
    ring: &mut ProducerRing,
    slot: u32,
    port: u16,
    buf: u64,
) -> Result<(u16, u16), &'static str> {
    control(c, ring, slot, (0xA3, 0, 0, port, 4), buf)?;
    let v = unsafe { (buf as *const u32).read_volatile() };
    Ok((v as u16, (v >> 16) as u16))
}

/// Tells the controller the device is a hub, then powers its ports and
/// sets up what is plugged into each, one port at a time (a new device
/// answers on address 0 until it has its own).
fn walk_hub(
    c: &mut Controller,
    ring: &mut ProducerRing,
    place: &Place,
    at: usize,
    out: &mut alloc::vec::Vec<Device>,
    input: u64,
    buf: u64,
) -> Result<(), &'static str> {
    let slot = out[at].slot;
    let superspeed = place.speed >= 4;
    if superspeed {
        // A USB 3 hub has its own descriptor type (0x2A) and must be told
        // how deep it sits in the tree (SET_HUB_DEPTH) before it is used.
        control(c, ring, slot, (0xA0, 6, 0x2A00, 0, 12), buf)?;
    } else {
        control(c, ring, slot, (0xA0, 6, 0x2900, 0, 9), buf)?;
    }
    let desc = unsafe { core::slice::from_raw_parts(buf as *const u8, 12) };
    let ports = desc[2].min(15);
    let think = if superspeed { 0 } else { (u16::from_le_bytes([desc[3], desc[4]]) >> 5 & 3) as u32 };
    let power_good_ms = desc[5] as u64 * 2;
    if superspeed {
        control(c, ring, slot, (0x20, 12, place.depth as u16, 0, 0), buf)?;
    }
    out[at].kind = Kind::Hub(ports);

    // Slot context: a hub, its port count and (high speed) TT think time.
    let cs = c.ctx_size;
    let mut ctx = out[at].slot_ctx;
    ctx[0] |= 1 << 26;
    ctx[1] |= (ports as u32) << 24;
    if place.speed == 3 {
        ctx[2] |= think << 16;
    }
    out[at].slot_ctx = ctx;
    unsafe {
        (input as *mut u8).write_bytes(0, PAGE_SIZE as usize);
        let w = |ctx: u64, dword: u64, v: u32| ((input + ctx * cs + 4 * dword) as *mut u32).write_volatile(v);
        w(0, 1, 1); // the slot only
        w(1, 0, ctx[0] | 1 << 27);
        w(1, 1, ctx[1]);
        w(1, 2, ctx[2]);
    }
    let ev = c
        .command(Trb { param: input, status: 0, control: TRB_CONFIGURE_ENDPOINT << 10 | slot << 24 })
        .ok_or("no answer to Configure Endpoint")?;
    if ev.code() != COMPLETION_SUCCESS {
        return Err("the controller did not take the hub");
    }
    if place.depth >= 4 {
        return Err("hubs nested too deep");
    }

    for port in 1..=ports as u16 {
        control(c, ring, slot, (0x23, 3, PORT_POWER, port, 0), buf)?;
    }
    // Power good, then time for devices to connect (debounce).
    crate::arch::delay_us((power_good_ms + 100) * 1000);

    for port in 1..=ports as u16 {
        let (status, _) = hub_port_status(c, ring, slot, port, buf)?;
        if status & 1 == 0 {
            continue;
        }
        attach_behind(c, ring, slot, place, port, buf, out);
    }
    Ok(())
}

/// Resets hub port `port` and sets up the device on it (and behind it).
fn attach_behind(
    c: &mut Controller,
    ring: &mut ProducerRing,
    slot: u32,
    place: &Place,
    port: u16,
    buf: u64,
    out: &mut alloc::vec::Vec<Device>,
) {
    let path = alloc::format!("{}.{}", place.path, port);
    let speed = match reset_hub_port(c, ring, slot, port, buf, place.speed >= 4) {
        Ok(speed) => speed,
        Err(e) => {
            let mut d = Device::new(path, place.root_port, 0);
            d.error = Some(e);
            out.push(d);
            return;
        }
    };
    // Low and full speed behind a high-speed hub go through its translator.
    let tt = if place.speed == 3 && speed <= 2 { (slot, port as u32) } else { place.tt };
    let child = Place {
        root_port: place.root_port,
        route: place.route | (port as u32) << (4 * place.depth),
        depth: place.depth + 1,
        speed,
        tt,
        path,
    };
    attach(c, child, out);
}

/// Resets one hub port; returns the xHCI speed of the device on it.
fn reset_hub_port(
    c: &mut Controller,
    ring: &mut ProducerRing,
    slot: u32,
    port: u16,
    buf: u64,
    superspeed: bool,
) -> Result<u32, &'static str> {
    control(c, ring, slot, (0x23, 3, PORT_RESET_FEATURE, port, 0), buf)?;
    let mut done = false;
    for _ in 0..50 {
        crate::arch::delay_us(10_000);
        let (_, change) = hub_port_status(c, ring, slot, port, buf)?;
        if change & 1 << 4 != 0 {
            done = true;
            break;
        }
    }
    if !done && superspeed {
        // A USB 3 port that stayed in training needs a warm reset
        // (BH_PORT_RESET, feature 28; its change bit is 5, feature 29).
        control(c, ring, slot, (0x23, 3, 28, port, 0), buf)?;
        for _ in 0..50 {
            crate::arch::delay_us(10_000);
            let (_, change) = hub_port_status(c, ring, slot, port, buf)?;
            if change & 1 << 5 != 0 {
                done = true;
                break;
            }
        }
        let _ = control(c, ring, slot, (0x23, 1, 29, port, 0), buf);
    }
    if !done {
        return Err("hub port reset did not finish");
    }
    control(c, ring, slot, (0x23, 1, C_PORT_RESET, port, 0), buf)?;
    control(c, ring, slot, (0x23, 1, C_PORT_CONNECTION, port, 0), buf)?;
    crate::arch::delay_us(10_000);
    let (status, _) = hub_port_status(c, ring, slot, port, buf)?;
    if status & 0b11 != 0b11 {
        return Err("hub port not enabled after reset");
    }
    if superspeed {
        return Ok(4);
    }
    Ok(if status & 1 << 9 != 0 {
        2 // low speed
    } else if status & 1 << 10 != 0 {
        3 // high speed
    } else {
        1 // full speed
    })
}

// ---- Reading boot reports (keyboards and mice) ----

use crate::sync::SpinLock;
use core::sync::atomic::{AtomicU64, Ordering};

const TRB_NORMAL: u32 = 1;
pub(crate) const TRB_CONFIGURE_ENDPOINT: u32 = 12;
/// Interrupt on a short packet: a report shorter than the buffer.
const ISP: u32 = 1 << 2;
/// Transfers kept queued on each endpoint.
const QUEUED: usize = 8;

/// Keys pressed and mouse reports read, for the boot log and tests.
pub static KEYS: AtomicU64 = AtomicU64::new(0);
pub static MOUSE_REPORTS: AtomicU64 = AtomicU64::new(0);
/// Reports that failed (and were tried again after an endpoint reset).
pub static REPORT_ERRORS: AtomicU64 = AtomicU64::new(0);

struct Reader {
    /// The controller it is on.
    ctl: usize,
    slot: u32,
    /// Its transfer ring, input context and report buffers.
    pages: [u64; 3],
    dci: u32,
    kind: Kind,
    ring: ProducerRing,
    size: u16,
    previous: [u8; 8],
    /// A mouse in report protocol: its layout (None: the boot layout).
    pointer: Option<crate::hid::Pointer>,
}

// The rings belong to the driver; access goes through the lock.
unsafe impl Send for Reader {}

static READERS: SpinLock<alloc::vec::Vec<Reader>> = SpinLock::new(alloc::vec::Vec::new());

/// The xHCI interval for an interrupt endpoint (2^n x 125 us).
pub(crate) fn interval(speed: u32, b_interval: u8) -> u32 {
    let b = b_interval.max(1) as u32;
    match speed {
        3..=5 => (b - 1).min(15),
        // Full and low speed count in 1 ms frames: 8 x 125 us each.
        _ => (31 - (b * 8).leading_zeros()).clamp(3, 10),
    }
}

/// Starts reading reports from every boot keyboard and mouse: adds the
/// interrupt IN endpoint to the device's slot (Configure Endpoint) and
/// keeps transfers queued on it.
pub fn start_reports(c: &mut Controller, devices: &[Device]) -> usize {
    let mut started = 0;
    let read = |k: Kind| matches!(k, Kind::Keyboard | Kind::Mouse) || matches!(k, Kind::Hub(n) if n > 0);
    for d in devices.iter().filter(|d| d.error.is_none() && read(d.kind)) {
        let Some((address, size, b_interval)) = d.endpoint else { continue };
        match configure(c, d, address, size, b_interval) {
            Ok(r) => {
                READERS.lock().push(r);
                started += 1;
            }
            Err(e) => crate::kprintln!("  USB port {}: reports not started: {}", d.path, e),
        }
    }
    started
}

fn configure(c: &mut Controller, d: &Device, address: u8, size: u16, b_interval: u8) -> Result<Reader, &'static str> {
    let dci = (address & 0xF) as u32 * 2 + 1;
    let ring = ProducerRing::new().ok_or("no memory")?;
    let input = zeroed_page().ok_or("no memory")?;
    let cs = c.ctx_size;
    let size = size.clamp(1, 64);
    unsafe {
        let w = |ctx: u64, dword: u64, v: u32| ((input + ctx * cs + 4 * dword) as *mut u32).write_volatile(v);
        w(0, 1, 1 | 1 << dci); // the slot and the new endpoint
        w(1, 0, d.slot_ctx[0] | dci << 27);
        w(1, 1, d.slot_ctx[1]);
        w(1, 2, d.slot_ctx[2]);
        let ep = 1 + dci as u64;
        w(ep, 0, interval(d.speed, b_interval) << 16);
        w(ep, 1, 3 << 1 | 7 << 3 | (size as u32) << 16); // 3 retries, interrupt IN
        w(ep, 2, ring.base as u32 | 1);
        w(ep, 3, (ring.base >> 32) as u32);
        w(ep, 4, size as u32 | (size as u32) << 16); // average TRB length, max ESIT payload
    }
    let done = c.command(Trb { param: input, status: 0, control: TRB_CONFIGURE_ENDPOINT << 10 | d.slot << 24 });
    // Report buffers: 64 bytes each in one page.
    let buffers = zeroed_page();
    let failed = match (done, buffers) {
        (None, _) => Some("no answer to Configure Endpoint"),
        (Some(ev), _) if ev.code() != COMPLETION_SUCCESS => Some("Configure Endpoint failed"),
        (_, None) => Some("no memory"),
        _ => None,
    };
    if let Some(e) = failed {
        // Nothing was started: give the memory back.
        [Some(ring.base), Some(input), buffers].into_iter().flatten().for_each(frame::free);
        return Err(e);
    }
    let buffers = buffers.unwrap_or_default();
    let pages = [ring.base, input, buffers];
    let mut r =
        Reader { ctl: c.id, slot: d.slot, pages, dci, kind: d.kind, ring, size, previous: [0; 8], pointer: d.pointer };
    for i in 0..QUEUED as u64 {
        r.queue(buffers + 64 * i);
    }
    c.doorbell(d.slot, dci);
    Ok(r)
}

impl Reader {
    fn queue(&mut self, buffer: u64) {
        self.ring.push(Trb { param: buffer, status: self.size as u32, control: TRB_NORMAL << 10 | IOC | ISP });
    }

    fn report(&mut self, data: &[u8]) {
        match self.kind {
            Kind::Keyboard if data.len() >= 8 => self.keyboard(data),
            Kind::Mouse => match &self.pointer {
                Some(p) => {
                    let Some(r) = p.decode(data) else { return };
                    MOUSE_REPORTS.fetch_add(1, Ordering::Relaxed);
                    if p.absolute {
                        let range = (p.max.0.max(p.max.1) + 1).max(1) as u64;
                        crate::pointer::absolute(Some(r.x.max(0) as u64), Some(r.y.max(0) as u64), r.buttons, range);
                    } else {
                        crate::pointer::moved(r.x, r.y, r.buttons);
                    }
                    if r.wheel != 0 {
                        crate::pointer::wheel(r.wheel);
                    }
                }
                None if data.len() >= 3 => {
                    MOUSE_REPORTS.fetch_add(1, Ordering::Relaxed);
                    crate::pointer::moved(data[1] as i8 as i64, data[2] as i8 as i64, (data[0] & 7) as u64);
                }
                None => {}
            },
            _ => {}
        }
    }

    /// A boot keyboard report: modifier bits, a reserved byte, then up to
    /// six keys held down. Keys are compared with the previous report.
    fn keyboard(&mut self, data: &[u8]) {
        const MODIFIERS: [u16; 8] = [29, 42, 56, 125, 97, 54, 100, 126];
        let (old, new) = (self.previous, [data[0], data[1], data[2], data[3], data[4], data[5], data[6], data[7]]);
        // Phantom state (every slot 1): too many keys at once; ignore it.
        if new[2..].iter().all(|&k| k == 1) {
            return;
        }
        for (bit, &code) in MODIFIERS.iter().enumerate() {
            let (was, is) = (old[0] >> bit & 1 != 0, new[0] >> bit & 1 != 0);
            if was != is {
                self.key(code, is);
            }
        }
        for &u in old[2..].iter().filter(|&&u| u > 3 && !new[2..].contains(&u)) {
            if let Some(code) = hid_to_key(u) {
                self.key(code, false);
            }
        }
        for &u in new[2..].iter().filter(|&&u| u > 3 && !old[2..].contains(&u)) {
            if let Some(code) = hid_to_key(u) {
                KEYS.fetch_add(1, Ordering::Relaxed);
                self.key(code, true);
            }
        }
        self.previous = new;
    }

    /// One key event through neo-keys, as the other keyboard drivers do.
    fn key(&mut self, code: u16, down: bool) {
        crate::reset::key(code, down);
        // The user's settings for keys, the repeat and the translation.
        crate::keys::event(code, down);
    }
}

/// HID keyboard usage to the key codes neo-keys reads (the PC set that
/// Linux also uses).
fn hid_to_key(u: u8) -> Option<u16> {
    const LETTERS: [u16; 26] =
        [30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45, 21, 44];
    Some(match u {
        0x04..=0x1D => LETTERS[(u - 0x04) as usize],
        0x1E..=0x27 => (u - 0x1E) as u16 + 2,
        0x28 => 28,
        0x29 => 1,
        0x2A => 14,
        0x2B => 15,
        0x2C => 57,
        0x2D => 12,
        0x2E => 13,
        0x2F => 26,
        0x30 => 27,
        0x31 | 0x32 => 43,
        0x33 => 39,
        0x34 => 40,
        0x35 => 41,
        0x36 => 51,
        0x37 => 52,
        0x38 => 53,
        0x39 => 58,
        0x3A..=0x43 => (u - 0x3A) as u16 + 59,
        0x44 => 87,
        0x45 => 88,
        0x4A => 102,
        0x4B => 104,
        0x4C => 111,
        0x4D => 107,
        0x4E => 109,
        0x4F => 106,
        0x50 => 105,
        0x51 => 108,
        0x52 => 103,
        // The Menu (Application) key, step 613.
        0x65 => 127,
        // The numeric keypad (Num Lock is neo-keys' business).
        0x54 => 98,
        0x55 => 55,
        0x56 => 74,
        0x57 => 78,
        0x58 => 96,
        0x59..=0x5B => (u - 0x59) as u16 + 79,
        0x5C..=0x5E => (u - 0x5C) as u16 + 75,
        0x5F..=0x61 => (u - 0x5F) as u16 + 71,
        0x62 => 82,
        0x63 => 83,
        0x64 => 86,
        _ => return None,
    })
}

/// Handles finished transfers: hands each report on and queues its buffer
/// again. Called by the USB thread a hundred times a second.
pub fn poll() -> usize {
    (0..crate::xhci::count()).map(poll_one).sum()
}

/// Transfers found finished when the USB thread woke by its timer and not
/// by an interrupt: a controller whose interrupts get lost (seen as a
/// mouse that freezes until a key is pressed). `USB` shows the count.
pub static FOUND_WITHOUT_INTERRUPT: AtomicU64 = AtomicU64::new(0);

/// Handles one controller's events; returns how many there were.
fn poll_one(id: usize) -> usize {
    let mut seen = 0;
    let mut changed = alloc::vec::Vec::new();
    // Hubs that reported changed ports: (slot, bitmap).
    let mut hubs = alloc::vec::Vec::new();
    crate::xhci::with_id(id, |c| {
        let mut readers = READERS.lock();
        let mut rang = alloc::vec::Vec::new();
        // Events set aside while a command waited come first.
        let mut stashed = c.take_stash().into_iter();
        while let Some(ev) = stashed.next().or_else(|| c.next_event()) {
            seen += 1;
            if ev.kind() == TRB_PORT_CHANGE {
                let port = (ev.param >> 24) as u32 & 0xFF;
                if !changed.contains(&port) {
                    changed.push(port);
                }
                continue;
            }
            if ev.kind() != TRB_TRANSFER_DONE {
                continue;
            }
            let (slot, dci) = (ev.control >> 24, (ev.control >> 16) & 0x1F);
            if crate::usbblue::event(id, slot, dci, &ev)
                || crate::usbvideo::event(id, slot, dci, &ev)
                || crate::usbaudio::event(id, slot, dci, &ev)
            {
                continue;
            }
            let Some(r) = readers.iter_mut().find(|r| r.ctl == id && r.slot == slot && r.dci == dci) else { continue };
            // The finished TRB holds its buffer; the event, what was not filled.
            let trb = unsafe { (ev.param as *const Trb).read_volatile() };
            let got = (r.size as usize).saturating_sub((ev.status & 0xFF_FFFF) as usize);
            if matches!(ev.code(), COMPLETION_SUCCESS | COMPLETION_SHORT) {
                let data = unsafe { core::slice::from_raw_parts(trb.param as *const u8, got) };
                if let Kind::Hub(_) = r.kind {
                    // Bit n: port n changed (bit 0 is the hub itself).
                    let bits = data.iter().take(2).enumerate().fold(0u16, |m, (i, &b)| m | (b as u16) << (8 * i));
                    if bits & !1 != 0 && !hubs.iter().any(|h: &(u32, u16)| h.0 == slot && h.1 == bits) {
                        hubs.push((slot, bits));
                    }
                } else {
                    r.report(data);
                }
            } else if matches!(ev.code(), 3 | 4 | 6) {
                // Babble, a transaction error or a stall halted the
                // endpoint: reset it and try the same transfer again
                // (otherwise the mouse or keyboard would go quiet for good).
                REPORT_ERRORS.fetch_add(1, Ordering::Relaxed);
                let reset = TRB_RESET_ENDPOINT << 10 | dci << 16 | slot << 24;
                let _ = c.command(Trb { param: 0, status: 0, control: reset });
                let again = ev.param | (trb.control & 1) as u64;
                let _ =
                    c.command(Trb { param: again, status: 0, control: TRB_SET_DEQUEUE << 10 | dci << 16 | slot << 24 });
                rang.push((slot, dci));
                continue;
            }
            r.queue(trb.param);
            rang.push((slot, dci));
        }
        for (slot, dci) in rang {
            c.doorbell(slot, dci);
        }
        crate::usbaudio::switch_if_asked(c);
        crate::usbaudio::feed(c);
        crate::usbaudio::record_if_asked(c);
        crate::usbvideo::work(c);
        crate::usbblue::work(c);
        c.interrupt_done();
    });
    if changed.is_empty() && hubs.is_empty() {
        return seen;
    }
    // Setting a device up takes a while (port reset, descriptors): the
    // controller is taken out of its lock meanwhile, so interrupts and the
    // other threads carry on. Only this thread uses it after boot.
    if let Some(mut c) = crate::xhci::take(id) {
        for port in changed {
            port_changed(&mut c, port);
        }
        for (slot, bits) in hubs {
            hub_changed(&mut c, slot, bits);
        }
        crate::xhci::put(c);
    }
    seen
}

// ---- Devices that come and go (hot-plug, on root ports and behind hubs) ----

/// A device that was set up: where it is, its slot, its memory.
struct Owned {
    ctl: usize,
    root_port: u32,
    path: alloc::string::String,
    /// Its line for the USB listing.
    line: alloc::string::String,
    slot: u32,
    pages: alloc::vec::Vec<u64>,
}

static OWNED: SpinLock<alloc::vec::Vec<Owned>> = SpinLock::new(alloc::vec::Vec::new());

/// Hubs being watched, by slot.
struct Hub {
    ctl: usize,
    slot: u32,
    state: HubState,
}

// A hub's ring belongs to the driver; access goes through the lock.
unsafe impl Send for Hub {}

static HUBS: SpinLock<alloc::vec::Vec<Hub>> = SpinLock::new(alloc::vec::Vec::new());

/// True if `path` is `at` or behind it ("3.2" is behind "3").
fn behind(path: &str, at: &str) -> bool {
    path == at || path.strip_prefix(at).is_some_and(|rest| rest.starts_with('.'))
}

/// Devices plugged in and pulled out since boot, for the log and tests.
pub static PLUGGED: AtomicU64 = AtomicU64::new(0);
pub static UNPLUGGED: AtomicU64 = AtomicU64::new(0);

/// Notes the devices that were set up (or tried), so they can be
/// forgotten when their port empties.
pub fn remember(ctl: usize, devices: &mut [Device]) {
    let mut owned = OWNED.lock();
    let mut hubs = HUBS.lock();
    for d in devices {
        owned.push(Owned {
            ctl,
            root_port: d.root_port,
            path: d.path.clone(),
            line: {
                if d.is_audio() {
                    AUDIO_SEEN
                        .store(u32::from(d.vendor) << 16 | u32::from(d.product), core::sync::atomic::Ordering::Relaxed);
                }
                d.describe()
            },
            slot: d.slot,
            pages: core::mem::take(&mut d.pages),
        });
        if let Some(state) = d.hub.take() {
            hubs.push(Hub { ctl, slot: d.slot, state });
        }
    }
}

/// A root port's status changed: sets up what was plugged in, forgets
/// what was pulled out. Repeated changes on one port are harmless.
fn port_changed(c: &mut Controller, port: u32) {
    let ps = c.port_status(port);
    c.port_write(port, (ps & PORT_KEEP) | (ps & PORT_CHANGES));
    let known = OWNED.lock().iter().any(|d| d.ctl == c.id && d.root_port == port);
    let connected = ps & PORT_CONNECTED != 0;
    if connected && !known {
        // Let the contacts settle (USB asks for 100 ms), then set it up.
        crate::sched::sleep(10);
        if c.port_status(port) & PORT_CONNECTED == 0 {
            return;
        }
        let mut devices = enumerate(c, port);
        for d in &devices {
            crate::kprintln!("Plugged in: {}", d.describe());
        }
        start_reports(c, &devices);
        crate::usbstore::attach(c, &mut devices);
        remember(c.id, &mut devices);
        PLUGGED.fetch_add(1, Ordering::Relaxed);
    } else if !connected && known {
        forget(c, &alloc::format!("{}", port));
    }
}

// Hub port change bits (wPortChange) and the features that clear them.
const HUB_CHANGES: [(u16, u16); 5] = [(1 << 0, 16), (1 << 1, 17), (1 << 2, 18), (1 << 3, 19), (1 << 4, 20)];

/// Hub `slot` reported changed ports (bitmap `bits`): clears each port's
/// change bits, then sets up what was plugged in and forgets what was
/// pulled out, as on a root port.
fn hub_changed(c: &mut Controller, slot: u32, bits: u16) {
    // Out of the list while it is used: a hub plugged into it is added there.
    let Some(mut hub) = ({
        let mut hubs = HUBS.lock();
        hubs.iter().position(|h| h.ctl == c.id && h.slot == slot).map(|i| hubs.swap_remove(i))
    }) else {
        return; // pulled out meanwhile
    };
    let s = &mut hub.state;
    for port in (1..=s.ports as u16).filter(|p| bits >> p & 1 != 0) {
        let Ok((status, change)) = hub_port_status(c, &mut s.ring, slot, port, s.buf) else { continue };
        for (bit, feature) in HUB_CHANGES {
            if change & bit != 0 {
                let _ = control(c, &mut s.ring, slot, (0x23, 1, feature, port, 0), s.buf);
            }
        }
        let path = alloc::format!("{}.{}", s.place.path, port);
        let known = OWNED.lock().iter().any(|d| d.ctl == c.id && d.path == path);
        // Pulled out, or pulled out and plugged in again before we looked.
        if known && (status & 1 == 0 || change & 1 != 0) {
            forget(c, &path);
        }
        if status & 1 == 0 || (known && change & 1 == 0) {
            continue;
        }
        crate::sched::sleep(10); // let the contacts settle
        match hub_port_status(c, &mut s.ring, slot, port, s.buf) {
            Ok((now, _)) if now & 1 != 0 => {}
            _ => continue,
        }
        let mut devices = alloc::vec::Vec::new();
        attach_behind(c, &mut s.ring, slot, &s.place, port, s.buf, &mut devices);
        for d in &devices {
            crate::kprintln!("Plugged in: {}", d.describe());
        }
        start_reports(c, &devices);
        crate::usbstore::attach(c, &mut devices);
        remember(c.id, &mut devices);
        PLUGGED.fetch_add(1, Ordering::Relaxed);
    }
    HUBS.lock().push(hub);
}

/// Everything at `path` (a root port "3" or a hub port "3.2") and behind
/// it is gone: stops reading it, frees its slots (Disable Slot, the
/// farthest first) and gives its memory back.
fn forget(c: &mut Controller, path: &str) {
    let mut gone: alloc::vec::Vec<Owned> = {
        let mut owned = OWNED.lock();
        let (gone, kept) =
            core::mem::take(&mut *owned).into_iter().partition(|d| d.ctl == c.id && behind(&d.path, path));
        *owned = kept;
        gone
    };
    gone.sort_by_key(|d| core::cmp::Reverse(d.path.len()));
    HUBS.lock().retain(|h| !(h.ctl == c.id && gone.iter().any(|d| d.slot == h.slot)));
    let mut readers = alloc::vec::Vec::new();
    {
        let mut all = READERS.lock();
        let mut i = 0;
        while i < all.len() {
            if all[i].ctl == c.id && gone.iter().any(|d| d.slot == all[i].slot) {
                readers.push(all.swap_remove(i));
            } else {
                i += 1;
            }
        }
    }
    let slots = gone.iter().map(|d| d.slot).collect::<alloc::vec::Vec<_>>();
    crate::usbaudio::forget(c.id, &slots);
    crate::usbvideo::forget(c.id, &slots);
    crate::usbblue::forget(c.id, &slots);
    let sticks = crate::usbstore::forget(c.id, &gone.iter().map(|d| d.slot).collect::<alloc::vec::Vec<_>>());
    for d in gone.iter().filter(|d| d.slot != 0) {
        let _ = c.command(Trb { param: 0, status: 0, control: TRB_DISABLE_SLOT << 10 | d.slot << 24 });
        unsafe { (c.dcbaa as *mut u64).add(d.slot as usize).write_volatile(0) };
    }
    // The controller has let go of the slots: their memory is free.
    c.drop_events_for(&gone.iter().map(|d| d.slot).collect::<alloc::vec::Vec<_>>());
    if !readers.is_empty() {
        crate::keys::pulled_out();
    }
    for r in &readers {
        r.pages.iter().copied().for_each(frame::free);
    }
    sticks.into_iter().for_each(frame::free);
    for d in &gone {
        d.pages.iter().copied().for_each(frame::free);
    }
    crate::kprintln!(
        "Pulled out: USB port {} ({} device{}).",
        path,
        gone.len(),
        if gone.len() == 1 { "" } else { "s" }
    );
    UNPLUGGED.fetch_add(1, Ordering::Relaxed);
}

/// Interrupts the USB thread woke up for.
pub static INTERRUPTS: AtomicU64 = AtomicU64::new(0);

/// Whether the controller's interrupts reach us: a No-Op command must
/// raise one within a tenth of a second.
fn interrupts_arrive() -> bool {
    use crate::irq;
    irq::claim(irq::USB);
    let answered = crate::xhci::with_id(0, |c| {
        let noop = Trb { param: 0, status: 0, control: crate::xhci::TRB_NOOP_CMD << 10 };
        let ok = c.command(noop).is_some_and(|ev| ev.code() == COMPLETION_SUCCESS);
        c.interrupt_done();
        ok
    });
    answered == Some(true) && crate::thread_tests::wait_until(10, || irq::pending(irq::USB) > 0)
}

/// The USB thread: hands on reports while there are devices to read. It
/// sleeps until a controller interrupts, or polls a hundred times a
/// second when its interrupts do not arrive. Even with interrupts it
/// looks every 20 ms: on a PC with several controllers (the WRX80 has
/// four) only the first is checked for interrupts at start, and one whose
/// messages get lost would freeze its mouse until another device spoke.
pub fn thread() {
    let signal = crate::xhci::signal();
    let woken = signal.is_some() && interrupts_arrive();
    match (signal, woken) {
        (Some(s), true) => crate::kprintln!(
            "USB interrupts: {} on vector {} (a No-Op command raised one).",
            if s == crate::pci::Signal::Msi { "MSI" } else { "MSI-X" },
            crate::arch::USB_VECTOR
        ),
        (Some(_), false) => crate::kprintln!("USB interrupts did not arrive; polling 100 times a second."),
        (None, _) => crate::kprintln!("USB controller has no MSI or MSI-X; polling 100 times a second."),
    }
    let mut by_timer = false;
    loop {
        let seen = poll();
        if by_timer && seen > 0 && crate::irq::pending(crate::irq::USB) == 0 {
            if FOUND_WITHOUT_INTERRUPT.fetch_add(seen as u64, Ordering::Relaxed) == 0 {
                crate::kprintln!("USB: events found without an interrupt; looking every 20 ms as well.");
            }
        }
        if woken {
            match crate::irq::wait_for(&[crate::irq::USB], 2) {
                Some(0) => by_timer = true,
                Some(n) => {
                    by_timer = false;
                    INTERRUPTS.fetch_add(n, Ordering::Relaxed);
                }
                None => return,
            };
        } else {
            crate::sched::sleep(1);
        }
    }
}

/// True if a keyboard or mouse is being read.
pub fn reading() -> bool {
    !READERS.lock().is_empty()
}

/// The USB devices set up right now, one a line, in port order.
pub fn listing() -> alloc::string::String {
    let owned = OWNED.lock();
    let mut lines: alloc::vec::Vec<&Owned> = owned.iter().collect();
    // "5.10" after "5.9": compare the port numbers, not the text.
    let key = |d: &Owned| d.path.split('.').map(|p| p.parse::<u32>().unwrap_or(0)).collect::<alloc::vec::Vec<_>>();
    lines.sort_by_key(|d| key(d));
    let mut s = alloc::string::String::new();
    for d in lines {
        s.push_str(&d.line);
        s.push('\n');
    }
    // Step 1407: disks over UAS, and any that fell back to Bulk-Only.
    let (uas, back) =
        (crate::usbstore::UAS_STICKS.load(Ordering::Relaxed), crate::usbstore::UAS_FELL_BACK.load(Ordering::Relaxed));
    if uas > 0 || back > 0 {
        s.push_str(&alloc::format!(
            "Disks set up over UAS since start: {}; UAS fell back to Bulk-Only: {}.\n",
            uas,
            back
        ));
    }
    // Signs of a mouse or keyboard that stalls: shown only when they happened.
    let (lost, errors) = (FOUND_WITHOUT_INTERRUPT.load(Ordering::Relaxed), REPORT_ERRORS.load(Ordering::Relaxed));
    if lost > 0 || errors > 0 {
        s.push_str(&alloc::format!(
            "Events found without an interrupt: {}; endpoints reset after an error: {}.\n",
            lost,
            errors
        ));
    }
    s
}
