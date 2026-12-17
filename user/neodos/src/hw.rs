//! `HW` (step 860): the devices of this computer from neo-hw.library, in
//! one list by class, and `HW WATCH` that shows what is plugged in or
//! pulled out while it watches. `HW SENSORS` is the temperature (step
//! 778), `HWCHECK` (step 229) the same devices with what each needs.
//!
//! Inspired by: expansion.library and ShowConfig (Amiga, 1985), IOKit's
//! registry (Mac OS X, 2001), `udevadm monitor` (Linux, 2003).

use crate::{tr, KEYBOARD};
use neo_hw::{Class, Snapshot};
use neo_rt::println;

/// HW's template (neo-dos.library).
pub const TEMPLATE: &str = "CLASS,WATCH/S,SECONDS/N,SENSORS/S";

static mut NOW: Snapshot = Snapshot::new();
static mut BEFORE: Snapshot = Snapshot::new();

fn now() -> &'static mut Snapshot {
    // Safe: only the one thread of Neo DOS uses them.
    unsafe { &mut *core::ptr::addr_of_mut!(NOW) }
}

fn before() -> &'static mut Snapshot {
    unsafe { &mut *core::ptr::addr_of_mut!(BEFORE) }
}

/// The snapshot taken now, shared with the invisible wizard (step 856).
pub fn snapshot() -> &'static Snapshot {
    let s = now();
    s.take(KEYBOARD);
    s
}

pub fn command(arg: &str) {
    let arg = arg.trim();
    if arg == "?" {
        crate::template("HW", TEMPLATE);
        return;
    }
    // HW LIST is the same as HW.
    let arg = if arg.eq_ignore_ascii_case("list") || arg.eq_ignore_ascii_case("spisak") { "" } else { arg };
    let args = match neo_dos::read_args(TEMPLATE, arg) {
        Ok(a) => a,
        Err(e) => {
            crate::fault("HW", e);
            return;
        }
    };
    if args.switch("SENSORS") || args.get("CLASS").is_some_and(|c| c.eq_ignore_ascii_case("sensors")) {
        let mut buf = [0u8; 1024];
        println!("{}", tr("Temperatura (neo-hw.library):", "Temperature (neo-hw.library):"));
        for l in neo_hw::sensors(KEYBOARD, &mut buf).lines() {
            println!("  {}", l);
        }
        return;
    }
    if args.switch("WATCH") || args.get("CLASS").is_some_and(|c| c.eq_ignore_ascii_case("watch")) {
        // HW WATCH 5: the number lands in the first free word, CLASS.
        let secs = args.number("SECONDS").or_else(|| args.get("CLASS").and_then(|c| c.parse().ok()));
        watch(secs.unwrap_or(10).clamp(1, 120));
        return;
    }
    let only = match args.get("CLASS") {
        Some(c) => match Class::parse(c) {
            Some(c) => Some(c),
            None => {
                println!(
                    "HW: {} {}",
                    c,
                    tr("nije vrsta uređaja (HW ? za šablon).", "is not a kind of device (HW ? for the template).")
                );
                return;
            }
        },
        None => None,
    };
    list(only);
}

fn list(only: Option<Class>) {
    let s = snapshot();
    println!(
        "{}",
        tr(
            "Uređaji ovog računara (neo-hw.library, Podešavanja › Uređaji):",
            "This computer's devices (neo-hw.library, Settings › Devices):"
        )
    );
    let mut total = 0;
    for class in Class::ALL {
        if only.is_some_and(|o| o != class) {
            continue;
        }
        let n = s.devices().filter(|d| d.class == class).count();
        if n == 0 {
            continue;
        }
        let (sr, en) = class.names();
        println!("{} ({}):", tr(sr, en), n);
        for d in s.devices().filter(|d| d.class == class) {
            println!("  {:<12} {}  {}", d.place, d.id, d.what);
        }
        total += n;
        // The words of the driver, where neo-hw has them.
        match class {
            Class::Sound if !s.sound_line().is_empty() => println!("  -> {}", s.sound_line()),
            Class::Network if !s.net_line().is_empty() => println!("  -> {}", s.net_line()),
            _ => {}
        }
    }
    println!(
        "{} {}. {}",
        total,
        tr("uređaja", "devices"),
        tr(
            "HW WATCH gleda priključivanje, HWCHECK šta kome treba.",
            "HW WATCH watches plugging in, HWCHECK what each needs."
        )
    );
}

/// HW WATCH: compares the devices every second for `seconds`.
fn watch(seconds: u64) {
    before().take(KEYBOARD);
    println!(
        "{} {} s ({})",
        tr("Gledam uređaje", "Watching the devices for"),
        seconds,
        tr("priključi ili izvuci nešto", "plug something in or pull it out")
    );
    let end = neo_rt::clock() + seconds;
    let mut changes = 0;
    while neo_rt::clock() < end {
        neo_rt::sleep(100);
        let s = now();
        s.take(KEYBOARD);
        changes += s.changes(before(), |plugged, d| {
            let (sr, en) = d.class.names();
            println!("  {} {} {}  {} ({})", if plugged { "+" } else { "-" }, d.place, d.id, d.what, tr(sr, en));
        });
        core::mem::swap(now(), before());
    }
    println!("HW WATCH: {} {} {} s.", changes, tr("promena za", "changes in"), seconds);
}
