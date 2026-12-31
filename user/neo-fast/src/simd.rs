//! The SSE2 and AVX2 loops. Each does whole groups of pixels and answers
//! how many pixels it did.
//!
//! SAFETY, for all of them: the slices are the same length (the callers in
//! `lib.rs` cut them), a loop reads and writes only whole groups inside
//! them, SSE2 is part of every x86_64 processor, the AVX2 loops run only
//! after `widest` found AVX2 and the system keeping its registers, and
//! every loop with wide registers ends with VZEROUPPER.

use super::{Cover, Path};
use core::arch::asm;

pub fn fill(p: Path, dst: &mut [u32], c: u32) -> usize {
    let (d, n) = (dst.as_mut_ptr(), dst.len());
    match p {
        Path::Avx2 if n >= 8 => {
            unsafe {
                asm!(
                    "vmovd xmm0, {c:e}",
                    "vpbroadcastd ymm0, xmm0",
                    "2:",
                    "vmovdqu [{d}], ymm0",
                    "add {d}, 32",
                    "dec {k}",
                    "jnz 2b",
                    "vzeroupper",
                    c = in(reg) c, d = inout(reg) d => _, k = inout(reg) n / 8 => _,
                    out("xmm0") _, options(nostack),
                )
            };
            n & !7
        }
        Path::Sse2 if n >= 4 => {
            unsafe {
                asm!(
                    "movd xmm0, {c:e}",
                    "pshufd xmm0, xmm0, 0",
                    "2:",
                    "movdqu [{d}], xmm0",
                    "add {d}, 16",
                    "dec {k}",
                    "jnz 2b",
                    c = in(reg) c, d = inout(reg) d => _, k = inout(reg) n / 4 => _,
                    out("xmm0") _, options(nostack),
                )
            };
            n & !3
        }
        _ => 0,
    }
}

/// The masks: bytes 0 and 2, byte 1, byte 3 of every pixel.
#[repr(align(32))]
struct Masks([u32; 24]);
static MASKS: Masks = Masks([
    0x00FF_00FF,
    0x00FF_00FF,
    0x00FF_00FF,
    0x00FF_00FF,
    0x00FF_00FF,
    0x00FF_00FF,
    0x00FF_00FF,
    0x00FF_00FF,
    0x0000_FF00,
    0x0000_FF00,
    0x0000_FF00,
    0x0000_FF00,
    0x0000_FF00,
    0x0000_FF00,
    0x0000_FF00,
    0x0000_FF00,
    0xFF00_0000,
    0xFF00_0000,
    0xFF00_0000,
    0xFF00_0000,
    0xFF00_0000,
    0xFF00_0000,
    0xFF00_0000,
    0xFF00_0000,
]);

pub fn mix(p: Path, out: &mut [u32], a: &[u32], b: &[u32], w: u32) -> usize {
    let n = out.len();
    let (w1, w0) = (w | w << 16, (256 - w) | (256 - w) << 16);
    match p {
        Path::Avx2 if n >= 8 => {
            unsafe {
                asm!(
                    "vmovd xmm5, {w1:e}",
                    "vpbroadcastd ymm5, xmm5",
                    "vmovd xmm6, {w0:e}",
                    "vpbroadcastd ymm6, xmm6",
                    "vmovdqa ymm7, [{m}]",
                    "vmovdqa ymm8, [{m} + 32]",
                    "vmovdqa ymm9, [{m} + 64]",
                    "2:",
                    "vmovdqu ymm0, [{a} + {i}]",
                    "vmovdqu ymm1, [{b} + {i}]",
                    "vpand ymm4, ymm0, ymm9",
                    "vpsrlw ymm2, ymm0, 8",
                    "vpsrlw ymm3, ymm1, 8",
                    "vpand ymm0, ymm0, ymm7",
                    "vpand ymm1, ymm1, ymm7",
                    "vpmullw ymm0, ymm0, ymm6",
                    "vpmullw ymm1, ymm1, ymm5",
                    "vpaddw ymm0, ymm0, ymm1",
                    "vpsrlw ymm0, ymm0, 8",
                    "vpmullw ymm2, ymm2, ymm6",
                    "vpmullw ymm3, ymm3, ymm5",
                    "vpaddw ymm2, ymm2, ymm3",
                    "vpand ymm2, ymm2, ymm8",
                    "vpor ymm0, ymm0, ymm2",
                    "vpor ymm0, ymm0, ymm4",
                    "vmovdqu [{o} + {i}], ymm0",
                    "add {i}, 32",
                    "dec {k}",
                    "jnz 2b",
                    "vzeroupper",
                    w1 = in(reg) w1, w0 = in(reg) w0, m = in(reg) MASKS.0.as_ptr(),
                    a = in(reg) a.as_ptr(), b = in(reg) b.as_ptr(), o = in(reg) out.as_mut_ptr(),
                    i = inout(reg) 0usize => _, k = inout(reg) n / 8 => _,
                    out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, out("xmm4") _, out("xmm5") _, out("xmm6") _, out("xmm7") _, out("xmm8") _, out("xmm9") _, options(nostack),
                )
            };
            n & !7
        }
        Path::Sse2 if n >= 4 => {
            unsafe {
                asm!(
                    "movd xmm5, {w1:e}",
                    "pshufd xmm5, xmm5, 0",
                    "movd xmm6, {w0:e}",
                    "pshufd xmm6, xmm6, 0",
                    "movdqa xmm7, [{m}]",
                    "movdqa xmm8, [{m} + 32]",
                    "movdqa xmm9, [{m} + 64]",
                    "2:",
                    "movdqu xmm0, [{a} + {i}]",
                    "movdqu xmm1, [{b} + {i}]",
                    "movdqa xmm4, xmm0",
                    "pand xmm4, xmm9",
                    "movdqa xmm2, xmm0",
                    "psrlw xmm2, 8",
                    "movdqa xmm3, xmm1",
                    "psrlw xmm3, 8",
                    "pand xmm0, xmm7",
                    "pand xmm1, xmm7",
                    "pmullw xmm0, xmm6",
                    "pmullw xmm1, xmm5",
                    "paddw xmm0, xmm1",
                    "psrlw xmm0, 8",
                    "pmullw xmm2, xmm6",
                    "pmullw xmm3, xmm5",
                    "paddw xmm2, xmm3",
                    "pand xmm2, xmm8",
                    "por xmm0, xmm2",
                    "por xmm0, xmm4",
                    "movdqu [{o} + {i}], xmm0",
                    "add {i}, 16",
                    "dec {k}",
                    "jnz 2b",
                    w1 = in(reg) w1, w0 = in(reg) w0, m = in(reg) MASKS.0.as_ptr(),
                    a = in(reg) a.as_ptr(), b = in(reg) b.as_ptr(), o = in(reg) out.as_mut_ptr(),
                    i = inout(reg) 0usize => _, k = inout(reg) n / 4 => _,
                    out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, out("xmm4") _, out("xmm5") _, out("xmm6") _, out("xmm7") _, out("xmm8") _, out("xmm9") _, options(nostack),
                )
            };
            n & !3
        }
        _ => 0,
    }
}

/// AVX2 only: the two source pixels come by index (VPGATHERDD), the shares
/// are in `share`. The caller checked every index.
pub fn stretch(out: &mut [u32], src: &[u32], cov: &[Cover], share: &[u32]) -> usize {
    let n = out.len();
    if n < 8 {
        return 0;
    }
    unsafe {
        asm!(
            "mov {t:e}, 0x01000100",
            "vmovd xmm6, {t:e}",
            "vpbroadcastd ymm6, xmm6",
            "vmovdqa ymm7, [{m}]",
            "vmovdqa ymm8, [{m} + 32]",
            "vmovdqa ymm9, [{m} + 64]",
            "2:",
            // Covers are pairs (a, b): split eight of them into a and b.
            "vmovdqu ymm0, [{c}]",
            "vmovdqu ymm1, [{c} + 32]",
            "vshufps ymm2, ymm0, ymm1, 0x88",
            "vshufps ymm3, ymm0, ymm1, 0xDD",
            "vpermq ymm2, ymm2, 0xD8",
            "vpermq ymm3, ymm3, 0xD8",
            "vpcmpeqd ymm4, ymm4, ymm4",
            "vpgatherdd ymm0, [{s} + ymm2 * 4], ymm4",
            "vpcmpeqd ymm4, ymm4, ymm4",
            "vpgatherdd ymm1, [{s} + ymm3 * 4], ymm4",
            "vmovdqu ymm5, [{h}]",
            "vpsubw ymm10, ymm6, ymm5",
            "vpand ymm4, ymm0, ymm9",
            "vpsrlw ymm2, ymm0, 8",
            "vpsrlw ymm3, ymm1, 8",
            "vpand ymm0, ymm0, ymm7",
            "vpand ymm1, ymm1, ymm7",
            "vpmullw ymm0, ymm0, ymm10",
            "vpmullw ymm1, ymm1, ymm5",
            "vpaddw ymm0, ymm0, ymm1",
            "vpsrlw ymm0, ymm0, 8",
            "vpmullw ymm2, ymm2, ymm10",
            "vpmullw ymm3, ymm3, ymm5",
            "vpaddw ymm2, ymm2, ymm3",
            "vpand ymm2, ymm2, ymm8",
            "vpor ymm0, ymm0, ymm2",
            "vpor ymm0, ymm0, ymm4",
            "vmovdqu [{o}], ymm0",
            "add {c}, 64",
            "add {h}, 32",
            "add {o}, 32",
            "dec {k}",
            "jnz 2b",
            "vzeroupper",
            t = out(reg) _, m = in(reg) MASKS.0.as_ptr(), s = in(reg) src.as_ptr(),
            c = inout(reg) cov.as_ptr() => _, h = inout(reg) share.as_ptr() => _,
            o = inout(reg) out.as_mut_ptr() => _, k = inout(reg) n / 8 => _,
            out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, out("xmm4") _, out("xmm5") _, out("xmm6") _, out("xmm7") _, out("xmm8") _, out("xmm9") _, out("xmm10") _, options(nostack),
        )
    };
    n & !7
}

pub fn tint(p: Path, px: &mut [u32], (r, g, b): (u32, u32, u32)) -> usize {
    let (d, n) = (px.as_mut_ptr(), px.len());
    let rb = b | r << 16;
    match p {
        Path::Avx2 if n >= 8 => {
            unsafe {
                asm!(
                    "vmovd xmm5, {rb:e}",
                    "vpbroadcastd ymm5, xmm5",
                    "vmovd xmm6, {g:e}",
                    "vpbroadcastd ymm6, xmm6",
                    "vmovdqa ymm7, [{m}]",
                    "vmovdqa ymm8, [{m} + 32]",
                    "2:",
                    "vmovdqu ymm0, [{d}]",
                    "vpsrlw ymm2, ymm0, 8",
                    "vpand ymm0, ymm0, ymm7",
                    "vpmullw ymm0, ymm0, ymm5",
                    "vpsrlw ymm0, ymm0, 8",
                    "vpmullw ymm2, ymm2, ymm6",
                    "vpand ymm2, ymm2, ymm8",
                    "vpor ymm0, ymm0, ymm2",
                    "vmovdqu [{d}], ymm0",
                    "add {d}, 32",
                    "dec {k}",
                    "jnz 2b",
                    "vzeroupper",
                    rb = in(reg) rb, g = in(reg) g, m = in(reg) MASKS.0.as_ptr(),
                    d = inout(reg) d => _, k = inout(reg) n / 8 => _,
                    out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, out("xmm4") _, out("xmm5") _, out("xmm6") _, out("xmm7") _, out("xmm8") _, options(nostack),
                )
            };
            n & !7
        }
        Path::Sse2 if n >= 4 => {
            unsafe {
                asm!(
                    "movd xmm5, {rb:e}",
                    "pshufd xmm5, xmm5, 0",
                    "movd xmm6, {g:e}",
                    "pshufd xmm6, xmm6, 0",
                    "movdqa xmm7, [{m}]",
                    "movdqa xmm8, [{m} + 32]",
                    "2:",
                    "movdqu xmm0, [{d}]",
                    "movdqa xmm2, xmm0",
                    "psrlw xmm2, 8",
                    "pand xmm0, xmm7",
                    "pmullw xmm0, xmm5",
                    "psrlw xmm0, 8",
                    "pmullw xmm2, xmm6",
                    "pand xmm2, xmm8",
                    "por xmm0, xmm2",
                    "movdqu [{d}], xmm0",
                    "add {d}, 16",
                    "dec {k}",
                    "jnz 2b",
                    rb = in(reg) rb, g = in(reg) g, m = in(reg) MASKS.0.as_ptr(),
                    d = inout(reg) d => _, k = inout(reg) n / 4 => _,
                    out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, out("xmm4") _, out("xmm5") _, out("xmm6") _, out("xmm7") _, out("xmm8") _, options(nostack),
                )
            };
            n & !3
        }
        _ => 0,
    }
}

pub fn keyed(p: Path, dst: &mut [u32], src: &[u32], key: u32) -> usize {
    let n = dst.len();
    match p {
        Path::Avx2 if n >= 8 => {
            unsafe {
                asm!(
                    "vmovd xmm3, {key:e}",
                    "vpbroadcastd ymm3, xmm3",
                    "2:",
                    "vmovdqu ymm0, [{s}]",
                    "vpcmpeqd ymm2, ymm0, ymm3",
                    "vpblendvb ymm1, ymm0, [{d}], ymm2",
                    "vmovdqu [{d}], ymm1",
                    "add {s}, 32",
                    "add {d}, 32",
                    "dec {k}",
                    "jnz 2b",
                    "vzeroupper",
                    key = in(reg) key, s = inout(reg) src.as_ptr() => _,
                    d = inout(reg) dst.as_mut_ptr() => _, k = inout(reg) n / 8 => _,
                    out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, options(nostack),
                )
            };
            n & !7
        }
        Path::Sse2 if n >= 4 => {
            unsafe {
                asm!(
                    "movd xmm3, {key:e}",
                    "pshufd xmm3, xmm3, 0",
                    "2:",
                    "movdqu xmm0, [{s}]",
                    "movdqu xmm1, [{d}]",
                    "movdqa xmm2, xmm0",
                    "pcmpeqd xmm2, xmm3",
                    "pand xmm1, xmm2",
                    "pandn xmm2, xmm0",
                    "por xmm1, xmm2",
                    "movdqu [{d}], xmm1",
                    "add {s}, 16",
                    "add {d}, 16",
                    "dec {k}",
                    "jnz 2b",
                    key = in(reg) key, s = inout(reg) src.as_ptr() => _,
                    d = inout(reg) dst.as_mut_ptr() => _, k = inout(reg) n / 4 => _,
                    out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, options(nostack),
                )
            };
            n & !3
        }
        _ => 0,
    }
}

// The JPEG numbers in 16 bits, exact: 91881 = 65536 + 26345, 116130 =
// 2 * 65536 - 14942 and 46802 = 65536 - 18734, so the whole parts are plain
// additions and only the rest is multiplied.
const RED: u32 = pair(26345, 26345);
const BLUE: u32 = pair(-14942, -14942);
const GREEN: u32 = pair(22554, -18734); // cb, cr

const fn pair(lo: i16, hi: i16) -> u32 {
    lo as u16 as u32 | (hi as u16 as u32) << 16
}

pub fn colour(p: Path, out: &mut [u32], y: &[i16], cb: &[i16], cr: &[i16]) -> usize {
    let n = out.len();
    match p {
        Path::Avx2 if n >= 16 => {
            unsafe {
                asm!(
                    "vmovd xmm7, {kr:e}",
                    "vpbroadcastd ymm7, xmm7",
                    "vmovd xmm8, {kb:e}",
                    "vpbroadcastd ymm8, xmm8",
                    "vmovd xmm9, {kg:e}",
                    "vpbroadcastd ymm9, xmm9",
                    "vpxor xmm10, xmm10, xmm10",
                    "2:",
                    "vmovdqu ymm0, [{y}]",
                    "vmovdqu ymm1, [{cb}]",
                    "vmovdqu ymm2, [{cr}]",
                    "vpmulhw ymm3, ymm2, ymm7", // red
                    "vpaddw ymm3, ymm3, ymm2",
                    "vpaddw ymm3, ymm3, ymm0",
                    "vpmulhw ymm4, ymm1, ymm8", // blue
                    "vpaddw ymm4, ymm4, ymm1",
                    "vpaddw ymm4, ymm4, ymm1",
                    "vpaddw ymm4, ymm4, ymm0",
                    "vpunpcklwd ymm5, ymm1, ymm2", // green
                    "vpunpckhwd ymm6, ymm1, ymm2",
                    "vpmaddwd ymm5, ymm5, ymm9",
                    "vpmaddwd ymm6, ymm6, ymm9",
                    "vpsrad ymm5, ymm5, 16",
                    "vpsrad ymm6, ymm6, 16",
                    "vpackssdw ymm5, ymm5, ymm6",
                    "vpaddw ymm5, ymm5, ymm2",
                    "vpsubw ymm5, ymm0, ymm5",
                    "vpackuswb ymm3, ymm3, ymm3",
                    "vpackuswb ymm4, ymm4, ymm4",
                    "vpackuswb ymm5, ymm5, ymm5",
                    "vpunpcklbw ymm4, ymm4, ymm5", // b g b g
                    "vpunpcklbw ymm3, ymm3, ymm10", // r 0 r 0
                    "vpunpcklwd ymm0, ymm4, ymm3",
                    "vpunpckhwd ymm1, ymm4, ymm3",
                    "vperm2i128 ymm2, ymm0, ymm1, 0x20",
                    "vperm2i128 ymm3, ymm0, ymm1, 0x31",
                    "vmovdqu [{o}], ymm2",
                    "vmovdqu [{o} + 32], ymm3",
                    "add {y}, 32",
                    "add {cb}, 32",
                    "add {cr}, 32",
                    "add {o}, 64",
                    "dec {k}",
                    "jnz 2b",
                    "vzeroupper",
                    kr = in(reg) RED, kb = in(reg) BLUE, kg = in(reg) GREEN,
                    y = inout(reg) y.as_ptr() => _, cb = inout(reg) cb.as_ptr() => _, cr = inout(reg) cr.as_ptr() => _,
                    o = inout(reg) out.as_mut_ptr() => _, k = inout(reg) n / 16 => _,
                    out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, out("xmm4") _, out("xmm5") _, out("xmm6") _, out("xmm7") _, out("xmm8") _, out("xmm9") _, out("xmm10") _, options(nostack),
                )
            };
            n & !15
        }
        Path::Sse2 if n >= 8 => {
            unsafe {
                asm!(
                    "movd xmm7, {kr:e}",
                    "pshufd xmm7, xmm7, 0",
                    "movd xmm8, {kb:e}",
                    "pshufd xmm8, xmm8, 0",
                    "movd xmm9, {kg:e}",
                    "pshufd xmm9, xmm9, 0",
                    "pxor xmm10, xmm10",
                    "2:",
                    "movdqu xmm0, [{y}]",
                    "movdqu xmm1, [{cb}]",
                    "movdqu xmm2, [{cr}]",
                    "movdqa xmm3, xmm2",
                    "pmulhw xmm3, xmm7",
                    "paddw xmm3, xmm2",
                    "paddw xmm3, xmm0",
                    "movdqa xmm4, xmm1",
                    "pmulhw xmm4, xmm8",
                    "paddw xmm4, xmm1",
                    "paddw xmm4, xmm1",
                    "paddw xmm4, xmm0",
                    "movdqa xmm5, xmm1",
                    "punpcklwd xmm5, xmm2",
                    "movdqa xmm6, xmm1",
                    "punpckhwd xmm6, xmm2",
                    "pmaddwd xmm5, xmm9",
                    "pmaddwd xmm6, xmm9",
                    "psrad xmm5, 16",
                    "psrad xmm6, 16",
                    "packssdw xmm5, xmm6",
                    "paddw xmm5, xmm2",
                    "psubw xmm0, xmm5",
                    "packuswb xmm3, xmm3",
                    "packuswb xmm4, xmm4",
                    "packuswb xmm0, xmm0",
                    "punpcklbw xmm4, xmm0",
                    "punpcklbw xmm3, xmm10",
                    "movdqa xmm0, xmm4",
                    "punpcklwd xmm0, xmm3",
                    "punpckhwd xmm4, xmm3",
                    "movdqu [{o}], xmm0",
                    "movdqu [{o} + 16], xmm4",
                    "add {y}, 16",
                    "add {cb}, 16",
                    "add {cr}, 16",
                    "add {o}, 32",
                    "dec {k}",
                    "jnz 2b",
                    kr = in(reg) RED, kb = in(reg) BLUE, kg = in(reg) GREEN,
                    y = inout(reg) y.as_ptr() => _, cb = inout(reg) cb.as_ptr() => _, cr = inout(reg) cr.as_ptr() => _,
                    o = inout(reg) out.as_mut_ptr() => _, k = inout(reg) n / 8 => _,
                    out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, out("xmm4") _, out("xmm5") _, out("xmm6") _, out("xmm7") _, out("xmm8") _, out("xmm9") _, out("xmm10") _, options(nostack),
                )
            };
            n & !7
        }
        _ => 0,
    }
}
