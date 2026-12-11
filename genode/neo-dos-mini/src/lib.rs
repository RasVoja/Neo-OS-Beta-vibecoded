//! Neo DOS mini: the first Neo program on Genode (decision 0001, the
//! owner's choice of 11 December 2026: Genode on seL4 or NOVA).
//!
//! It reads command lines with `read_input`, as Neo DOS reads the keyboard
//! on Fortress; on Genode the lines come from the component's config
//! (`+ line | text: CALC (2+3)*4`) until a typed console (a Terminal
//! session) is connected. The commands' code is shared with the real Neo
//! DOS through neo-rt: `CALC` is `neo_rt::calc`, `RECNIK` is
//! `neo_rt::recnik`. Plain neo-rt calls, no Genode code.

#![no_std]

use neo_rt::println;

const VERSION: &str = "Neo DOS mini 0.1 (Genode)";

/// Serbian or English answers; `JEZIK SR` / `LANG EN` switch.
static mut SERBIAN: bool = false;

fn sr() -> bool {
    // Safe: one thread.
    unsafe { SERBIAN }
}

fn tr(sr_text: &'static str, en: &'static str) -> &'static str {
    if sr() {
        sr_text
    } else {
        en
    }
}

fn help() {
    println!(
        "{}",
        tr(
            "Komande: VER, ECHO <tekst>, CALC <račun>, RECNIK [DANA], JEZIK SR|EN, HELP, KRAJ",
            "Commands: VER, ECHO <text>, CALC <sum>, RECNIK [DANA], LANG SR|EN, HELP, ENDCLI"
        )
    );
}

/// The day's word of the joke dictionary; with no clock on Genode yet
/// (call 45 answers "unknown call") it is the first word.
fn recnik() {
    let now = neo_rt::clock();
    let day = if now >= neo_rt::ERR_BASE { 0 } else { now };
    let (word, sr_text, en) = neo_rt::recnik::WORDS[neo_rt::recnik::of_day(day)];
    println!("{}: {}", word, if sr() { sr_text } else { en });
}

/// Runs one line; false at the end (`ENDCLI`, `KRAJ`).
fn run(line: &str) -> bool {
    let line = line.trim();
    let (cmd, arg) = match line.find(' ') {
        Some(i) => (&line[..i], line[i + 1..].trim()),
        None => (line, ""),
    };
    let mut up = [0u8; 16];
    let n = cmd.len().min(up.len());
    for (d, s) in up.iter_mut().zip(cmd.bytes()) {
        *d = s.to_ascii_uppercase();
    }
    match &up[..n] {
        b"" => {}
        b"VER" | b"VERSION" => println!("{}", VERSION),
        b"ECHO" => println!("{}", arg),
        b"CALC" | b"RACUNAJ" => match neo_rt::calc::eval(arg) {
            Some(v) => println!("{}", v),
            None => println!("{}", tr("CALC <račun>, na primer CALC (2+3)*4", "CALC <sum>, for example CALC (2+3)*4")),
        },
        b"RECNIK" => recnik(),
        b"JEZIK" | b"LANG" => {
            // Safe: one thread.
            unsafe { SERBIAN = arg.eq_ignore_ascii_case("sr") };
            println!("{}", tr("Jezik: srpski", "Language: English"));
        }
        b"HELP" | b"POMOC" => help(),
        b"ENDCLI" | b"KRAJ" => return false,
        _ => println!("{}: {}", tr("Ne znam komandu", "Unknown command"), cmd),
    }
    true
}

#[no_mangle]
fn neo_main() -> i64 {
    println!("{}", VERSION);
    let mut buf = [0u8; 128];
    let mut count = 0u32;
    loop {
        let n = match neo_rt::read_input(0, &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        let line = core::str::from_utf8(&buf[..n]).unwrap_or("").trim_end_matches('\n');
        println!("1.Genode:> {}", line);
        count += 1;
        if !run(line) {
            break;
        }
    }
    println!("Neo DOS mini: {} {}", count, tr("komandi, kraj", "commands, done"));
    0
}
