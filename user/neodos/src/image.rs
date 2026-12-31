//! IMAGE WRITE (step 763, docs/MORPHOS.md M12): a disk image (a Neo .img
//! or .iso) written to a whole USB stick, the way *Write to USB stick…*
//! does it on MorphOS. Before: the image against its `.sha256` file when
//! one lies beside it. While writing: every piece read back and compared
//! by the kernel. Nothing is written until the command ends with YES
//! (or DA), because the stick's old contents cannot come back.
//!
//! Inspired by: MorphOS 3.x *Write to USB stick* (2026), Rufus (2011),
//! balenaEtcher (2016), `dd` (Unix V5, 1974).

use crate::{close_after, tr, Shell, KEYBOARD};
use neo_rt::println;

/// One piece: 32 KiB of the image after a short header line.
const PIECE: usize = 32 * 1024;
static mut BUF: [u8; PIECE + 64] = [0; PIECE + 64];

/// Text written into a byte buffer (what does not fit is left out).
struct Bytes<'a> {
    buf: &'a mut [u8],
    n: usize,
}
impl core::fmt::Write for Bytes<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let take = s.len().min(self.buf.len() - self.n);
        self.buf[self.n..self.n + take].copy_from_slice(&s.as_bytes()[..take]);
        self.n += take;
        Ok(())
    }
}

/// The MOUNT listing in `buf`; the stick's title line and up to two
/// volumes on it (USB0, USB1) as a bit mask.
fn stick(i: usize, buf: &mut [u8]) -> Option<(&str, u8)> {
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_MOUNT_LIST, buf).ok()?.min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).ok()?;
    let mut lines = text.lines().skip_while(|l| {
        !(l.starts_with("USB") && l[3..].split(' ').next().and_then(|x| x.parse::<usize>().ok()) == Some(i))
    });
    let title = lines.next()?;
    let mut vols = 0u8;
    for l in lines.take_while(|l| l.starts_with(' ')) {
        if l.contains("-> USB0:") {
            vols |= 1;
        }
        if l.contains("-> USB1:") {
            vols |= 2;
        }
    }
    Some((title, vols))
}

/// One call with the header already at the start of BUF; the answer's
/// first word: ok or the error's text.
fn hw(head: usize, data: usize, out: &mut [u8; 120]) -> usize {
    // Only Neo DOS's one thread uses BUF.
    let b = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_IMAGE_WRITE, &mut b[..head + data]).unwrap_or(0).min(out.len());
    out[..n].copy_from_slice(&b[..n]);
    n
}

fn head(text: core::fmt::Arguments) -> usize {
    use core::fmt::Write;
    let b = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
    let mut w = Bytes { buf: &mut b[..48], n: 0 };
    let _ = w.write_fmt(text);
    w.n
}

/// The sum in `<file>.sha256`, if there is one (the first word).
fn sum_beside(shell: &Shell, name: &str) -> Option<[u8; 64]> {
    let mut nb = [0u8; 200];
    let mut w = Bytes { buf: &mut nb, n: 0 };
    let _ = core::fmt::Write::write_fmt(&mut w, format_args!("{}.sha256", name));
    let n = w.n;
    let f = shell.open(core::str::from_utf8(&nb[..n]).ok()?)?;
    let mut b = [0u8; 128];
    let n = neo_rt::read(f, &mut b, 0).unwrap_or(0);
    close_after(f, ());
    let word = core::str::from_utf8(&b[..n]).ok()?.split_whitespace().next()?;
    if word.len() != 64 || !word.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 64];
    out.copy_from_slice(&word.as_bytes()[..64]);
    out.make_ascii_lowercase();
    Some(out)
}

pub fn command(shell: &Shell, arg: &str) {
    let mut words = [""; 6];
    for (k, x) in arg.split_whitespace().take(6).enumerate() {
        words[k] = x;
    }
    let w: &[&str] = &words[..arg.split_whitespace().count().min(6)];
    let usage = || {
        println!(
            "{}",
            tr(
                "IMAGE WRITE <slika.img|slika.iso> TO <USB0|USB1> [DA]: slika na ceo stik, proverena SHA-256 i čitanjem nazad",
                "IMAGE WRITE <image.img|image.iso> TO <USB0|USB1> [YES]: an image to a whole stick, checked by SHA-256 and by reading back"
            )
        )
    };
    let (Some(kind), Some(file), Some(to), Some(target)) = (w.first(), w.get(1), w.get(2), w.get(3)) else {
        return usage();
    };
    if !(kind.eq_ignore_ascii_case("write") || kind.eq_ignore_ascii_case("upisi"))
        || !(to.eq_ignore_ascii_case("to") || to.eq_ignore_ascii_case("na"))
    {
        return usage();
    }
    let yes = w.get(4).is_some_and(|y| y.eq_ignore_ascii_case("yes") || y.eq_ignore_ascii_case("da"));
    let t = target.trim_end_matches(':');
    let digits = t.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let word = &t[..t.len() - digits.len()];
    let Some(i) =
        digits.parse::<usize>().ok().filter(|_| word.eq_ignore_ascii_case("usb") || word.eq_ignore_ascii_case("stick"))
    else {
        return usage();
    };
    let Some(f) = shell.open(file) else {
        crate::no_file(file);
        return;
    };
    let size = neo_rt::file_size(f).unwrap_or(0);
    let mut list = [0u8; 8192];
    let Some((title, vols)) = stick(i, &mut list) else {
        close_after(f, ());
        println!(
            "{}",
            tr(
                "Nema tog stika. MOUNT pokazuje stikove (USB0, USB1).",
                "No such stick. MOUNT shows the sticks (USB0, USB1)."
            )
        );
        return;
    };
    // The image cannot come from the stick it would erase.
    for (bit, v) in [(1u8, "usb0:"), (2, "usb1:")] {
        if vols & bit != 0 && file.len() >= 5 && file.as_bytes()[..5].eq_ignore_ascii_case(v.as_bytes()) {
            close_after(f, ());
            println!(
                "{}",
                tr(
                    "Slika je na istom stiku koji bi se obrisao. Prvo je kopiraj, npr. COPY na RAM: ili DH0:.",
                    "The image is on the very stick that would be erased. Copy it first, for example to RAM: or DH0:."
                )
            );
            return;
        }
    }
    // Step 1: the image against its .sha256, before anything is touched.
    let want = sum_beside(shell, file);
    if let Some(want) = want {
        let mut h = neo_disc::sha256::Sha256::new();
        let mut b = [0u8; 8192];
        let mut at = 0u64;
        while let Ok(n @ 1..) = neo_rt::read(f, &mut b, at) {
            h.update(&b[..n]);
            at += n as u64;
        }
        let got = neo_disc::sha256::hex(&h.finish());
        if got[..] != want[..] {
            close_after(f, ());
            println!(
                "{}",
                tr(
                    "SHA-256 se ne slaže sa fajlom .sha256: slika je oštećena ili nije ona prava. Ništa nije upisano.",
                    "The SHA-256 does not match the .sha256 file: the image is damaged or not the right one. Nothing was written."
                )
            );
            return;
        }
        println!(
            "{}",
            tr("SHA-256 slike se slaže sa fajlom .sha256.", "The image's SHA-256 matches its .sha256 file.")
        );
    }
    if !yes {
        close_after(f, ());
        println!("{}: {} ({} KiB)", tr("Slika", "Image"), file, size / 1024);
        println!("{}: {}", tr("Stik", "Stick"), title);
        if want.is_none() {
            println!(
                "{}",
                tr(
                    "Pored slike nema fajla .sha256, pa se proverava samo čitanjem nazad.",
                    "No .sha256 file beside the image, so only the reading back checks it."
                )
            );
        }
        println!(
            "{}",
            tr(
                "Sve što je sada na stiku biće obrisano i ne može da se vrati. Ako je to u redu, dodaj DA na kraj naredbe.",
                "Everything on the stick now will be erased and cannot come back. If that is fine, add YES at the end of the command."
            )
        );
        return;
    }
    // A volume on the stick is let go first, so nothing writes beside us.
    for (bit, v) in [(1u8, "USB0"), (2, "USB1")] {
        if vols & bit == 0 {
            continue;
        }
        let mut b = [0u8; 16];
        b[..4].copy_from_slice(v.as_bytes());
        let _ = neo_rt::hardware(KEYBOARD, neo_rt::HW_DISMOUNT, &mut b);
        println!("{}: {}", v, tr("otpušten pre upisa", "let go before writing"));
    }
    let mut at = 0u64;
    let mut lba = 0u64;
    let mut last = 0u64;
    let ok = loop {
        let h = head(format_args!("w {} {}\n", i, lba));
        let b = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
        let n = neo_rt::read(f, &mut b[h..h + PIECE], at).unwrap_or(0);
        if n == 0 {
            break true;
        }
        // The last piece filled up to a whole block with zeros.
        let whole = n.div_ceil(512) * 512;
        b[h + n..h + whole].fill(0);
        let mut out = [0u8; 120];
        let k = hw(h, whole, &mut out);
        let answer = core::str::from_utf8(&out[..k]).unwrap_or("error ?").trim();
        if !answer.starts_with("ok") {
            let why = answer.trim_start_matches("error ");
            if why == "mounted" {
                println!(
                    "{}: {}",
                    tr("Upis stao", "Writing stopped"),
                    tr("stik je još priključen kao disk", "the stick is still mounted as a volume")
                );
            } else {
                println!("{}: {}", tr("Upis stao", "Writing stopped"), why);
            }
            break false;
        }
        at += n as u64;
        lba += (whole / 512) as u64;
        let pct = if size > 0 { at * 100 / size } else { 100 };
        if pct / 10 != last / 10 {
            println!("  {} %", pct);
            last = pct;
        }
    };
    close_after(f, ());
    let h = head(format_args!("f {}\n", i));
    let _ = hw(h, 0, &mut [0u8; 120]);
    if ok && at == 0 {
        println!("{}", tr("Slika je prazna, ništa nije upisano.", "The image is empty; nothing was written."));
    } else if ok {
        println!(
            "{} {} KiB {} USB{}, {}",
            tr("Upisano", "Written"),
            at / 1024,
            tr("na", "to"),
            i,
            tr(
                "svaki deo pročitan nazad i isti. Izvuci stik i ponovo ga uključi da se vidi novo.",
                "every piece read back and the same. Pull the stick out and plug it in again to see what is new."
            )
        );
    }
}
