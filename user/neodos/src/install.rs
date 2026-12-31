//! The Installer's first slices and dual boot (steps 229 to 232 and 673).
//!
//! - **229 `HWCHECK`** (*This computer*): every PCI device with a green,
//!   amber or red mark: works, needs a driver or firmware (or a BIOS
//!   switch), not supported yet. A known-device table names the cases
//!   people meet on real PCs (Intel VMD/RST hiding the NVMe disks, Intel
//!   Arc, Realtek LAN, Wi-Fi firmware).
//! - **230 `PART`** (the partition engine, first slice: it reads, it
//!   never writes): every disk as a bar of named partitions with the free
//!   space between them, from the kernel's disk map (GPT or MBR).
//! - **231 `INSTALL PLAN`**: the Installer's plan in plain sentences
//!   (*beside Windows*, *the whole disk* only after the disk's name is
//!   typed), with the undo record; a dry run that writes only to `RAM:`.
//! - **232 `DRIVERS`**: what each amber device needs, what it is based on,
//!   its licence, source and size; nothing is downloaded. `DRIVERS SAVE`
//!   writes the list to DH0: (*Send this list*, by hand).
//! - **673 `DUALBOOT`**: which systems the EFI system partition starts
//!   (Windows Boot Manager, Linux loaders, Neo), the three ways to start
//!   Neo without F11, and `DUALBOOT SCRIPT`, a Windows script that puts Neo
//!   into the Windows boot menu (Secure Boot off) or into the firmware's
//!   list with *Restart into Neo* (Secure Boot on). See docs/INSTALLER.md.
//!
//! Inspired by: the Haiku Installer (2000s), macOS Boot Camp Assistant
//! (2006), Ubuntu's *Install alongside* (2009) and *Additional Drivers*
//! (2008), GParted (2004), HDToolBox (AmigaOS, 1990), EasyBCD (NeoSmart,
//! 2006), Windows `bcdedit` (Vista, 2007), fwupd and LVFS (2015).

use crate::{tr, Shell, KEYBOARD};
use neo_rt::println;

/// Green, amber, red.
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Works,
    Needs,
    Not,
}

/// One PCI device from the kernel's PCI list.
struct Dev {
    place: [u8; 8],
    vendor: u32,
    device: u32,
    class: u32,
}

const MAX_DEVS: usize = 96;

fn hw_text<'a>(which: u64, buf: &'a mut [u8]) -> &'a str {
    let n = neo_rt::hardware(KEYBOARD, which, buf).unwrap_or(0).min(buf.len());
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

fn hex(s: &str) -> Option<u32> {
    u32::from_str_radix(s, 16).ok()
}

/// The PCI list: "bb:dd.f  vvvv:dddd  cccccc  name".
fn pci_devices(out: &mut [Option<Dev>; MAX_DEVS]) -> usize {
    let mut buf = [0u8; 8192];
    let text = hw_text(neo_rt::HW_PCI, &mut buf);
    let mut n = 0;
    for line in text.lines() {
        let mut w = line.split_whitespace();
        let (Some(place), Some(id), Some(class)) = (w.next(), w.next(), w.next()) else { continue };
        let Some((v, d)) = id.split_once(':') else { continue };
        let (Some(vendor), Some(device), Some(class)) = (hex(v), hex(d), hex(class)) else { continue };
        if n == MAX_DEVS {
            break;
        }
        let mut p = [b' '; 8];
        let k = place.len().min(8);
        p[..k].copy_from_slice(&place.as_bytes()[..k]);
        out[n] = Some(Dev { place: p, vendor, device, class });
        n += 1;
    }
    n
}

/// Intel VMD (Volume Management Device, *Intel RST* in the BIOS): the
/// NVMe disks sit behind it and no system without a VMD driver sees them.
/// The ids are those Linux's vmd driver knows.
fn intel_vmd(vendor: u32, device: u32) -> bool {
    vendor == 0x8086 && matches!(device, 0x201D | 0x28C0 | 0x467F | 0x4C3D | 0x7D0B | 0x9A0B | 0xA77F | 0xAD0B | 0xB60B)
}

/// The verdict for one device: the mark and what it is (Serbian, English).
fn verdict(d: &Dev) -> (Mark, &'static str, &'static str) {
    let (v, id, class) = (d.vendor, d.device, d.class);
    if intel_vmd(v, id) || (v == 0x8086 && class >> 8 == 0x0104) {
        return (
            Mark::Not,
            "Intel VMD/RST: NVMe diskovi su skriveni iza njega. U BIOS-u prebaci SATA/NVMe na AHCI (isto traži i Linux)",
            "Intel VMD/RST: the NVMe disks are hidden behind it. Switch SATA/NVMe to AHCI in the BIOS (Linux asks the same)",
        );
    }
    match class >> 8 {
        0x0C03 => match class & 0xFF {
            0x30 => (Mark::Works, "USB 3 (xHCI): Fortress drajver", "USB 3 (xHCI): Fortress driver"),
            0x00 | 0x10 | 0x20 => (Mark::Works, "USB 1/2: Fortress drajver", "USB 1/2: Fortress driver"),
            0x40 => (
                Mark::Needs,
                "USB4/Thunderbolt: radi kao USB 3 kad ga BIOS tako pusti; tunel kasnije",
                "USB4/Thunderbolt: works as USB 3 where the BIOS lets it; tunnels later",
            ),
            _ => (Mark::Needs, "USB kontroler nepoznate vrste", "USB controller of an unknown kind"),
        },
        0x0108 => (Mark::Works, "NVMe disk: Fortress drajver", "NVMe disk: Fortress driver"),
        0x0106 => (
            Mark::Works,
            "SATA (AHCI): Fortress drajver (čita; piše samo Instalacija)",
            "SATA (AHCI): Fortress driver (reads; only the Installer writes)",
        ),
        0x0100 if v == 0x1AF4 => (Mark::Works, "virtio disk: Fortress drajver", "virtio disk: Fortress driver"),
        0x0403 => (Mark::Works, "HD Audio: Fortress drajver (SOUND)", "HD Audio: Fortress driver (SOUND)"),
        0x0401 => (Mark::Needs, "stari zvučni čip (AC'97): kasnije", "old sound chip (AC'97): later"),
        0x0200 if v == 0x8086 => (
            Mark::Works,
            "Intel LAN: e1000, e1000e, igb, igc (NET kaže da li je ovaj vozi)",
            "Intel LAN: e1000, e1000e, igb, igc (NET says if this one is driven)",
        ),
        0x0200 if v == 0x1AF4 => (Mark::Needs, "virtio mreža: kasnije", "virtio network: later"),
        0x0200 if v == 0x10EC && matches!(id, 0x8168 | 0x8161 | 0x8125 | 0x3000) => (
            Mark::Works,
            "Realtek LAN RTL8111/8168/8125: Fortress drajver (još neproban na pravom čipu; NET kaže da li radi)",
            "Realtek LAN RTL8111/8168/8125: Fortress driver (not yet tried on a real chip; NET says if it works)",
        ),
        0x0200 if v == 0x10EC => (
            Mark::Needs,
            "Realtek LAN (ostali čipovi): kasnije",
            "Realtek LAN (other chips): later",
        ),
        0x0200 if v == 0x1D6A && id & 0xFF == 0xC0 => (
            Mark::Works,
            "Marvell AQtion AQC113: Fortress drajver (još neproban na pravoj kartici)",
            "Marvell AQtion AQC113: Fortress driver (not yet tried on a real card)",
        ),
        0x0200 => (Mark::Needs, "LAN: drajver dolazi u koraku 625", "LAN: driver comes with step 625"),
        0x0280 => (
            Mark::Needs,
            "Wi-Fi: treba firmver proizvođača (korak 626)",
            "Wi-Fi: needs its maker's firmware (step 626)",
        ),
        0x0300 | 0x0302 | 0x0380 => match v {
            0x1234 | 0x1AF4 | 0x15AD => (Mark::Works, "QEMU/virtuelna grafika", "QEMU/virtual graphics"),
            0x8086 => (
                Mark::Needs,
                "Intel grafika: ekran od boot loadera; Neo RTG drajver (333-336) i GuC/HuC firmver dolaze",
                "Intel graphics: the screen from the boot loader; the Neo RTG driver (333-336) and GuC/HuC firmware come",
            ),
            0x1002 => (
                Mark::Needs,
                "AMD Radeon: ekran od boot loadera; amdgpu firmver kasnije",
                "AMD Radeon: the screen from the boot loader; amdgpu firmware later",
            ),
            0x10DE => (
                Mark::Needs,
                "NVIDIA: ekran od boot loadera; nouveau i GSP firmver kasnije",
                "NVIDIA: the screen from the boot loader; nouveau and GSP firmware later",
            ),
            _ => (Mark::Needs, "grafika: ekran od boot loadera", "graphics: the screen from the boot loader"),
        },
        0x0600 | 0x0601 | 0x0604 | 0x0680 | 0x0500 | 0x0C05 | 0x0880 | 0x0800 | 0x0805 | 0x1180 | 0x0780 => {
            (Mark::Works, "deo ploče: ne treba drajver", "part of the board: needs no driver")
        }
        0x0806 => (Mark::Works, "IOMMU: Fortress ga zna", "IOMMU: Fortress knows it"),
        0x0C80 | 0x0D11 => (Mark::Needs, "Bluetooth na PCIe ili serijski: kasnije (na USB-u radi)", "Bluetooth on PCIe or serial: later (on USB it works)"),
        0x1080 | 0x1000 => (Mark::Needs, "šifrovanje (PSP/ME): ne treba za start", "encryption (PSP/ME): not needed to start"),
        0x0700 => (Mark::Works, "serijski port", "serial port"),
        0x0C08 | 0x0C04 => (Mark::Needs, "brzi interfejs: kasnije", "fast interface: later"),
        _ => (Mark::Not, "još nije podržano", "not supported yet"),
    }
}

fn mark_word(m: Mark) -> &'static str {
    match m {
        Mark::Works => "[OK]  ",
        Mark::Needs => "[??]  ",
        Mark::Not => "[NE]  ",
    }
}

/// HWCHECK (step 229): *This computer*, every device with its mark.
pub fn hwcheck() {
    let mut devs: [Option<Dev>; MAX_DEVS] = [const { None }; MAX_DEVS];
    let n = pci_devices(&mut devs);
    println!(
        "{}",
        tr(
            "Ovaj računar (HWCHECK): [OK] radi, [??] treba drajver, firmver ili BIOS, [NE] još ne",
            "This computer (HWCHECK): [OK] works, [??] needs a driver, firmware or BIOS, [NE] not yet"
        )
    );
    let (mut ok, mut needs, mut not, mut vmd) = (0, 0, 0, false);
    for d in devs[..n].iter().flatten() {
        let (m, sr, en) = verdict(d);
        match m {
            Mark::Works => ok += 1,
            Mark::Needs => needs += 1,
            Mark::Not => not += 1,
        }
        vmd |= intel_vmd(d.vendor, d.device) || (d.vendor == 0x8086 && d.class >> 8 == 0x0104);
        println!(
            "{}{}  {:04x}:{:04x}  {}",
            mark_word(m),
            core::str::from_utf8(&d.place).unwrap_or("?").trim_end(),
            d.vendor,
            d.device,
            tr(sr, en)
        );
    }
    if n == 0 {
        println!(
            "{}",
            tr(
                "Nema PCI uređaja (ARM ploča: spisak iz device tree-a dolazi).",
                "No PCI devices (an ARM board: the device tree list comes later)."
            )
        );
        return;
    }
    println!(
        "{} {} {} {}, {} {}, {} {}.",
        n,
        tr("uređaja:", "devices:"),
        ok,
        tr("radi", "work"),
        needs,
        tr("treba nešto", "need something"),
        not,
        tr("još ne", "not yet")
    );
    if vmd {
        println!(
            "{}",
            tr(
                "Važno: Intel VMD/RST krije diskove. Pre instalacije: BIOS > Storage > AHCI (Windows prvo pripremi: bcdedit /set {current} safeboot minimal).",
                "Important: Intel VMD/RST hides the disks. Before installing: BIOS > Storage > AHCI (prepare Windows first: bcdedit /set {current} safeboot minimal)."
            )
        );
    }
    println!(
        "{}",
        tr(
            "DRIVERS kaže šta treba za [??]; PART pokazuje diskove.",
            "DRIVERS says what the [??] need; PART shows the disks."
        )
    );
}

/// One driver offer (step 232): what, based on, licence, source, size.
struct Offer {
    when: fn(&Dev) -> bool,
    what: (&'static str, &'static str),
    based: &'static str,
    licence: &'static str,
    source: &'static str,
    size: &'static str,
}

const OFFERS: [Offer; 7] = [
    Offer {
        when: |d| d.vendor == 0x8086 && d.class >> 16 == 0x03,
        what: ("Intel grafika: GuC, HuC i GSC firmver", "Intel graphics: GuC, HuC and GSC firmware"),
        based: "i915/xe firmware",
        licence: "redistributable (Intel)",
        source: "linux-firmware (kernel.org)",
        size: "~3 MB",
    },
    Offer {
        when: |d| d.class >> 8 == 0x0280 && d.vendor == 0x8086,
        what: ("Intel Wi-Fi firmver", "Intel Wi-Fi firmware"),
        based: "iwlwifi",
        licence: "redistributable (Intel)",
        source: "linux-firmware (kernel.org)",
        size: "~2 MB",
    },
    Offer {
        when: |d| d.class >> 8 == 0x0280 && d.vendor != 0x8086,
        what: ("Wi-Fi firmver proizvođača", "The maker's Wi-Fi firmware"),
        based: "mt76, ath11k, rtw89",
        licence: "redistributable (maker)",
        source: "linux-firmware (kernel.org)",
        size: "~1-4 MB",
    },
    Offer {
        when: |d| d.class >> 8 == 0x0200 && d.vendor == 0x10EC,
        what: ("Realtek LAN firmver za PHY (RTL8125 do 2,5 Gb/s)", "Realtek LAN PHY firmware (RTL8125 up to 2.5 Gb/s)"),
        based: "rtl_nic",
        licence: "redistributable (Realtek)",
        source: "Linux box (kernel.org)",
        size: "~0.3 MB",
    },
    Offer {
        when: |d| d.class >> 16 == 0x03 && d.vendor == 0x1002,
        what: ("AMD grafika: amdgpu firmver", "AMD graphics: amdgpu firmware"),
        based: "amdgpu",
        licence: "redistributable (AMD)",
        source: "linux-firmware (kernel.org)",
        size: "~10-40 MB",
    },
    Offer {
        when: |d| d.class >> 16 == 0x03 && d.vendor == 0x10DE,
        what: ("NVIDIA grafika: GSP firmver", "NVIDIA graphics: GSP firmware"),
        based: "nouveau/nova",
        licence: "redistributable (NVIDIA)",
        source: "linux-firmware (kernel.org)",
        size: "~30-70 MB",
    },
    Offer {
        when: |d| intel_vmd(d.vendor, d.device) || (d.vendor == 0x8086 && d.class >> 8 == 0x0104),
        what: ("Intel VMD: nema drajvera, BIOS na AHCI", "Intel VMD: no driver, BIOS to AHCI"),
        based: "BIOS setting",
        licence: "-",
        source: "the PC's BIOS",
        size: "-",
    },
];

/// DRIVERS [SAVE] (step 232): the offers for this PC; nothing is
/// downloaded. SAVE writes the list to DH0:neo-hardware.txt.
pub fn drivers(shell: &Shell, arg: &str) {
    let mut devs: [Option<Dev>; MAX_DEVS] = [const { None }; MAX_DEVS];
    let n = pci_devices(&mut devs);
    let (w, rest) = arg.trim().split_once(' ').map_or((arg.trim(), ""), |(a, b)| (a, b.trim()));
    if ["try", "probaj", "back", "nazad"].iter().any(|x| w.eq_ignore_ascii_case(x)) {
        driver_try(&devs[..n], w, rest);
        return;
    }
    if arg.trim().eq_ignore_ascii_case("map") || arg.trim().eq_ignore_ascii_case("mapa") {
        // DRIVERS MAP (step 1266): who drives each device: Neo's own
        // driver, the Linux driver domain later, or nobody yet.
        println!("{}", tr("Mapa drajvera (DRIVERS MAP):", "Driver map (DRIVERS MAP):"));
        let (mut own, mut linux, mut none) = (0, 0, 0);
        for d in devs[..n].iter().flatten() {
            let (mark, sr, en) = verdict(d);
            let class = d.class >> 8;
            let (who_sr, who_en) = match mark {
                Mark::Works => {
                    own += 1;
                    ("Neo (svoj)", "Neo (native)")
                }
                _ if matches!(class, 0x0280 | 0x0300 | 0x0302 | 0x0380 | 0x0d11 | 0x0403) => {
                    linux += 1;
                    ("Linux domen (1263)", "Linux domain (1263)")
                }
                _ => {
                    none += 1;
                    ("još niko", "none yet")
                }
            };
            println!("  {:04x}:{:04x}  {:<20} {}", d.vendor, d.device, tr(who_sr, who_en).as_str(), tr(sr, en));
            let mut key = neo_rt::lang::Txt::new();
            let _ = core::fmt::Write::write_fmt(&mut key, format_args!("drv_{:04x}{:04x}", d.vendor, d.device));
            let chosen = crate::looks::now_text(key.as_str().as_bytes());
            if !chosen.is_empty() {
                println!("              {} {}", tr("izabrano:", "chosen:"), chosen);
            }
        }

        println!(
            "{} {}, {} {}, {} {}.",
            own,
            tr("svoj drajver", "native"),
            linux,
            tr("čeka Linux domen", "wait for the Linux domain"),
            none,
            tr("još bez drajvera", "no driver yet")
        );

        return;
    }
    let save = arg.trim().eq_ignore_ascii_case("save");
    let mut file = [0u8; 4096];
    let mut len = 0;
    let mut add = |s: &str| {
        let k = s.len().min(file.len() - len);
        file[len..len + k].copy_from_slice(&s.as_bytes()[..k]);
        len += k;
    };
    println!(
        "{}",
        tr("Drajveri i firmver za ovaj računar (DRIVERS):", "Drivers and firmware for this computer (DRIVERS):")
    );
    add("Neo Boing Platinum OS: this computer's devices (DRIVERS SAVE)\n");
    let mut offered = 0;
    for d in devs[..n].iter().flatten() {
        let mut line = neo_rt::lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(
            &mut line,
            format_args!("{:04x}:{:04x} {:06x} {}\n", d.vendor, d.device, d.class, verdict(d).2),
        );
        add(line.as_str());
        for o in OFFERS.iter().filter(|o| (o.when)(d)) {
            offered += 1;
            println!("  {:04x}:{:04x}  {}", d.vendor, d.device, tr(o.what.0, o.what.1));
            println!(
                "    {} {}; {} {}; {} {}; {} {}",
                tr("osnova:", "based on:"),
                o.based,
                tr("licenca:", "licence:"),
                o.licence,
                tr("izvor:", "source:"),
                o.source,
                tr("veličina:", "size:"),
                o.size
            );
        }
    }
    if offered == 0 {
        println!(
            "{}",
            tr(
                "  Ništa ne treba: sve što je nađeno ima drajver ili ga ne treba.",
                "  Nothing needed: everything found has a driver or needs none."
            )
        );
    }
    println!(
        "{}",
        tr(
            "Ništa se ne preuzima: Riznica (Treasury) se otvara sa mrežom; firmver uređaja (fwupd, LVFS) se nudi, nikad ne nameće.",
            "Nothing is downloaded: Treasury opens with the network; device firmware (fwupd, LVFS) is offered, never forced."
        )
    );
    if save {
        let name = "dh0:neo-hardware.txt";
        if shell.put(name, &file[..len]) {
            println!(
                "{} {} ({} {}).",
                tr("Spisak je u", "The list is in"),
                name,
                len,
                tr(
                    "bajtova; pošalji ga ako želiš da pomogneš projektu",
                    "bytes; send it if you want to help the project"
                )
            );
        }
    } else {
        println!(
            "{}",
            tr(
                "DRIVERS SAVE piše spisak u DH0:neo-hardware.txt (Pošalji ovaj spisak).",
                "DRIVERS SAVE writes the list to DH0:neo-hardware.txt (Send this list)."
            )
        );
    }
}

// ---- The disk map (steps 230, 231, 673) ----

#[derive(Clone, Copy, Default)]
struct Part {
    number: u32,
    start: u64,
    len: u64,
    fs: [u8; 12],
    kind: [u8; 24],
}

impl Part {
    fn fs(&self) -> &str {
        word(&self.fs)
    }
    fn kind(&self) -> &str {
        word(&self.kind)
    }
    fn is(&self, k: &str) -> bool {
        self.kind() == k
    }
}

fn word(b: &[u8]) -> &str {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    core::str::from_utf8(&b[..end]).unwrap_or("?")
}

fn copy_word(to: &mut [u8], s: &str) {
    let k = s.len().min(to.len());
    to[..k].copy_from_slice(&s.as_bytes()[..k]);
}

const MAX_PARTS: usize = 24;
const MAX_DISKS: usize = 4;
/// What an EFI system partition starts (DUALBOOT).
const MAX_ESP: usize = 8;

#[derive(Clone, Copy, Default)]
struct Disk {
    name: [u8; 8],
    size: u64,
    table: [u8; 4],
    parts: [Part; MAX_PARTS],
    count: usize,
    /// (ESP partition number, what: "windows", "neo", "linux:<folder>").
    esp: [(u32, [u8; 24]); MAX_ESP],
    esps: usize,
}

impl Disk {
    fn name(&self) -> &str {
        word(&self.name)
    }
    fn parts(&self) -> &[Part] {
        &self.parts[..self.count]
    }
    fn esp(&self) -> impl Iterator<Item = &str> {
        self.esp[..self.esps].iter().map(|e| word(&e.1))
    }
    fn has(&self, what: &str) -> bool {
        self.esp().any(|e| e == what)
    }
    fn linux(&self) -> Option<&str> {
        self.esp().find_map(|e| e.strip_prefix("linux:"))
    }
    /// Windows lives here: its boot manager, or the Microsoft reserved
    /// partition with an NTFS one.
    fn windows(&self) -> bool {
        self.has("windows")
            || (self.parts().iter().any(|p| p.is("Microsoft reserved"))
                && self.parts().iter().any(|p| p.fs() == "NTFS"))
    }
    /// The partition Windows most likely runs from: the largest NTFS.
    fn windows_part(&self) -> Option<&Part> {
        self.parts().iter().filter(|p| p.fs() == "NTFS").max_by_key(|p| p.len)
    }
    /// Free space between partitions, 1 MiB aligned, at least 16 MiB:
    /// (first byte, bytes). GPT keeps its last 33 sectors.
    fn gaps(&self, out: &mut [(u64, u64); MAX_PARTS + 1]) -> usize {
        let mut parts = self.parts;
        let parts = &mut parts[..self.count];
        parts.sort_unstable_by_key(|p| p.start);
        let mib: u64 = 1 << 20;
        let end = if word(&self.table) == "gpt" { self.size.saturating_sub(33 * 512) } else { self.size };
        let mut at: u64 = mib;
        let mut n = 0;
        if parts.len() == 1 && parts[0].number == 0 {
            return 0;
        }
        for p in parts.iter().chain(core::iter::once(&Part { start: end, ..Part::default() })) {
            let from = at.div_ceil(mib) * mib;
            if p.start > from && p.start - from >= 16 * mib {
                out[n] = (from, (p.start - from) / mib * mib);
                n += 1;
            }
            at = at.max(p.start + p.len);
        }
        n
    }
}

fn disk_map(disks: &mut [Disk; MAX_DISKS]) -> usize {
    let mut buf = [0u8; 8192];
    let text = hw_text(neo_rt::HW_DISKMAP, &mut buf);
    let mut n = 0;
    for line in text.lines() {
        let mut w = line.splitn(6, ' ');
        match w.next() {
            Some("disk") if n < MAX_DISKS => {
                let d = &mut disks[n];
                *d = Disk::default();
                copy_word(&mut d.name, w.next().unwrap_or("?"));
                d.size = w.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                copy_word(&mut d.table, w.next().unwrap_or("none"));
                n += 1;
            }
            Some("part") if n > 0 => {
                let d = &mut disks[n - 1];
                if d.count == MAX_PARTS {
                    continue;
                }
                let p = &mut d.parts[d.count];
                p.number = w.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                p.start = w.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                p.len = w.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                copy_word(&mut p.fs, w.next().unwrap_or("?"));
                copy_word(&mut p.kind, w.next().unwrap_or("?"));
                d.count += 1;
            }
            Some("esp") if n > 0 => {
                let d = &mut disks[n - 1];
                if d.esps == MAX_ESP {
                    continue;
                }
                d.esp[d.esps].0 = w.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                copy_word(&mut d.esp[d.esps].1, w.next().unwrap_or("?"));
                d.esps += 1;
            }
            _ => {}
        }
    }
    n
}

/// A size in words: 512 MiB, 64.0 GiB, 1.8 TiB.
struct Size(u64);

impl core::fmt::Display for Size {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        let b = self.0;
        let mut t = neo_rt::lang::Txt::new();
        let _ = if b >= 1 << 40 {
            core::fmt::Write::write_fmt(&mut t, format_args!("{}.{} TiB", b >> 40, (b % (1 << 40)) * 10 >> 40))
        } else if b >= 1 << 30 {
            core::fmt::Write::write_fmt(&mut t, format_args!("{}.{} GiB", b >> 30, (b % (1 << 30)) * 10 >> 30))
        } else {
            core::fmt::Write::write_fmt(&mut t, format_args!("{} MiB", b >> 20))
        };
        // Padding and alignment ({:>10}) apply to the whole size.
        f.pad(t.as_str())
    }
}

/// A short name for a partition, for the bar and the plan.
fn part_name(d: &Disk, p: &Part) -> (&'static str, &'static str) {
    if p.is("EFI system") {
        ("EFI", "EFI")
    } else if p.is("Microsoft reserved") {
        ("MSR", "MSR")
    } else if p.is("Windows recovery") {
        ("Windows oporavak", "Windows recovery")
    } else if p.fs() == "NTFS" && d.windows_part().map(|w| w.number) == Some(p.number) && d.windows() {
        ("Windows (C:)", "Windows (C:)")
    } else if p.fs() == "NTFS" {
        ("Windows podaci", "Windows data")
    } else if p.kind().starts_with("Linux") || p.fs() == "ext" || p.fs() == "btrfs" {
        ("Linux", "Linux")
    } else if p.fs() == "Neo" {
        ("Neo", "Neo")
    } else {
        ("ostalo", "other")
    }
}

/// The letter of a partition on the bar.
fn bar_letter(d: &Disk, p: &Part) -> u8 {
    match part_name(d, p).1 {
        "EFI" => b'E',
        "MSR" => b'M',
        "Windows recovery" => b'R',
        "Windows (C:)" => b'W',
        "Windows data" => b'D',
        "Linux" => b'L',
        "Neo" => b'N',
        _ => b'o',
    }
}

const BAR: usize = 60;

/// PART (step 230): every disk as a bar, its partitions and free space.
pub fn part(_arg: &str) {
    let mut disks = [Disk::default(); MAX_DISKS];
    let n = disk_map(&mut disks);
    if n == 0 {
        println!(
            "{}",
            tr(
                "Nema diska za instalaciju (DH0: u memoriji, nema NVMe ni SATA diska).",
                "No disk to install on (DH0: in memory, no NVMe or SATA disk)."
            )
        );
        return;
    }
    for d in &disks[..n] {
        println!("{} {}, {} ({})", d.name(), tr("disk", "disk"), Size(d.size), table_name(word(&d.table)));
        let mut bar = [b'.'; BAR];
        // Every partition gets at least one place, after the one before.
        let mut sorted = d.parts;
        let sorted = &mut sorted[..d.count];
        sorted.sort_unstable_by_key(|p| p.start);
        let mut next = 0;
        for p in sorted.iter() {
            let from = ((p.start as u128 * BAR as u128 / d.size.max(1) as u128) as usize).max(next).min(BAR - 1);
            let to = (((p.start + p.len) as u128 * BAR as u128).div_ceil(d.size.max(1) as u128) as usize).min(BAR);
            let letter = bar_letter(d, p);
            let to = to.max(from + 1).min(BAR);
            for c in &mut bar[from..to] {
                *c = letter;
            }
            next = to;
        }
        println!("  [{}]", core::str::from_utf8(&bar).unwrap_or(""));
        for p in d.parts() {
            let (sr, en) = part_name(d, p);
            println!("  {:>3} {:>10}  {:<8} {:<22} {}", p.number, Size(p.len), p.fs(), p.kind(), tr(sr, en));
        }
        let mut gaps = [(0, 0); MAX_PARTS + 1];
        let count = d.gaps(&mut gaps);
        for &(at, len) in &gaps[..count] {
            println!("  {:>3} {:>10}  {} {}", "-", Size(len), tr("slobodno, od", "free, from"), Size(at));
        }
    }
    println!(
        "{}",
        tr(
            "E EFI, M MSR, W Windows, D podaci, R oporavak, L Linux, N Neo, . slobodno. PART samo čita; INSTALL PLAN kaže šta bi uradio.",
            "E EFI, M MSR, W Windows, D data, R recovery, L Linux, N Neo, . free. PART only reads; INSTALL PLAN says what it would do."
        )
    );
}

fn table_name(t: &str) -> &'static str {
    match t {
        "gpt" => "GPT",
        "mbr" => "MBR",
        _ => "no table",
    }
}

/// The least Neo asks for (16 GiB; 64 GiB is plenty), and the most it
/// takes of one free space (256 GiB), the rest stays free.
const LEAST: u64 = 16 << 30;
const MOST: u64 = 256 << 30;

/// INSTALL [PLAN] [BESIDE | WHOLE <disk>] (step 231): the plan in plain
/// sentences, and the undo record. A dry run: only RAM: is written.
pub fn install(shell: &Shell, arg: &str) {
    let mut words = arg.split_whitespace();
    let mut first = words.next().unwrap_or("plan");
    if first.eq_ignore_ascii_case("plan") {
        first = words.next().unwrap_or("beside");
    }
    // INSTALL GROUPS (step 878): what to install.
    if first.eq_ignore_ascii_case("groups") || first.eq_ignore_ascii_case("grupe") {
        let rest: neo_rt::lang::Txt = {
            let mut t = neo_rt::lang::Txt::new();
            for (k, w) in words.enumerate() {
                if k > 0 {
                    t.push(" ");
                }
                t.push(w);
            }
            t
        };
        crate::groups::command(rest.as_str());
        return;
    }
    // INSTALL BACK [<disk>] (step 342): the kept earlier version and the
    // installed one change places (Renewal's Go back, step 279).
    if first.eq_ignore_ascii_case("back") || first.eq_ignore_ascii_case("nazad") {
        let mut line = neo_rt::lang::Txt::new();
        line.push("back");
        if let Some(d) = words.next() {
            line.push(" ");
            line.push(d);
        }
        kernel_install(line.as_str(), "");
        return;
    }
    // INSTALL UNDO <disk> and INSTALL CHECK go straight to the kernel
    // (steps 680 and 681).
    if first.eq_ignore_ascii_case("undo") || first.eq_ignore_ascii_case("vrati") {
        let Some(name) = words.next() else {
            println!(
                "{}",
                tr(
                    "INSTALL UNDO <disk>: ime diska se kuca da bi se potvrdilo (INSTALL CHECK ga pokazuje).",
                    "INSTALL UNDO <disk>: the disk's name is typed to confirm it (INSTALL CHECK shows it)."
                )
            );
            return;
        };
        let mut line = neo_rt::lang::Txt::new();
        line.push("undo ");
        line.push(name);
        kernel_install(line.as_str(), "");
        return;
    }
    // INSTALL UPDATE <disk> (step 688): a newer stick refreshes the
    // installed Neo in place; partitions and DH0: stay as they are.
    if first.eq_ignore_ascii_case("update") || first.eq_ignore_ascii_case("osvezi") {
        let Some(name) = words.next() else {
            println!(
                "{}",
                tr(
                    "INSTALL UPDATE <disk>: sa novog stika osvežava instalirani Neo (INSTALL CHECK pokazuje disk). INSTALL UPDATE <disk> FROM USB0:neo-update.tar: iz fajla za osvežavanje na flešu; INSTALL UPDATE FLASH sam nalazi disk i fajl. Tvoji fajlovi i particije ostaju.",
                    "INSTALL UPDATE <disk>: refreshes the installed Neo from the new stick (INSTALL CHECK shows the disk). INSTALL UPDATE <disk> FROM USB0:neo-update.tar: from an update file on a flash stick; INSTALL UPDATE FLASH finds the disk and the file itself. Your files and the partitions stay."
                )
            );
            return;
        };
        // Step 1194: a restore point of the settings first.
        crate::modes::restore_point(shell);
        println!(
            "{}",
            tr(
                "Osvežavam Neo fajlove u \\EFI\\neo\\ (ne gasi računar):",
                "Refreshing Neo's files in \\EFI\\neo\\ (do not switch off):"
            )
        );
        let mut line = neo_rt::lang::Txt::new();
        line.push("update ");
        line.push(name);
        // INSTALL UPDATE <disk> FROM <volume:file> (step 690): the update
        // file on a stick (FAT32, exFAT), no ISO start needed.
        if let Some(w) = words.next() {
            if w.eq_ignore_ascii_case("from") || w.eq_ignore_ascii_case("iz") {
                let Some(file) = words.next() else {
                    println!(
                        "{}",
                        tr(
                            "INSTALL UPDATE <disk> FROM USB0:neo-update.tar (MOUNT pokazuje stik)",
                            "INSTALL UPDATE <disk> FROM USB0:neo-update.tar (MOUNT shows the stick)"
                        )
                    );
                    return;
                };
                line.push(" from ");
                line.push(file);
            }
        }
        kernel_install(line.as_str(), "");
        return;
    }
    if first.eq_ignore_ascii_case("check") || first.eq_ignore_ascii_case("proveri") {
        kernel_install("check", "");
        return;
    }
    // INSTALL DO <disk> (step 674): the plan beside the other systems,
    // carried out once the disk's name is typed.
    let doit = first.eq_ignore_ascii_case("do") || first.eq_ignore_ascii_case("uradi");
    let mut typed = None;
    if doit {
        // INSTALL DO WHOLE <disk> (step 686): an empty disk, all for Neo.
        match words.next() {
            Some(w) if w.eq_ignore_ascii_case("whole") || w.eq_ignore_ascii_case("ceo") => first = "whole",
            w => {
                typed = w;
                first = "beside";
            }
        }
    }
    let mut disks = [Disk::default(); MAX_DISKS];
    let n = disk_map(&mut disks);
    if n == 0 {
        println!("{}", tr("Nema diska za instalaciju.", "No disk to install on."));
        return;
    }
    let whole = first.eq_ignore_ascii_case("whole") || first.eq_ignore_ascii_case("ceo");
    let mut plan = Plan::new();
    let mut chosen: Option<(u64, u64)> = None;
    let d = if whole {
        let Some(name) = words.next() else {
            println!(
                "{}",
                tr(
                    "INSTALL PLAN WHOLE <disk>: ime diska se kuca da bi se potvrdilo (PART ga pokazuje).",
                    "INSTALL PLAN WHOLE <disk>: the disk's name is typed to confirm it (PART shows it)."
                )
            );
            return;
        };
        let Some(d) = disks[..n].iter().find(|d| d.name().eq_ignore_ascii_case(name)) else {
            println!("{}: {}", name, tr("nema takvog diska (PART)", "no such disk (PART)"));
            return;
        };
        if doit {
            typed = Some(name);
        }
        plan.line(
            tr("Obriši sve na disku", "Erase everything on disk").as_str(),
            format_args!(" {} ({})", d.name(), Size(d.size)),
        );
        for p in d.parts().iter().filter(|p| p.number != 0) {
            let (sr, en) = part_name(d, p);
            plan.line(
                "  ",
                format_args!("{} {}, {}", tr("nestaje:", "goes:").as_str(), tr(sr, en).as_str(), Size(p.len)),
            );
        }
        plan.line(
            tr("Napravi novu GPT tabelu, EFI 512 MiB i \"Neo\"", "Make a new GPT table, EFI 512 MiB and \"Neo\"")
                .as_str(),
            format_args!(" {}", Size(d.size.saturating_sub(513 << 20))),
        );
        d
    } else {
        // Beside: the disk with the largest free gap.
        let mut best: Option<(usize, u64, u64)> = None;
        for (k, d) in disks[..n].iter().enumerate() {
            let mut gaps = [(0, 0); MAX_PARTS + 1];
            let count = d.gaps(&mut gaps);
            for &(at, len) in &gaps[..count] {
                if best.is_none_or(|b| len > b.2) {
                    best = Some((k, at, len));
                }
            }
        }
        let windows = disks[..n].iter().find(|d| d.windows());
        match best {
            Some((k, at, len)) if len >= LEAST => {
                let d = &disks[k];
                let size = len.min(MOST);
                chosen = Some((at, size));
                plan.line(
                    tr("Napravi \"Neo\"", "Make \"Neo\"").as_str(),
                    format_args!(
                        " {} {} {} {} {}.",
                        Size(size),
                        tr("u slobodnom prostoru diska", "in the free space of disk").as_str(),
                        d.name(),
                        tr("od", "from").as_str(),
                        Size(at)
                    ),
                );
                d
            }
            _ if disks[..n].iter().any(|d| d.has("neo")) => {
                println!(
                    "{}",
                    tr(
                        "Neo je već instaliran na ovom računaru (INSTALL CHECK; INSTALL UNDO <disk> ga uklanja).",
                        "Neo is already installed on this computer (INSTALL CHECK; INSTALL UNDO <disk> takes it away)."
                    )
                );
                return;
            }
            _ => {
                let free = best.map_or(0, |b| b.2);
                println!(
                    "{} ({} {}).",
                    tr("Nema dovoljno slobodnog mesta za Neo", "Not enough free space for Neo"),
                    tr("najviše", "the most is"),
                    Size(free)
                );
                if let Some(w) = windows {
                    let c = w.windows_part().map_or(0, |p| p.len);
                    println!(
                        "{} {} {}",
                        tr(
                            "Neo nikad ne smanjuje Windows particiju sam. U Windowsu: Upravljanje diskovima > C: > Smanji volumen za 64 GB (bar 16 GB), pa ponovo INSTALL PLAN. C: sada:",
                            "Neo never shrinks the Windows partition by itself. In Windows: Disk Management > C: > Shrink Volume by 64 GB (16 GB at least), then INSTALL PLAN again. C: now:"
                        ),
                        Size(c),
                        tr("(ili INSTALL PLAN WHOLE <disk> za ceo disk).", "(or INSTALL PLAN WHOLE <disk> for a whole disk).")
                    );
                }
                return;
            }
        }
    };
    let esp = d.parts().iter().find(|p| p.is("EFI system"));
    match esp {
        Some(e) if !whole => plan.line(
            tr("Kopiraj Neo boot fajlove na EFI particiju", "Copy Neo's boot files to the EFI partition").as_str(),
            format_args!(
                " {} {} \\EFI\\neo\\ ({}).",
                e.number,
                tr("u njen folder", "into its own folder").as_str(),
                tr(
                    "Windows folder \\EFI\\Microsoft\\ se ne dira",
                    "Windows' folder \\EFI\\Microsoft\\ is never touched"
                )
                .as_str()
            ),
        ),
        _ => plan.line(
            tr(
                "Kopiraj Neo boot fajlove na novu EFI particiju u \\EFI\\neo\\.",
                "Copy Neo's boot files to the new EFI partition in \\EFI\\neo\\.",
            )
            .as_str(),
            format_args!(""),
        ),
    }
    if d.windows() && !whole {
        plan.line(
            tr(
                "Dodaj stavku \"Neo Boing Platinum OS\" u UEFI, DRUGU u redu: Windows ostaje prvi i podrazumevani. Neo biraš iz menija firmvera (F11) ili sa DUALBOOT FIRST NEO.",
                "Add a UEFI boot entry \"Neo Boing Platinum OS\", SECOND in the order: Windows stays first and the default. Pick Neo from the firmware's menu (F11) or with DUALBOOT FIRST NEO.",
            )
            .as_str(),
            format_args!(""),
        );
    } else {
        plan.line(
            tr(
                "Dodaj stavku za pokretanje \"Neo Boing Platinum OS\" u UEFI (prva u redu).",
                "Add a UEFI boot entry \"Neo Boing Platinum OS\" (first in the order).",
            )
            .as_str(),
            format_args!(""),
        );
    }
    if d.windows() && !whole {
        // Part of the installation (the owner, 11 December 2026): Neo goes
        // into Windows' own boot menu too, the way DUALBOOT explains.
        plan.line(
            tr(
                "Dodaj Neo u Windows boot meni (bcdedit; sa uključenim Secure Boot-om u firmverov spisak i \"Restartuj u Neo\" u Windowsu).",
                "Add Neo to the Windows boot menu (bcdedit; with Secure Boot on, to the firmware list and \"Restart into Neo\" in Windows).",
            )
            .as_str(),
            format_args!(""),
        );
        plan.line(
            tr(
                "Windows ostaje kakav jeste; Neo particija nema slovo u Windowsu.",
                "Windows stays as it is; the Neo partition gets no drive letter in Windows.",
            )
            .as_str(),
            format_args!(""),
        );
    }
    if let Some(l) = d.linux().filter(|_| !whole) {
        plan.line(
            tr("Linux", "Linux").as_str(),
            format_args!(
                " ({}) {}",
                l,
                tr("ostaje i dobija stavku u Neo meniju.", "stays and gets an entry in Neo's menu.").as_str()
            ),
        );
    }
    // Step 878: the groups of programs chosen on *What to install*.
    plan.line(
        tr("Grupe programa", "Program groups").as_str(),
        format_args!(": {}", crate::groups::plan_line().as_str()),
    );
    println!("{}", tr("Plan instalacije (ništa nije zapisano):", "The installation plan (nothing written):"));
    for (k, l) in plan.lines().enumerate() {
        println!("  {}. {}", k + 1, l);
    }
    // The undo record: what the Installer would add, so it can be taken
    // away again from the live stick (docs/INSTALLER.md).
    let mut undo = Plan::new();
    undo.line("NBPOS undo record (step 231): remove only what was added.", format_args!(""));
    undo.line("disk", format_args!(" {}", d.name()));
    undo.line("remove partition \"Neo\"", format_args!(""));
    undo.line("remove folder \\EFI\\neo\\ on the EFI partition", format_args!(""));
    undo.line("remove UEFI boot entry \"Neo Boing Platinum OS\"", format_args!(""));
    undo.line("remove the Windows boot menu entry (neo-dual-boot.cmd remove)", format_args!(""));
    let ok1 = shell.put("ram:install-plan.txt", plan.bytes());
    let ok2 = shell.put("ram:install-undo.txt", undo.bytes());
    if !doit {
        if ok1 && ok2 {
            println!(
                "{}",
                tr(
                    "Plan je u RAM:install-plan.txt, zapis za vraćanje u RAM:install-undo.txt. INSTALL DO <disk> ga izvršava (ime diska se kuca kao potvrda).",
                    "The plan is in RAM:install-plan.txt, the undo record in RAM:install-undo.txt. INSTALL DO <disk> carries it out (the disk's name is typed to confirm)."
                )
            );
        }
        return;
    }
    // Step 674: the disk's name, typed, is the yes.
    if !typed.is_some_and(|t| t.eq_ignore_ascii_case(d.name())) {
        println!(
            "{} INSTALL DO {}",
            tr(
                "Ništa nije zapisano. Da bi Instalacija ovo uradila, otkucaj ime diska:",
                "Nothing was written. To have the Installer do this, type the disk's name:"
            ),
            d.name()
        );
        return;
    }
    if whole {
        // Step 686: the kernel makes the new table only on an empty disk.
        if !d.parts().iter().all(|p| p.number == 0 && p.fs() == "unknown") {
            println!(
                "{}",
                tr(
                    "Ovaj disk ima particije. U ovoj verziji Neo pravi ceo disk samo od praznog: obriši particije u Windowsu (Upravljanje diskovima) ili gdisk-om. Ništa nije zapisano.",
                    "This disk has partitions. In this version Neo makes a whole disk only from an empty one: delete them in Windows (Disk Management) or with gdisk. Nothing was written."
                )
            );
            return;
        }
        println!(
            "{}",
            tr(
                "Instalacija pravi novu tabelu i EFI particiju, pa piše Neo (ne gasi računar):",
                "The Installer makes a new table and EFI partition, then writes Neo (do not switch off):"
            )
        );
        let mut line = neo_rt::lang::Txt::new();
        line.push("whole ");
        line.push(d.name());
        kernel_install(line.as_str(), "");
        return;
    }
    let (Some((at, size)), Some(e)) = (chosen, esp) else {
        println!(
            "{}",
            tr(
                "Instalacija pored drugog sistema traži GPT disk sa EFI particijom (UEFI). Ovaj disk je nema; INSTALL DO zato ne piše ništa.",
                "Installing beside another system needs a GPT disk with an EFI partition (UEFI). This disk has none, so INSTALL DO writes nothing."
            )
        );
        return;
    };
    println!(
        "{}",
        tr(
            "Instalacija još jednom proverava plan, pa piše na disk (ne gasi računar):",
            "The Installer checks the plan once more, then writes to the disk (do not switch off):"
        )
    );
    let mut line = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut line, format_args!("do {} {} {} {}", d.name(), at, size, e.number));
    let script = if d.windows() { WINDOWS_SCRIPT } else { "" };
    kernel_install(line.as_str(), script);
}

/// Hands `line` (and the Windows script) to the kernel's Installer and
/// prints its answer, in Serbian too (steps 674 to 681).
pub(crate) fn kernel_install(line: &str, script: &str) {
    let mut buf = [0u8; 16384];
    let n = line.len().min(255);
    buf[..n].copy_from_slice(&line.as_bytes()[..n]);
    // The script after one NUL; two NULs end it all.
    let k = script.len().min(buf.len() - n - 4);
    buf[n + 1..n + 1 + k].copy_from_slice(&script.as_bytes()[..k]);
    let text = hw_text(neo_rt::HW_INSTALL, &mut buf);
    for l in text.lines() {
        match l.strip_prefix("error ") {
            Some(e) => println!("{} {}", tr("Instalacija nije uradila ništa:", "The Installer did nothing:"), e),
            None => match KERNEL_LINES.iter().find(|p| p.0 == l) {
                Some((en, sr)) => println!("{}", tr(sr, en)),
                None => println!("{}", l),
            },
        }
    }
}

/// The kernel's Installer lines that matter most, in Serbian too (the rest
/// stays as the kernel said it).
const KERNEL_LINES: [(&str, &str); 9] = [
        (
            "Read back: every updated file's SHA-256 matches.",
            "Provera: SHA-256 svakog osveženog fajla se slaže.",
        ),
        (
            "Neo is not installed on this disk (INSTALL CHECK; INSTALL DO installs it)",
            "Neo nije instaliran na ovom disku (INSTALL CHECK; INSTALL DO ga instalira)",
        ),
        (
            "Neo is installed. Take the stick out and restart; the firmware starts Neo first. Windows: the firmware's boot menu (F11), or DUALBOOT WINDOWS from Neo.",
            "Neo je instaliran. Izvadi stik i restartuj; firmver prvo pokreće Neo. Windows: meni firmvera (F11) ili DUALBOOT WINDOWS iz Nea.",
        ),
        (
            "Neo is installed. Windows still starts by itself, as before. To start Neo: the firmware's boot menu (F11 on ASRock and ASUS, F12 or F8 elsewhere) and \"Neo Boing Platinum OS\", or in Neo DUALBOOT FIRST NEO to make Neo the default (DUALBOOT FIRST WINDOWS takes it back).",
            "Neo je instaliran. Windows se i dalje sam pokreće, kao ranije. Neo pokrećeš iz menija firmvera (F11 na ASRock i ASUS pločama, drugde F12 ili F8), stavka \"Neo Boing Platinum OS\", ili u Neo-u sa DUALBOOT FIRST NEO postaje podrazumevan (DUALBOOT FIRST WINDOWS vraća Windows).",
        ),
        (
            "Neo is not installed on this PC's disks (INSTALL PLAN, then INSTALL DO).",
            "Neo nije instaliran na diskovima ovog računara (INSTALL PLAN, pa INSTALL DO).",
        ),
        ("Neo is not installed on this disk.", "Neo nije instaliran na ovom disku."),
        ("UEFI: no Neo entry in the firmware's list.", "UEFI: Neo nije u spisku firmvera."),
        (
            "UEFI: not started by UEFI (the firmware's list cannot be read here).",
            "UEFI: sistem nije pokrenut preko UEFI-ja (spisak firmvera se ovde ne čita).",
        ),
        ("No Neo entry in the firmware's list.", "Neo nije u spisku firmvera."),
];

/// Lines of text, built in place.
struct Plan {
    buf: [u8; 2048],
    len: usize,
}

impl Plan {
    fn new() -> Self {
        Plan { buf: [0; 2048], len: 0 }
    }
    fn line(&mut self, head: &str, rest: core::fmt::Arguments) {
        let mut t = neo_rt::lang::Txt::new();
        t.push(head);
        let _ = core::fmt::Write::write_fmt(&mut t, rest);
        t.push("\n");
        let s = t.as_str().as_bytes();
        let k = s.len().min(self.buf.len() - self.len);
        self.buf[self.len..self.len + k].copy_from_slice(&s[..k]);
        self.len += k;
    }
    fn bytes(&self) -> &[u8] {
        &self.buf[..self.len]
    }
    fn lines(&self) -> core::str::Lines<'_> {
        core::str::from_utf8(self.bytes()).unwrap_or("").lines()
    }
}

/// The Windows script DUALBOOT SCRIPT writes (CRLF line ends). It only
/// adds an entry and remembers its id in Neo's own folder, so
/// `neo-dual-boot.cmd remove` takes it away again.
const WINDOWS_SCRIPT: &str = "@echo off\r
rem Neo Boing Platinum OS: start Neo without F11 (step 673, docs/INSTALLER.md).\r
rem Run as administrator. Windows' own boot files are never changed.\r
rem   neo-dual-boot.cmd          adds Neo (Windows boot menu or firmware list)\r
rem   neo-dual-boot.cmd restart  restarts into Neo once\r
rem   neo-dual-boot.cmd remove   takes the entry away again\r
net session >nul 2>&1 || (echo Please run this as administrator. & pause & exit /b 1)\r
mountvol S: /S >nul 2>&1\r
if not exist S:\\EFI\\neo\\grubx64.efi (\r
  echo Neo's boot files are not on the EFI partition yet: install Neo first.\r
  mountvol S: /D & exit /b 1\r
)\r
if /i \"%1\"==\"remove\" goto remove\r
if /i \"%1\"==\"restart\" goto restart\r
powershell -NoProfile -Command \"try { if (Confirm-SecureBootUEFI) { exit 1 } else { exit 0 } } catch { exit 0 }\"\r
set SB=%errorlevel%\r
for /f \"tokens=2 delims={}\" %%g in ('bcdedit /copy {bootmgr} /d \"Neo Boing Platinum OS\"') do set NEO={%%g}\r
if \"%NEO%\"==\"\" (echo bcdedit could not make the entry. & mountvol S: /D & exit /b 1)\r
set LOADER=\\EFI\\neo\\grubx64.efi\r
if exist S:\\EFI\\neo\\shimx64.efi set LOADER=\\EFI\\neo\\shimx64.efi\r
bcdedit /set %NEO% path %LOADER% >nul\r
echo %NEO%> S:\\EFI\\neo\\bcd-id.txt\r
if \"%SB%\"==\"1\" goto firmware\r
rem Secure Boot off: Neo in the Windows boot menu itself.\r
bcdedit /displayorder %NEO% /addlast >nul\r
bcdedit /timeout 5 >nul\r
echo Done: \"Neo Boing Platinum OS\" is in the Windows boot menu (5 seconds to choose).\r
goto end\r
:firmware\r
rem Secure Boot on: the Windows Boot Manager starts only Windows-signed\r
rem loaders, so Neo goes into the firmware's own list instead, and\r
rem \"neo-dual-boot.cmd restart\" restarts into it once.\r
bcdedit /set {fwbootmgr} displayorder %NEO% /addlast >nul\r
echo Done: Neo is in the firmware boot list. Restart into it: neo-dual-boot.cmd restart\r
goto end\r
:restart\r
set /p NEO=<S:\\EFI\\neo\\bcd-id.txt\r
bcdedit /set {fwbootmgr} bootsequence %NEO% >nul\r
mountvol S: /D\r
shutdown /r /t 0\r
exit /b 0\r
:remove\r
set /p NEO=<S:\\EFI\\neo\\bcd-id.txt\r
bcdedit /delete %NEO% >nul\r
del S:\\EFI\\neo\\bcd-id.txt\r
echo The Neo entry is gone; Windows boots as before.\r
:end\r
mountvol S: /D\r
";

/// DUALBOOT [SCRIPT] (step 673): the systems found and the ways to start
/// Neo without the firmware's boot key (F11, F8, F12).
pub fn dualboot(shell: &Shell, arg: &str) {
    let a = arg.trim();
    if a.eq_ignore_ascii_case("list") || a.eq_ignore_ascii_case("spisak") {
        uefi_list();
        return;
    }
    if a.eq_ignore_ascii_case("windows") {
        restart_into_windows();
        return;
    }
    // DUALBOOT MENU [NEO|CLASSIC|SWITCH] (step 806): the look of the Neo
    // loader's start menu, kept in the firmware (UEFI variable NeoStartMenu).
    let mut mw = a.split_whitespace();
    if mw.next().is_some_and(|x| x.eq_ignore_ascii_case("menu") || x.eq_ignore_ascii_case("meni")) {
        let w = mw.next().unwrap_or("");
        let want: &[u8] = if w.eq_ignore_ascii_case("neo") {
            b"menu neo"
        } else if w.eq_ignore_ascii_case("classic") || w.eq_ignore_ascii_case("klasicni") {
            b"menu classic"
        } else if w.eq_ignore_ascii_case("switch") || w.eq_ignore_ascii_case("prebaci") {
            b"menu switch"
        } else if w.is_empty() {
            b"menu"
        } else {
            println!("DUALBOOT MENU NEO | CLASSIC | SWITCH  (MENI NEO | KLASICNI | PREBACI)");
            return;
        };
        let mut buf = [0u8; 256];
        buf[..want.len()].copy_from_slice(want);
        let text = hw_text(neo_rt::HW_BOOT_WINDOWS, &mut buf);
        match text.trim().strip_prefix("menu ") {
            Some(look) => {
                let neo = look == "neo";
                println!(
                    "{} {}",
                    tr("Meni za start:", "Start menu:"),
                    if neo {
                        tr(
                            "Neo izgled (Dijana, Neo boje; taster K u meniju daje klasičan).",
                            "Neo look (Dijana, Neo colours; the C key in the menu gives the classic one).",
                        )
                    } else {
                        tr(
                            "klasičan, tekst kao GRUB (taster K u meniju vraća Neo izgled).",
                            "classic, text like GRUB (the C key in the menu brings the Neo look back).",
                        )
                    }
                    .as_str()
                );
                if w.is_empty() {
                    println!("DUALBOOT MENU NEO | CLASSIC | SWITCH");
                } else {
                    println!("{}", tr("Vidi se pri sledećem startu.", "It shows at the next start."));
                }
            }
            None => println!(
                "{} {}",
                tr("Izgled menija nije promenjen:", "The menu's look was not changed:"),
                text.trim().strip_prefix("error ").unwrap_or(text.trim())
            ),
        }
        return;
    }
    // DUALBOOT KEEP [ON|OFF] (step 687): Neo stays first after Windows
    // updates. Kept in ENVARC:dualboot; checked at every start.
    let mut kw = a.split_whitespace();
    if kw.next().is_some_and(|x| x.eq_ignore_ascii_case("keep") || x.eq_ignore_ascii_case("cuvaj")) {
        match kw.next() {
            Some(w) if w.eq_ignore_ascii_case("on") || w.eq_ignore_ascii_case("da") => {
                crate::setenv("save dualboot keep");
                println!(
                    "{}",
                    tr(
                        "DUALBOOT KEEP uključen: pri svakom startu Neo proverava da je prvi u spisku firmvera i vraća se na prvo mesto ako ga je Windows update pomerio.",
                        "DUALBOOT KEEP on: at every start Neo checks that it is first in the firmware's list and goes back to first place if a Windows update moved it."
                    )
                );
                keep_neo_first(true);
            }
            Some(w) if w.eq_ignore_ascii_case("off") || w.eq_ignore_ascii_case("ne") => {
                crate::setenv("save dualboot off");
                println!(
                    "{}",
                    tr(
                        "DUALBOOT KEEP isključen: redosled ostaje kako ga firmver ili Windows postave.",
                        "DUALBOOT KEEP off: the order stays as the firmware or Windows sets it."
                    )
                );
            }
            _ => {
                let on = crate::var_text("dualboot").is_some_and(|t| t.trim().eq_ignore_ascii_case("keep"));
                println!(
                    "DUALBOOT KEEP: {} (DUALBOOT KEEP ON | OFF)",
                    if on { tr("uključen", "on") } else { tr("isključen", "off") }.as_str()
                );
                keep_neo_first(true);
            }
        }
        return;
    }
    // DUALBOOT FIRST NEO|WINDOWS (step 683): which system the firmware starts
    // by itself. Windows first keeps BitLocker's measurements as Windows
    // expects them; Neo first shows Neo's menu (no Windows row since 2026-12-27:
    // Windows started from it asks for the BitLocker key).
    let mut w = a.split_whitespace();
    if w.next().is_some_and(|x| x.eq_ignore_ascii_case("first") || x.eq_ignore_ascii_case("prvi")) {
        let which = w.next().unwrap_or("");
        let neo = which.eq_ignore_ascii_case("neo");
        if !neo && !which.eq_ignore_ascii_case("windows") {
            println!("DUALBOOT FIRST NEO | WINDOWS");
            return;
        }
        let mut buf = [0u8; 256];
        let ask: &[u8] = if neo { b"first neo" } else { b"first windows" };
        buf[..ask.len()].copy_from_slice(ask);
        let text = hw_text(neo_rt::HW_BOOT_WINDOWS, &mut buf);
        match text.trim().strip_prefix("first ") {
            Some(n) => println!(
                "{} Boot{} {}",
                tr("Firmver sad prvo pokreće", "The firmware now starts first"),
                n,
                if neo { "(Neo)" } else { "(Windows)" }
            ),
            None => println!(
                "{} {}",
                tr("Redosled nije promenjen:", "The order was not changed:"),
                text.trim().strip_prefix("error ").unwrap_or(text.trim())
            ),
        }
        return;
    }
    if arg.trim().eq_ignore_ascii_case("script") {
        // On a stick when one is in (to carry to Windows), else DH0:.
        let name =
            if crate::writable(crate::VOLUMES[4].1) { "usb0:neo-dual-boot.cmd" } else { "dh0:neo-dual-boot.cmd" };
        if !shell.put(name, WINDOWS_SCRIPT.as_bytes()) {
            return;
        }
        println!(
            "{} {} ({} {}). {}",
            tr("Windows skripta je u", "The Windows script is in"),
            name,
            WINDOWS_SCRIPT.len(),
            tr("bajtova", "bytes"),
            tr(
                "U Windowsu: desni klik > Pokreni kao administrator. \"remove\" je vraća.",
                "In Windows: right click > Run as administrator. \"remove\" takes it back."
            )
        );
        return;
    }
    let mut disks = [Disk::default(); MAX_DISKS];
    let n = disk_map(&mut disks);
    println!("{}", tr("Sistemi na ovom računaru (DUALBOOT):", "Systems on this computer (DUALBOOT):"));
    let mut any = false;
    for d in &disks[..n] {
        for (num, what) in d.esp[..d.esps].iter().map(|e| (e.0, word(&e.1))) {
            any = true;
            let (sr, en) = match what {
                "windows" => (
                    "Windows Boot Manager (\\EFI\\Microsoft\\Boot\\bootmgfw.efi)",
                    "Windows Boot Manager (\\EFI\\Microsoft\\Boot\\bootmgfw.efi)",
                ),
                "neo" => ("Neo (\\EFI\\neo\\)", "Neo (\\EFI\\neo\\)"),
                _ => ("Linux", "Linux"),
            };
            let folder = what.strip_prefix("linux:").unwrap_or("");
            let sep = if folder.is_empty() { "" } else { " " };
            println!("  {} {} EFI {}: {}{}{}", d.name(), tr("particija", "partition"), num, tr(sr, en), sep, folder);
        }
        if d.esps == 0 && d.windows() {
            any = true;
            println!(
                "  {}: {}",
                d.name(),
                tr(
                    "Windows (po particijama; EFI se nije dala pročitati)",
                    "Windows (by its partitions; the EFI one could not be read)"
                )
            );
        }
    }
    if !any {
        println!("  {}", tr("nijedan drugi sistem nije nađen", "no other system found"));
    }
    println!("{}", tr("Kako se Neo pokreće bez F11:", "How Neo starts without F11:"));
    println!(
        "  1. {}",
        tr(
            "Neo prvi u UEFI redu: Windows pokreće firmver (F11 ili DUALBOOT WINDOWS), da BitLocker ne traži ključ. Ako ga Windows update pomeri, Neo to vidi i nudi popravku.",
            "Neo first in the UEFI order: the firmware starts Windows (F11 or DUALBOOT WINDOWS), so BitLocker does not ask for its key. If a Windows update moves it, Neo notices and offers to fix it."
        )
    );
    println!(
        "  2. {}",
        tr(
            "Neo u Windows boot meniju (bcdedit): samo kad je Secure Boot isključen; Windows Boot Manager pokreće samo programe koje je Microsoft potpisao za Windows.",
            "Neo in the Windows boot menu (bcdedit): only with Secure Boot off; the Windows Boot Manager starts only loaders Microsoft signed for Windows."
        )
    );
    println!(
        "  3. {}",
        tr(
            "\"Restartuj u Neo\" iz Windowsa: bcdedit /set {fwbootmgr} bootsequence (jednom, radi i sa Secure Boot-om).",
            "\"Restart into Neo\" from Windows: bcdedit /set {fwbootmgr} bootsequence (once, works with Secure Boot too)."
        )
    );
    println!(
        "{}",
        tr(
            "DUALBOOT SCRIPT piše neo-dual-boot.cmd (USB0: ili DH0:) koji sam bira 2 ili 1+3. Linux: GRUB ga sam nađe (os-prober), a Neo meni nudi Linux.",
            "DUALBOOT SCRIPT writes neo-dual-boot.cmd (USB0: or DH0:), which picks 2, or 1 and 3, by itself. Linux: GRUB finds it (os-prober), and Neo's menu offers Linux."
        )
    );
}

/// DUALBOOT LIST (step 682): the firmware's own boot list, as `efibootmgr`
/// or `bcdedit /enum firmware` show it, read through UEFI's runtime services.
fn uefi_list() {
    let mut buf = [0u8; 8192];
    let text = hw_text(neo_rt::HW_UEFI_LIST, &mut buf);
    let mut lines = text.lines();
    let Some(head) = lines.next().filter(|h| h.starts_with("uefi")) else {
        println!(
            "{}",
            tr(
                "Neo nije pokrenut preko UEFI-ja (BIOS, ili QEMU sa -kernel): spisak firmvera se ne može pročitati.",
                "Neo was not started by UEFI (BIOS, or QEMU's -kernel): the firmware's list cannot be read."
            )
        );
        return;
    };
    let field = |k: &str| head.split(' ').find_map(|w| w.strip_prefix(k)).unwrap_or("?");
    println!(
        "{} Secure Boot: {}; {}: {}",
        tr("UEFI spisak za pokretanje.", "The UEFI boot list."),
        field("secure="),
        tr("sledeći put jednom", "next time once"),
        field("next=")
    );
    for l in lines {
        if let Some(e) = l.strip_prefix("error ") {
            println!("  {}", e);
            continue;
        }
        let Some(rest) = l.strip_prefix("entry ") else { continue };
        let mut w = rest.splitn(4, ' ');
        let (num, place, on, tail) =
            (w.next().unwrap_or("?"), w.next().unwrap_or("0"), w.next().unwrap_or("?"), w.next().unwrap_or(""));
        let (name, file) = tail.split_once('\t').unwrap_or((tail, ""));
        let place = if place == "0" {
            tr("van reda", "not in order")
        } else {
            let mut t = neo_rt::lang::Txt::new();
            t.push(place);
            t.push(".");
            t
        };
        println!(
            "  Boot{}  {:>10}  {}{}{}{}",
            num,
            place.as_str(),
            name,
            if file.is_empty() { "" } else { "  " },
            file,
            if on == "off" { tr("  (isključen)", "  (off)") } else { neo_rt::lang::Txt::new() }.as_str()
        );
    }
}

/// Step 687: puts Neo back first in the firmware's boot order when
/// something (a Windows update, usually) moved it. Quiet when Neo was not
/// started by UEFI or is not installed, unless `say` (DUALBOOT KEEP).
pub fn keep_neo_first(say: bool) {
    let mut buf = [0u8; 8192];
    let text = hw_text(neo_rt::HW_UEFI_LIST, &mut buf);
    if !text.starts_with("uefi") {
        if say {
            println!(
                "{}",
                tr(
                    "Neo nije pokrenut preko UEFI-ja: nema šta da se proveri.",
                    "Neo was not started by UEFI: nothing to check."
                )
            );
        }
        return;
    }
    let mut neo_place = None;
    for l in text.lines() {
        let Some(rest) = l.strip_prefix("entry ") else { continue };
        let mut w = rest.splitn(4, ' ');
        let (_, place, _, tail) = (w.next(), w.next().unwrap_or("0"), w.next(), w.next().unwrap_or(""));
        if tail.split('\t').next() == Some(NEO_ENTRY) {
            neo_place = Some(place.parse::<u32>().unwrap_or(0));
        }
    }
    match neo_place {
        None => {
            if say {
                println!(
                    "{}",
                    tr(
                        "Neo nije u spisku firmvera (INSTALL CHECK).",
                        "Neo is not in the firmware's list (INSTALL CHECK)."
                    )
                );
            }
        }
        Some(1) => {
            if say {
                println!("{}", tr("Neo je prvi u spisku firmvera.", "Neo is first in the firmware's list."));
            }
        }
        Some(p) => {
            let mut b = [0u8; 256];
            b[..9].copy_from_slice(b"first neo");
            let r = hw_text(neo_rt::HW_BOOT_WINDOWS, &mut b);
            if r.trim().starts_with("first ") {
                println!(
                    "{} {}{}",
                    tr("DUALBOOT KEEP: Neo je bio pomeren (mesto", "DUALBOOT KEEP: Neo had been moved (place"),
                    p,
                    tr("); sada je opet prvi.", "); it is first again.")
                );
            } else {
                println!("DUALBOOT KEEP: {}", r.trim().strip_prefix("error ").unwrap_or(r.trim()));
            }
        }
    }
}

/// The firmware entry's name (the kernel's `ENTRY_NAME`).
const NEO_ENTRY: &str = "Neo Boing Platinum OS";

/// RESTART BIOS: asks the firmware to open its settings at the next start.
/// Where it cannot, the key to hold is said; the restart comes either way.
pub fn ask_bios_setup() {
    let mut buf = [0u8; 256];
    buf[..5].copy_from_slice(b"setup");
    let text = hw_text(neo_rt::HW_BOOT_WINDOWS, &mut buf);
    if text.trim() == "setup" {
        println!("{}", tr("Sledeći start otvara BIOS podešavanja.", "The next start opens the BIOS settings."));
    } else {
        println!(
            "{} {}",
            tr("BIOS se ne otvara sam:", "The BIOS does not open by itself:"),
            text.trim().strip_prefix("error ").unwrap_or(text.trim())
        );
        println!(
            "{}",
            tr(
                "Pritiskaj F2 ili Del čim se ekran zacrni.",
                "Press F2 or Del again and again as soon as the screen goes black."
            )
        );
        neo_rt::sleep(400);
    }
}

/// DUALBOOT WINDOWS (step 683): restart into Windows once (BootNext), the
/// way Windows' "Restart into Neo" works the other way round.
fn restart_into_windows() {
    let mut buf = [0u8; 256];
    let text = hw_text(neo_rt::HW_BOOT_WINDOWS, &mut buf);
    match text.trim().strip_prefix("next ") {
        Some(n) => {
            println!(
                "{} Boot{}. {}",
                tr("Sledeći start jednom: Windows,", "Next start, once: Windows,"),
                n,
                tr("Restartujem kroz firmver...", "Restarting through the firmware...")
            );
            let _ = neo_rt::restart_full(KEYBOARD);
        }
        None => println!(
            "{} {}",
            tr("Ne mogu da restartujem u Windows:", "Cannot restart into Windows:"),
            text.trim().strip_prefix("error ").unwrap_or(text.trim())
        ),
    }
}

/// `RENEWAL` (SR `OBNOVA`, step 279, Renewal the Grunch way): one place,
/// one button. Without a word it shows what the update file on a stick
/// would bring before anything is written: the installed version and the
/// new one, *What is new* in plain words (System, Programs, Drivers), the
/// files that change and how much travels (a differential file carries
/// only the changes, step 280), and the earlier version kept to go back
/// to (step 342). `RENEWAL DO` updates (as `INSTALL UPDATE FLASH`),
/// `RENEWAL BACK` goes back (and forward again), `RENEWAL DETAILS` adds
/// the files that stay the same.
///
/// Inspired by: Grunch (MorphOS, around 2012), Software Update (Mac OS X
/// 10.0, 2001), ChromeOS A/B updates (2010s).
pub fn renewal(arg: &str) {
    let mut words = arg.split_whitespace();
    let first = words.next().unwrap_or("");
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    if is("do", "uradi") || is("update", "osvezi") {
        println!(
            "{}",
            tr(
                "Obnova: osvežavam Neo sa fleša (ne gasi računar).",
                "Renewal: updating Neo from the flash stick (do not switch off)."
            )
        );
        kernel_install("update flash", "");
        return;
    }
    if is("back", "nazad") {
        let mut line = neo_rt::lang::Txt::new();
        line.push("back");
        if let Some(d) = words.next() {
            line.push(" ");
            line.push(d);
        }
        kernel_install(line.as_str(), "");
        return;
    }
    if !first.is_empty() && !is("details", "detalji") {
        println!(
            "{}",
            tr(
                "OBNOVA [DETALJI] pokazuje šta donosi fajl za osvežavanje na flešu; OBNOVA URADI osvežava, OBNOVA NAZAD vraća raniju verziju.",
                "RENEWAL [DETAILS] shows what the update file on a flash stick brings; RENEWAL DO updates, RENEWAL BACK returns to the earlier version."
            )
        );
        return;
    }
    let details = !first.is_empty();
    let mut buf = [0u8; 16384];
    let line: &str = if matches!(crate::dos_lang(), 2 | 3) { "renewal sr" } else { "renewal en" };
    buf[..line.len()].copy_from_slice(line.as_bytes());
    let text = hw_text(neo_rt::HW_INSTALL, &mut buf);
    if let Some(e) = text.lines().find_map(|l| l.strip_prefix("error ")) {
        println!("{} {}", tr("Obnova ne može da pročita fajl:", "Renewal cannot read the file:"), e);
        return;
    }
    let get =
        |key: &str| text.lines().find_map(|l| l.strip_prefix("v ").and_then(|r| r.strip_prefix(key)).map(str::trim));
    println!("{}", tr("Obnova (Renewal)", "Renewal"));
    println!("{}", tr("================", "======="));
    let disk = get("disk ").unwrap_or("-");
    if disk == "-" {
        println!(
            "{}",
            tr(
                "Neo nije instaliran na disku ovog računara; Obnova osvežava instalirani Neo (INSTALL PLAN, pa INSTALL DO).",
                "Neo is not installed on this PC's disk; Renewal refreshes an installed Neo (INSTALL PLAN, then INSTALL DO)."
            )
        );
    } else {
        println!("{} {}: {}", tr("Instaliran na", "Installed on"), disk, get("installed ").unwrap_or("-"));
    }
    println!("{} {}", tr("Sada radi:", "Running now:"), get("running ").unwrap_or("-"));
    if let Some(k) = text.lines().find_map(|l| l.strip_prefix("k ")) {
        println!("{} {}", tr("Ranija verzija čuvana za povratak:", "Earlier version kept to go back to:"), k);
    }
    let file = get("file ").unwrap_or("-");
    if file == "-" {
        println!(
            "{}",
            tr(
                "Na flešu nema fajla za osvežavanje (neo-update.tar ili neo-update-delta.tar na FAT32 ili exFAT stiku; MOUNT ga pokazuje).",
                "No update file on a flash stick (neo-update.tar or neo-update-delta.tar on a FAT32 or exFAT stick; MOUNT shows it)."
            )
        );
        return;
    }
    println!("{} {}", tr("Fajl:", "File:"), file);
    println!("{} {}", tr("Nova verzija:", "New version:"), get("new ").unwrap_or("-"));
    let news: neo_rt::lang::Txt = {
        let mut t = neo_rt::lang::Txt::new();
        for l in text.lines().filter_map(|l| l.strip_prefix("n ")) {
            t.push(l);
            t.push("\n");
        }
        t
    };
    if !news.as_str().is_empty() {
        println!();
        println!("{}", tr("Šta je novo:", "What is new:"));
        for l in news.as_str().lines() {
            println!("  {}", l);
        }
    }
    println!();
    let (mut changes, mut travels, mut full) = (0, 0u64, 0u64);
    for l in text.lines().filter_map(|l| l.strip_prefix("f ")) {
        let mut w = l.split_whitespace();
        let (Some(name), Some(state), Some(kib), Some(delta)) = (w.next(), w.next(), w.next(), w.next()) else {
            continue;
        };
        let kib: u64 = kib.parse().unwrap_or(0);
        let delta: u64 = delta.parse().unwrap_or(0);
        let same = state == "same";
        if !same {
            changes += 1;
            full += kib;
            travels += if delta > 0 { delta } else { kib };
        }
        if same && !details {
            continue;
        }
        let how = if same {
            tr("isto", "same")
        } else if delta > 0 {
            tr("menja se, stiže samo razlika", "changes, only the difference travels")
        } else {
            tr("menja se", "changes")
        };
        if delta > 0 && !same {
            println!("  {:<20} {:>7} KiB  {} ({} KiB)", name, kib, how, delta);
        } else {
            println!("  {:<20} {:>7} KiB  {}", name, kib, how);
        }
    }
    if changes == 0 {
        println!(
            "{}",
            tr(
                "Instalirani Neo je već ova verzija: nema šta da se osveži.",
                "The installed Neo is already this version: nothing to update."
            )
        );
        return;
    }
    println!(
        "{} {} ({} {} KiB {} {} KiB).",
        tr("Menja se fajlova:", "Files that change:"),
        changes,
        tr("stiže", "travelling"),
        travels,
        tr("od", "of"),
        full
    );
    println!(
        "{}",
        tr(
            "[ Osveži ]  OBNOVA URADI (Neo › Obnova › Osveži). Tvoji fajlovi na DH0: i podešavanja u ENVARC: ostaju; ranija verzija se čuva za OBNOVA NAZAD.",
            "[ Update ]  RENEWAL DO (Neo › Renewal › Update). Your files on DH0: and your settings in ENVARC: stay; the earlier version is kept for RENEWAL BACK."
        )
    );
}

/// DRIVERS TRY <vvvv:dddd> NATIVE|LINUX and DRIVERS BACK <vvvv:dddd> (step
/// 1270, first part): the choice per device is kept in ENVARC:
/// (`drv_<id>`, the one before in `drvold_<id>`), a test for the
/// device's kind runs at once, and *Go back* is one command. Until the
/// Linux driver domain (1263) is there the native driver keeps running;
/// the kernel reads the choice when there are two to pick from.
/// Inspired by: Ubuntu's *Additional Drivers* (2008), Windows *Roll Back
/// Driver* (Windows XP, 2001).
fn driver_try(devs: &[Option<Dev>], w: &str, rest: &str) {
    let back = w.eq_ignore_ascii_case("back") || w.eq_ignore_ascii_case("nazad");
    let (id, kind) = rest.split_once(' ').map_or((rest, ""), |(a, b)| (a, b.trim()));
    let parse = |t: &str| u32::from_str_radix(t, 16).ok();
    let found = id
        .split_once(':')
        .and_then(|(v, d)| Some((parse(v)?, parse(d)?)))
        .and_then(|(v, dv)| devs.iter().flatten().find(|d| d.vendor == v && d.device == dv));
    let Some(d) = found else {
        println!(
            "{}",
            tr(
                "DRIVERS TRY <vvvv:dddd> NATIVE|LINUX ili DRIVERS BACK <vvvv:dddd>; brojeve daje DRIVERS MAP.",
                "DRIVERS TRY <vvvv:dddd> NATIVE|LINUX or DRIVERS BACK <vvvv:dddd>; DRIVERS MAP gives the numbers."
            )
        );
        return;
    };
    let mut key = neo_rt::lang::Txt::new();
    let mut before = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut key, format_args!("drv_{:04x}{:04x}", d.vendor, d.device));
    let _ = core::fmt::Write::write_fmt(&mut before, format_args!("drvold_{:04x}{:04x}", d.vendor, d.device));
    let now = crate::looks::now_text(key.as_str().as_bytes());
    if back {
        let old = crate::looks::now_text(before.as_str().as_bytes());
        let old = if old.is_empty() || old.eq_ignore_ascii_case("none") { "native" } else { old };
        crate::looks::keep(key.as_str(), old);
        println!("{:04x}:{:04x}: {} {}", d.vendor, d.device, tr("nazad na", "back to"), old);
        return;
    }
    let pick = if kind.eq_ignore_ascii_case("linux") {
        "linux"
    } else if kind.eq_ignore_ascii_case("native") || kind.eq_ignore_ascii_case("svoj") {
        "native"
    } else {
        println!("DRIVERS TRY {} NATIVE|LINUX", id);
        return;
    };
    let (mark, _, _) = verdict(d);
    if pick == "native" && !matches!(mark, Mark::Works) {
        println!(
            "{:04x}:{:04x}: {}",
            d.vendor,
            d.device,
            tr("Neo još nema svoj drajver za ovaj uređaj.", "Neo has no native driver for this device yet.")
        );
        return;
    }
    crate::looks::keep(before.as_str(), if now.is_empty() { "none" } else { now });
    crate::looks::keep(key.as_str(), pick);
    println!("{:04x}:{:04x}: {} {}", d.vendor, d.device, tr("izabrano:", "chosen:"), pick);
    if pick == "linux" {
        println!(
            "{}",
            tr(
                "Linux domen (1263) još nije tu: do tada radi Neo-ov drajver, izbor je zapamćen.",
                "The Linux domain (1263) is not there yet: until then Neo's driver runs, the choice is kept."
            )
        );
    }
    // A test for the device's kind, at once.
    let test = match d.class >> 16 {
        0x01 => ("mount", "MOUNT"),
        0x02 => ("net", "NET"),
        0x04 => ("sound", "SOUND"),
        0x0C => ("usb", "USB"),
        0x03 => ("gfx", "GFX"),
        _ => ("", ""),
    };
    if !test.0.is_empty() {
        crate::bridges::queue(test.0);
        println!("{} {}", tr("Proba odmah:", "Test now:"), test.1);
    }
    println!("{} DRIVERS BACK {}", tr("Ne valja? Nazad:", "Not right? Back:"), id);
}
