//! CPU profiles (step 495): what the processor's FPU/vector unit and MMU
//! can do, read with CPUID, and which optimisation profile of Neo Boing
//! Platinum OS Lite fits it (docs/CPU-PROFILES.md).
//!
//! Three profiles, after the x86-64 micro-architecture levels that GCC,
//! LLVM and glibc agreed on (2020):
//! - Base AMD64 (x86-64-v1): x87, MMX, SSE, SSE2, NX if present. The
//!   minimum (Athlon 64 X2, Core 2). Everything must work here.
//! - Middle (x86-64-v2): adds SSE3, SSSE3, SSE4.1/4.2, POPCNT, CMPXCHG16B.
//! - Zen 2 / Intel 10th gen class (x86-64-v3): adds AVX, AVX2, FMA3, F16C,
//!   BMI1/2, LZCNT, MOVBE. AVX-512 (Ice Lake, Zen 4) is noted on top.
//!
//! This step only reads and reports: nothing is switched on, so no
//! processor can fail here. A missing feature is a "no", never a crash.
//! Switching features on, each with its CPUID check and fallback, are the
//! steps 496-503 in the document.

use alloc::string::String;

/// One feature: its name and whether the processor has it.
type Row = (&'static str, bool);

/// What CPUID says, in plain bits.
pub struct Features {
    pub vendor: [u8; 12],
    // FPU and vector unit
    pub x87: bool,
    pub mmx: bool,
    pub sse: bool,
    pub sse2: bool,
    pub sse3: bool,
    pub ssse3: bool,
    pub sse41: bool,
    pub sse42: bool,
    pub sse4a: bool,
    pub popcnt: bool,
    pub cx16: bool,
    pub lahf: bool,
    pub avx: bool,
    pub avx2: bool,
    pub fma: bool,
    pub f16c: bool,
    pub bmi1: bool,
    pub bmi2: bool,
    pub lzcnt: bool,
    pub movbe: bool,
    pub avx512f: bool,
    pub xsave: bool,
    pub osxsave: bool,
    pub now3d: bool,
    pub now3d_ext: bool,
    pub aes: bool,
    pub pclmul: bool,
    pub sha: bool,
    pub rdrand: bool,
    // MMU and protection
    pub nx: bool,
    pub pge: bool,
    pub pat: bool,
    pub page_1g: bool,
    pub pcid: bool,
    pub invpcid: bool,
    pub smep: bool,
    pub smap: bool,
    pub umip: bool,
    pub pku: bool,
    pub fsgsbase: bool,
    pub clflush: bool,
    pub clflushopt: bool,
    pub phys_bits: u8,
    pub virt_bits: u8,
    // Virtualisation and memory encryption
    pub vmx: bool,
    pub svm: bool,
    pub sme: bool,
    pub sev: bool,
    pub hypervisor: bool,
}

/// The optimisation profile (docs/CPU-PROFILES.md).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Profile {
    /// Not even x86-64-v1 (should not happen on a 64-bit PC).
    Below,
    Base,
    Middle,
    Zen2Intel10,
}

impl Profile {
    pub fn name(self) -> &'static str {
        match self {
            Profile::Below => "below Base AMD64 (missing SSE2 or CMOV; not supported)",
            Profile::Base => "Base AMD64 (x86-64-v1)",
            Profile::Middle => "Middle (x86-64-v2)",
            Profile::Zen2Intel10 => "Zen 2 / Intel 10th gen class (x86-64-v3)",
        }
    }
}

#[cfg(target_arch = "x86_64")]
fn bit(v: u32, n: u32) -> bool {
    v >> n & 1 != 0
}

impl Features {
    /// Reads CPUID. Leaves the processor does not have read as zero.
    #[cfg(target_arch = "x86_64")]
    pub fn read() -> Features {
        use core::arch::x86_64::{__cpuid, __cpuid_count};
        let l0 = __cpuid(0);
        let max = l0.eax;
        let mut vendor = [0u8; 12];
        vendor[0..4].copy_from_slice(&l0.ebx.to_le_bytes());
        vendor[4..8].copy_from_slice(&l0.edx.to_le_bytes());
        vendor[8..12].copy_from_slice(&l0.ecx.to_le_bytes());
        let (c1, d1) = if max >= 1 {
            let r = __cpuid(1);
            (r.ecx, r.edx)
        } else {
            (0, 0)
        };
        let (b7, c7) = if max >= 7 {
            let r = __cpuid_count(7, 0);
            (r.ebx, r.ecx)
        } else {
            (0, 0)
        };
        let emax = __cpuid(0x8000_0000).eax;
        let (ce, de) = if emax >= 0x8000_0001 {
            let r = __cpuid(0x8000_0001);
            (r.ecx, r.edx)
        } else {
            (0, 0)
        };
        let addr = if emax >= 0x8000_0008 { __cpuid(0x8000_0008).eax } else { 0 };
        let amd = &vendor == b"AuthenticAMD" || &vendor == b"HygonGenuine";
        // AMD memory encryption leaf; Intel has no such leaf there.
        let enc = if amd && emax >= 0x8000_001F { __cpuid(0x8000_001F).eax } else { 0 };
        Features {
            vendor,
            x87: bit(d1, 0),
            mmx: bit(d1, 23),
            sse: bit(d1, 25),
            sse2: bit(d1, 26),
            sse3: bit(c1, 0),
            ssse3: bit(c1, 9),
            sse41: bit(c1, 19),
            sse42: bit(c1, 20),
            sse4a: bit(ce, 6),
            popcnt: bit(c1, 23),
            cx16: bit(c1, 13),
            lahf: bit(ce, 0),
            avx: bit(c1, 28),
            avx2: bit(b7, 5),
            fma: bit(c1, 12),
            f16c: bit(c1, 29),
            bmi1: bit(b7, 3),
            bmi2: bit(b7, 8),
            lzcnt: bit(ce, 5),
            movbe: bit(c1, 22),
            avx512f: bit(b7, 16),
            xsave: bit(c1, 26),
            osxsave: bit(c1, 27),
            // 3DNow! bits are AMD-only; Intel uses bit 31 for nothing here.
            now3d: amd && bit(de, 31),
            now3d_ext: amd && bit(de, 30),
            aes: bit(c1, 25),
            pclmul: bit(c1, 1),
            sha: bit(b7, 29),
            rdrand: bit(c1, 30),
            nx: bit(de, 20),
            pge: bit(d1, 13),
            pat: bit(d1, 16),
            page_1g: bit(de, 26),
            pcid: bit(c1, 17),
            invpcid: bit(b7, 10),
            smep: bit(b7, 7),
            smap: bit(b7, 20),
            umip: bit(c7, 2),
            pku: bit(c7, 3),
            fsgsbase: bit(b7, 0),
            clflush: bit(d1, 19),
            clflushopt: bit(b7, 23),
            phys_bits: (addr & 0xFF) as u8,
            virt_bits: (addr >> 8 & 0xFF) as u8,
            vmx: bit(c1, 5),
            svm: amd && bit(ce, 2),
            sme: bit(enc, 0),
            sev: bit(enc, 1),
            hypervisor: bit(c1, 31),
        }
    }

    /// The profile this processor fits (each level needs all of the one below).
    pub fn profile(&self) -> Profile {
        let v1 = self.x87 && self.mmx && self.sse && self.sse2;
        let v2 = v1 && self.sse3 && self.ssse3 && self.sse41 && self.sse42 && self.popcnt && self.cx16 && self.lahf;
        let v3 = v2
            && self.avx
            && self.avx2
            && self.fma
            && self.f16c
            && self.bmi1
            && self.bmi2
            && self.lzcnt
            && self.movbe
            && self.xsave;
        if v3 {
            Profile::Zen2Intel10
        } else if v2 {
            Profile::Middle
        } else if v1 {
            Profile::Base
        } else {
            Profile::Below
        }
    }

    fn fpu_rows(&self) -> [Row; 16] {
        [
            ("x87", self.x87),
            ("MMX", self.mmx),
            ("SSE2", self.sse2),
            ("SSE3", self.sse3),
            ("SSSE3", self.ssse3),
            ("SSE4.1", self.sse41),
            ("SSE4.2", self.sse42),
            ("POPCNT", self.popcnt),
            ("AVX", self.avx),
            ("AVX2", self.avx2),
            ("FMA3", self.fma),
            ("F16C", self.f16c),
            ("BMI2", self.bmi2),
            ("AVX-512F", self.avx512f),
            ("AES", self.aes),
            ("SHA", self.sha),
        ]
    }

    fn mmu_rows(&self) -> [Row; 10] {
        [
            ("NX", self.nx),
            ("global pages", self.pge),
            ("PAT", self.pat),
            ("1 GB pages", self.page_1g),
            ("PCID", self.pcid),
            ("INVPCID", self.invpcid),
            ("SMEP", self.smep),
            ("SMAP", self.smap),
            ("UMIP", self.umip),
            ("PKU", self.pku),
        ]
    }
}

/// "AVX2 yes, FMA3 no, ..." for a list of rows.
fn yes_no(rows: &[Row]) -> String {
    let mut s = String::new();
    for (i, (name, on)) in rows.iter().enumerate() {
        if i > 0 {
            s.push_str(", ");
        }
        s.push_str(name);
        s.push_str(if *on { " yes" } else { " no" });
    }
    s
}

/// The boot log's lines (BOOTLOG cpu shows them again).
pub fn boot_lines(f: &Features) -> [String; 3] {
    let vendor = core::str::from_utf8(&f.vendor).unwrap_or("?");
    [
        alloc::format!("CPU profile: {} on {}.", f.profile().name(), vendor),
        alloc::format!("CPU FPU: {}.", yes_no(&f.fpu_rows())),
        alloc::format!(
            "CPU MMU: {}; {}-bit virtual, {}-bit physical addresses.",
            yes_no(&f.mmu_rows()),
            f.virt_bits,
            f.phys_bits
        ),
    ]
}

/// What Neo DOS's PROFILE shows: the profile, every feature, what
/// Fortress uses today and the fallback for each missing one.
pub fn listing(f: &Features) -> String {
    let mut s = String::new();
    for l in boot_lines(f) {
        s.push_str(&l);
        s.push('\n');
    }
    s.push_str(&alloc::format!(
        "CPU extras: SSE4a {}, CMPXCHG16B {}, LZCNT {}, MOVBE {}, XSAVE {}, 3DNow! {}, CLFLUSHOPT {}, FSGSBASE {}, RDRAND {}.\n",
        yn(f.sse4a),
        yn(f.cx16),
        yn(f.lzcnt),
        yn(f.movbe),
        yn(f.xsave),
        yn(f.now3d),
        yn(f.clflushopt),
        yn(f.fsgsbase),
        yn(f.rdrand)
    ));
    s.push_str(&alloc::format!(
        "CPU virtualisation: AMD-V {}, VT-x {}, SME {}, SEV {}{}.\n",
        yn(f.svm),
        yn(f.vmx),
        yn(f.sme),
        yn(f.sev),
        if f.hypervisor { " (Neo runs inside a virtual machine)" } else { "" }
    ));
    s.push_str(
        "Fortress uses today: integer code and software floating point, 2 MB kernel pages, PAT write-combining.\n",
    );
    s.push_str("Switched on later, each only when CPUID says yes (docs/CPU-PROFILES.md, steps 496-503):\n");
    let later: [(&str, bool, &str); 8] = [
        ("SSE2 registers saved per thread (FXSAVE)", f.sse2, "software floating point, as today"),
        ("NX for program data and stacks", f.nx, "pages stay executable, as today"),
        ("global kernel pages", f.pge, "the TLB is flushed on every switch, as today"),
        ("PCID", f.pcid, "a full TLB flush on a switch (Zen 2 has no PCID)"),
        ("SMEP and SMAP", f.smep && f.smap, "page bits alone protect the kernel"),
        ("1 GB pages for the kernel map", f.page_1g, "2 MB pages, as today"),
        ("AVX/AVX2 state (XSAVE)", f.avx2 && f.xsave, "SSE2 code paths"),
        ("FMA3 in the vector library", f.fma, "a multiply and an add"),
    ];
    for (what, have, fallback) in later {
        if have {
            s.push_str(&alloc::format!("  {}: ready\n", what));
        } else {
            s.push_str(&alloc::format!("  {}: not here, fallback: {}\n", what, fallback));
        }
    }
    if f.now3d {
        s.push_str("3DNow! is here but never used: AMD dropped it after 2010 (Zen has none).\n");
    }
    s
}

fn yn(b: bool) -> &'static str {
    if b {
        "yes"
    } else {
        "no"
    }
}
