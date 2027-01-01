//! System calls: the only way a program reaches the kernel.
//!
//! | nr  | call      | arguments                       | result                 |
//! |-----|-----------|---------------------------------|------------------------|
//! | 0   | exit      | code                            | does not return        |
//! | 1   | print     | text ptr, length                | bytes written          |
//! | 2   | find_port | name ptr, length                | handle (send right)    |
//! | 3   | send      | handle, tag, a0, a1             | 0                      |
//! | 4   | sleep     | ticks                           | 0                      |
//! | 5   | recv      | handle, buffer ptr (6 words), poll | 0                   |
//! | 6   | call      | handle, tag, a0, a1             | answer's first word    |
//! | 7   | close     | handle                          | 0                      |
//! | 8   | io_out    | I/O handle, offset, value, width| 0                      |
//! | 9   | io_in     | I/O handle, offset, -, width    | value                  |
//! | 10  | open      | dir handle, name ptr, length    | file handle            |
//! | 11  | read      | file handle, buf, length, offset| bytes read             |
//! | 12  | list      | dir handle, index, buf, length  | name length            |
//! | 13  | spawn     | file handle, handle to pass     | program id             |
//! | 14  | wait      | program id                      | its exit code          |
//! | 15  | file_size | file or shared memory handle    | size in bytes          |
//! | 16  | read_input| console handle, buf, length     | bytes read             |
//! | 17  | irq_wait  | interrupt handle, other + 1 or 0| times it fired         |
//! | 18  | type_byte | typing handle, byte, to console | 0                      |
//! | 19  | map_device| memory handle                   | address it is mapped at|
//! | 20  | pointer_move | pointer handle, dx, dy, buttons | 0                   |
//! | 21  | share     | pages                           | shared memory handle   |
//! | 22  | send_handle | port handle, tag, a0, handle  | 0                      |
//! | 23  | new_port  | capacity (1-64)                 | port handle (both rights) |
//! | 24  | try_send  | handle, tag, a0, a1             | 0 sent, 1 port full    |
//! | 25  | focus_keys| key focus handle, port or NO_HANDLE | 0                  |
//! | 26  | keyboard_layout | typing or key focus handle, 0/1 set, 2 switch, 3 ask | layout (0 US, 1 SR) |
//! | 27  | read_log  | console handle, buffer, length, offset | bytes read        |
//! | 28  | hardware  | console handle, buffer, length, 0 USB / 1 PCI / 2 CPU ... 26 IOSTAT / 27 NUMA | full text length |
//! | 29  | stats     | buffer of 6 u64                 | 0                      |
//! | 30  | unmap     | address map_device gave         | pages unmapped         |
//! | 40  | put       | disk directory handle, buffer, total length, name length | 0 |
//! | 41  | remove    | disk directory handle, name ptr, length | 0              |
//! | 42  | volume_status | directory handle            | free bytes << 1, bit 0: writable |
//! | 43  | shut_down | key focus (or console) handle, 0 off / 1 restart | 0     |
//! | 46  | file_time | directory handle, name ptr, length | seconds since 1970 (0: no dates) |
//! | 47  | grab      | console handle, 0 picture / 1 record / 2 stop / 3 status, plan | see `grab` |
//! | 48  | io_batch  | entries ptr, count (1-64)       | entries done           |
//!
//! `io_batch` (step 299) carries many requests in one call, in the manner
//! of io_uring: each entry is 32 bytes, `op` (u32: 0 nothing, 1 read, 2
//! size), `handle` (u32, a file handle), `offset` (u64), `buf` (u64),
//! `len` (u32) and `result` (i32), which the kernel fills in: bytes read
//! or the size, or a negative error (-1 bad handle, -2 bad pointer, -3
//! unknown op). One bad entry does not stop the others.
//!
//! `shut_down` asks the console's program (Neo DOS) to end, as if ENDCLI
//! were typed: it puts an end-of-input byte (0x04) in the console input,
//! whoever has the key focus. When Neo DOS ends, the system shuts down, or
//! restarts when the second argument was 1 (the Neo menu's Restart).
//!
//! `stats` fills: timer ticks, of them idle, the timer rate (ticks a
//! second), usable RAM frames, free frames, threads. Anyone may ask.
//!
//! On x86_64 the number goes in rax and the arguments in rdi, rsi, rdx, r10
//! (`syscall`); on AArch64 the number goes in x8 and the arguments in x0-x3
//! (`svc #0`). The result comes back in rax or x0. Calls 8 and 9 exist on
//! x86_64 only. `recv` with poll set to 1 returns NOT_FOUND at once when
//! the port is empty. `io_out` and `io_in` take a width of 1, 2 or 4 bytes
//! (0 means 1). `irq_wait` waits on a second interrupt handle too when its
//! second argument is that handle plus one. `map_device` maps the memory
//! behind the handle into the program, in the window at `DEVICE_BASE`.
//!
//! `recv` fills the buffer with tag, a0, a1, sender, reply handle (or
//! `NO_HANDLE`) and a passed handle (or `NO_HANDLE`): `send_handle` sends a
//! copy of one of the sender's handles with the message (a1 is then the
//! sender's handle number, for information); a port passed this way keeps
//! only its send right. `try_send` is `send` that never waits: a full port
//! drops the message and the call returns 1. `share` makes zeroed shared
//! memory, up to 1024 pages, which `map_device` maps. A reply handle has the send right only. `find_port` needs
//! the lookup permission; `send` and `call` need the send right on the
//! handle, `recv` the receive right. `io_out` and `io_in` need an I/O handle
//! and an offset inside its range.
//!
//! Files: a directory handle (a volume: the boot image or the disk) lets a
//! program list files and open them; a file handle lets it read the file and start it as a new
//! program. `list` writes the name of file number `index` into the buffer
//! (cut to its length) and returns the full name length, or NOT_FOUND past
//! the last file. `spawn` gives the new program a copy of the handle to pass
//! (or none, with NO_HANDLE) as its handle 0; `wait` works only on programs
//! the caller started, and returns -255 for a program that was stopped.
//!
//! `read_input` needs the console handle; it waits until something is
//! typed and returns what is there, at least one byte.
//!
//! Errors are returned as values from `ERR_BASE` up. Every pointer a
//! program passes is checked against its own address space first.

use crate::process::{self, Cap, FileData, Kind, Volume, RIGHT_RECV, RIGHT_SEND};
use crate::{bootfs, diskfs, ipc, memvol, sched};

pub const ERR_BASE: u64 = u64::MAX - 0xFF;
pub const ERR_UNKNOWN_CALL: u64 = ERR_BASE;
pub const ERR_BAD_POINTER: u64 = ERR_BASE + 1;
pub const ERR_NOT_FOUND: u64 = ERR_BASE + 2;
pub const ERR_BAD_HANDLE: u64 = ERR_BASE + 3;
pub const ERR_DENIED: u64 = ERR_BASE + 4;

pub const NO_HANDLE: u64 = u64::MAX;

const MAX_TEXT: u64 = 4096;

fn range_ok(ptr: u64, len: u64, write: bool) -> bool {
    sched::with_current_process(|p| p.space().user_range_ok(ptr, len, write)).unwrap_or(false)
}

/// A program's bytes, after checking they are its own, mapped memory.
fn user_bytes(ptr: u64, len: u64) -> Option<&'static [u8]> {
    // Safe to read: the range is mapped for this program in the active
    // address space, and nothing else runs in it while we do.
    (len <= MAX_TEXT && range_ok(ptr, len, false))
        .then(|| unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) })
}

/// The port behind a handle of the calling program, if it has `right`.
fn port(handle: u64, right: u8) -> Result<alloc::sync::Arc<ipc::Port>, u64> {
    let found = sched::with_current_process(|p| (p.kind(handle).is_some(), p.port(handle, right)));
    match found {
        Some((_, Some(port))) => Ok(port),
        Some((true, None)) => Err(ERR_DENIED),
        _ => Err(ERR_BAD_HANDLE),
    }
}

/// BREAK, PAUSE and RESUME from Neo DOS (steps 206 and 207): "break 7".
fn task_words(words: &str) -> alloc::string::String {
    let mut it = words.split_whitespace();
    let act = match it.next().unwrap_or("") {
        "break" => sched::TaskAct::Break,
        "pause" => sched::TaskAct::Pause,
        "resume" => sched::TaskAct::Resume,
        _ => return alloc::string::String::from("BREAK, PAUSE or RESUME <task>\n"),
    };
    match it.next().and_then(|n| n.parse::<u64>().ok()) {
        Some(id) => sched::task_act(id, act),
        None => alloc::string::String::from("Which task? TASKS lists their numbers.\n"),
    }
}

#[no_mangle]
pub extern "C" fn syscall_dispatch(num: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> u64 {
    // BREAK (step 206): a program asked to stop ends at its next call.
    sched::end_if_broken();
    let r = match num {
        0 => process::exit(a0 as i64),
        1 => print(a0, a1),
        2 => find_port(a0, a1),
        3 => port(a0, RIGHT_SEND).map(|p| {
            p.send(ipc::Message::new(a1, [a2, a3, sched::current_id()]));
            0
        }),
        4 => {
            sched::sleep(a0.min(1000));
            Ok(0)
        }
        5 => recv(a0, a1, a2 == 1),
        6 => port(a0, RIGHT_SEND).map(|p| p.call(ipc::Message::new(a1, [a2, a3, sched::current_id()])).args[0]),
        7 => match sched::with_current_process(|p| p.close(a0)) {
            Some(true) => Ok(0),
            _ => Err(ERR_BAD_HANDLE),
        },
        #[cfg(target_arch = "x86_64")]
        8 | 9 => {
            // a3: width in bytes (0 or 1, 2 or 4); the whole access must
            // fall inside the range.
            let width = a3.max(1);
            if ![1, 2, 4].contains(&width) {
                return ERR_DENIED;
            }
            let found = sched::with_current_process(|p| {
                (p.kind(a0).is_some(), p.io_port(a0, a1), p.io_port(a0, a1 + width - 1))
            });
            match found {
                Some((_, Some(io), Some(_))) => {
                    if num == 8 {
                        crate::arch::io_out(io, a2 as u32, width);
                        Ok(0)
                    } else {
                        Ok(crate::arch::io_in(io, width) as u64)
                    }
                }
                Some((true, _, _)) => Err(ERR_DENIED),
                _ => Err(ERR_BAD_HANDLE),
            }
        }
        10 => open(a0, a1, a2),
        11 => read(a0, a1, a2, a3),
        12 => list(a0, a1, a2, a3),
        13 => spawn(a0, a1, a2),
        14 => match sched::with_current_process(|p| p.is_child(a0)) {
            Some(true) if a1 > 0 => process::wait_for(a0, a1).map(|c| c as u64).ok_or(ERR_DENIED),
            Some(true) => Ok(process::wait(a0) as u64),
            _ => Err(ERR_NOT_FOUND),
        },
        15 => match sched::with_current_process(|p| p.shared_bytes(a0)).flatten() {
            Some(bytes) => Ok(bytes),
            None => file(a0).map(|(_, data)| data.long() as u64),
        },
        16 => read_input(a0, a1, a2, a3 == 1),
        17 => irq_wait(a0, a1),
        30 => sched::with_current_process(|p| p.unmap(a0)).flatten().ok_or(ERR_BAD_HANDLE),
        19 => match sched::with_current_process(|p| (p.kind(a0), p.map_device(a0))) {
            Some((_, Some(at))) => Ok(at),
            Some((Some(_), None)) => Err(ERR_DENIED),
            _ => Err(ERR_BAD_HANDLE),
        },
        21 => share(a0),
        22 => send_handle(a0, a1, a2, a3),
        23 => match a0 {
            1..=64 => {
                sched::with_current_process(|p| p.grant(Cap::new(ipc::Port::new(a0 as usize), RIGHT_SEND | RIGHT_RECV)))
                    .ok_or(ERR_BAD_HANDLE)
            }
            _ => Err(ERR_DENIED),
        },
        25 => focus_keys(a0, a1, a2),
        26 => keyboard_layout(a0, a1),
        24 => port(a0, RIGHT_SEND).map(|p| !p.try_send(ipc::Message::new(a1, [a2, a3, sched::current_id()])) as u64),
        20 => match sched::with_current_process(|p| p.kind(a0)).flatten() {
            Some(Kind::Pointer) => {
                crate::pointer::moved(a1 as i64, a2 as i64, a3);
                Ok(0)
            }
            Some(_) => Err(ERR_DENIED),
            None => Err(ERR_BAD_HANDLE),
        },
        18 => match sched::with_current_process(|p| p.kind(a0)).flatten() {
            Some(Kind::Typing) => {
                // a2 = 1: straight into the console (a terminal passing on
                // keys), not to the window in focus.
                if a2 == 1 {
                    crate::input::push_console(a1 as u8);
                } else if a2 == 2 {
                    // A raw key going down or up (the PS/2 keyboard service,
                    // 2 December 2026): the reset keys are the kernel's, as
                    // they are for USB keyboards.
                    #[cfg(target_arch = "x86_64")]
                    {
                        let (code, down) = (a1 as u16, a1 >> 16 & 1 != 0);
                        crate::reset::key(code, down);
                        // Step 1505: 1 says the kernel does the rest.
                        if crate::keys::active() {
                            crate::keys::event(code, down);
                            return 1;
                        }
                    }
                } else {
                    crate::input::push_key(a1 as u8, a1 >> 8 & 0xF);
                }
                Ok(0)
            }
            // The display service (key focus) may type into the console
            // only: a click on a line of the Help page runs it in Neo DOS.
            Some(Kind::KeyFocus) if a2 == 1 => {
                crate::input::push_console(a1 as u8);
                Ok(0)
            }
            // Its on-screen keyboard (step 1508) types as a real one does.
            Some(Kind::KeyFocus) if a2 == 0 => {
                crate::input::push_key(a1 as u8, a1 >> 8 & 0xF);
                Ok(0)
            }
            Some(_) => Err(ERR_DENIED),
            None => Err(ERR_BAD_HANDLE),
        },
        27 => read_log(a0, a1, a2, a3),
        28 => hardware(a0, a1, a2, a3),
        29 => stats(a0),
        40 => put(a0, a1, a2, a3),
        41 => remove(a0, a1, a2),
        42 => volume_status(a0, a1),
        44 => screen_mode(a0, a1),
        45 => Ok(crate::clock::unix_seconds()),
        46 => file_time(a0, a1, a2),
        47 => grab(a0, a1, a2),
        48 => io_batch(a0, a1),
        43 => match sched::with_current_process(|p| p.kind(a0)).flatten() {
            Some(Kind::KeyFocus) => {
                // 1 = restart, 2 = restart through the BIOS (no warm jump).
                if a1 == 1 || a1 == 2 {
                    crate::input::RESTART.store(true, core::sync::atomic::Ordering::Relaxed);
                }
                #[cfg(target_arch = "x86_64")]
                if a1 == 2 {
                    crate::arch::warm::use_firmware();
                }
                // A restart saves the state first (step 697); Shut down is
                // a clean end.
                let restart = a1 == 1 || a1 == 2;
                crate::input::push_console(if restart { crate::input::STATE_RESTART } else { 0x04 });
                Ok(0)
            }
            // Neo DOS's RESTART (the owner's report, 3.12.2026): the
            // console's program marks the restart and then ends itself.
            Some(Kind::Console) => {
                crate::input::RESTART.store(a1 == 1 || a1 == 2, core::sync::atomic::Ordering::Relaxed);
                #[cfg(target_arch = "x86_64")]
                if a1 == 2 {
                    crate::arch::warm::use_firmware();
                }
                Ok(0)
            }
            Some(_) => Err(ERR_DENIED),
            None => Err(ERR_BAD_HANDLE),
        },
        _ => Err(ERR_UNKNOWN_CALL),
    };
    r.unwrap_or_else(|e| e)
}

/// Longest read or name a single call handles.
const MAX_READ: u64 = 64 * 1024;

/// The volume behind the calling program's directory `handle`.
fn dir(handle: u64) -> Result<Volume, u64> {
    match sched::with_current_process(|p| (p.kind(handle), p.volume(handle))) {
        Some((_, Some(Volume::Absent))) => Err(ERR_BAD_HANDLE),
        Some((_, Some(v))) => Ok(v),
        Some((Some(_), None)) => Err(ERR_DENIED),
        _ => Err(ERR_BAD_HANDLE),
    }
}

fn file(handle: u64) -> Result<(&'static str, FileData), u64> {
    match sched::with_current_process(|p| (p.kind(handle), p.file(handle))) {
        Some((_, Some(f))) => Ok(f),
        Some((Some(_), None)) => Err(ERR_DENIED),
        _ => Err(ERR_BAD_HANDLE),
    }
}

/// Program names must live as long as the kernel (thread names); the same
/// name is kept once, however often it is opened.
fn intern(name: &str) -> &'static str {
    static NAMES: crate::sync::SpinLock<alloc::vec::Vec<&'static str>> =
        crate::sync::SpinLock::new(alloc::vec::Vec::new());
    let mut names = NAMES.lock();
    if let Some(n) = names.iter().find(|n| **n == name) {
        return n;
    }
    let n: &'static str = alloc::boxed::Box::leak(alloc::string::String::from(name).into_boxed_str());
    names.push(n);
    n
}

fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn open(handle: u64, ptr: u64, len: u64) -> Result<u64, u64> {
    let volume = dir(handle)?;
    let name = user_bytes(ptr, len).and_then(|b| core::str::from_utf8(b).ok()).ok_or(ERR_BAD_POINTER)?;
    let cap = match volume {
        Volume::Boot => {
            let fs = bootfs::image().ok_or(ERR_NOT_FOUND)?;
            let f = fs.files().find(|f| f.name() == name).ok_or(ERR_NOT_FOUND)?;
            Cap::File {
                name: f.base_name(),
                data: match f.packed() {
                    Some(b) => FileData::Packed(intern(f.name()), b),
                    None => FileData::Static(f.bytes()),
                },
            }
        }
        Volume::Disk => {
            let data = match diskfs::far(name) {
                Some(f) => FileData::Far(f.into()),
                None => FileData::Owned(diskfs::read_file(name).map_err(|_| ERR_NOT_FOUND)?.into()),
            };
            Cap::File { name: intern(base_name(name)), data }
        }
        Volume::Ram | Volume::Rad => {
            let data = memvol::read_file(mem_index(volume), name).map_err(|_| ERR_NOT_FOUND)?;
            Cap::File { name: intern(base_name(name)), data: FileData::Owned(data) }
        }
        Volume::Mounted(k) => {
            let data = match crate::mounts::far(k as usize, name) {
                Some(f) => FileData::Far(f.into()),
                None => FileData::Owned(crate::mounts::read_file(k as usize, name).map_err(|_| ERR_NOT_FOUND)?.into()),
            };
            Cap::File { name: intern(base_name(name)), data }
        }
        Volume::Absent => return Err(ERR_BAD_HANDLE),
    };
    sched::with_current_process(|p| p.grant(cap)).ok_or(ERR_BAD_HANDLE)
}

/// Most a single `put` takes: the name and the contents together.
const MAX_PUT: u64 = 64 * 1024 * 1024;

/// The disk has no room for it, or the file is too large.
pub const ERR_FULL: u64 = ERR_BASE + 5;

/// The disk or stick itself failed: no answer, an error of its own, a
/// damaged file system.
pub const ERR_DISK: u64 = ERR_BASE + 6;

fn disk_error(e: &str) -> u64 {
    match e {
        "no such file" => ERR_NOT_FOUND,
        "bin/ is kept as it is" | "the disk is read-only" => ERR_DENIED,
        "the disk is full" | "file too large" | "the root directory is full" | "the directory is full" => ERR_FULL,
        "the stick is write-protected" => ERR_DENIED,
        // "bad file name", "this name cannot be used on a FAT disk", ...
        e if e.contains("name") => ERR_BAD_POINTER,
        e => {
            crate::kprintln!("Disk: a file was not written: {}", e);
            ERR_DISK
        }
    }
}

/// Writes a file to the disk behind directory `handle`: `buf` holds the
/// name (`name_len` bytes) followed by the contents. The boot image is
/// read only.
fn put(handle: u64, buf: u64, len: u64, name_len: u64) -> Result<u64, u64> {
    let volume = dir(handle)?;
    if name_len > len || len > MAX_PUT || !range_ok(buf, len, false) {
        return Err(ERR_BAD_POINTER);
    }
    // Checked above: mapped, readable and the program's own.
    let all = unsafe { core::slice::from_raw_parts(buf as *const u8, len as usize) };
    let (name, data) = all.split_at(name_len as usize);
    let name = core::str::from_utf8(name).map_err(|_| ERR_BAD_POINTER)?;
    match volume {
        Volume::Boot | Volume::Absent => Err(ERR_DENIED),
        Volume::Disk => diskfs::write_file(name, data).map(|_| data.len() as u64).map_err(disk_error),
        Volume::Ram | Volume::Rad => {
            memvol::write_file(mem_index(volume), name, data).map(|_| data.len() as u64).map_err(disk_error)
        }
        Volume::Mounted(k) => {
            crate::mounts::write_file(k as usize, name, data).map(|_| data.len() as u64).map_err(disk_error)
        }
    }
}

/// Deletes a file of the disk behind directory `handle`.
fn remove(handle: u64, ptr: u64, len: u64) -> Result<u64, u64> {
    let volume = dir(handle)?;
    let name = user_bytes(ptr, len).and_then(|b| core::str::from_utf8(b).ok()).ok_or(ERR_BAD_POINTER)?;
    match volume {
        Volume::Boot | Volume::Absent => Err(ERR_DENIED),
        Volume::Disk => diskfs::delete_file(name).map(|_| 0).map_err(disk_error),
        Volume::Ram | Volume::Rad => memvol::delete_file(mem_index(volume), name).map(|_| 0).map_err(disk_error),
        Volume::Mounted(k) => crate::mounts::delete_file(k as usize, name).map(|_| 0).map_err(disk_error),
    }
}

/// RAM: or RAD: as memvol's index.
fn mem_index(v: Volume) -> usize {
    if v == Volume::Ram {
        memvol::RAM
    } else {
        memvol::RAD
    }
}

/// What a volume allows: bit 0 set when it can be written, the rest is the
/// free space in bytes (0 when read only).
fn volume_status(handle: u64, op: u64) -> Result<u64, u64> {
    let v = dir(handle)?;
    match v {
        // op 1 asks whether the volume is in memory (gone at restart): the
        // disk is, on a PC with no Neo disk yet (the owner's report,
        // 30.11.2026: AVAIL DH0: showed 15 MiB, not the SSD).
        Volume::Boot if op == 1 => Ok(1),
        Volume::Disk if op == 1 => Ok(crate::virtio_blk::ram_disk() as u64),
        Volume::Ram | Volume::Rad if op == 1 => Ok(1),
        // op 2: how much the volume holds now (RAM: and RAD: grow with it).
        Volume::Ram | Volume::Rad if op == 2 => Ok(memvol::used(mem_index(v))),
        Volume::Ram | Volume::Rad => Ok(memvol::free_bytes(mem_index(v)) << 1 | 1),
        Volume::Boot | Volume::Absent => Ok(0),
        Volume::Mounted(_) if op == 1 => Ok(0),
        Volume::Mounted(k) if op == 2 => {
            let (_, free) = crate::mounts::status(k as usize).map_err(|_| ERR_BAD_HANDLE)?;
            Ok(crate::mounts::size(k as usize).saturating_sub(free))
        }
        Volume::Mounted(k) => match crate::mounts::status(k as usize) {
            Ok((true, free)) => Ok(free << 1 | 1),
            Ok((false, _)) => Ok(0),
            Err(_) => Err(ERR_BAD_HANDLE),
        },
        // DH0: had no answer of its own here and gave its free space
        // coded as the status (2 x free + 1): the Meter showed 458.8 of
        // 685.1 GB on a partition with about 228 GB free (the S-172 test,
        // 23 December 2026).
        Volume::Disk if op == 2 => Ok(diskfs::used_bytes().unwrap_or(0)),
        Volume::Disk => {
            if crate::virtio_blk::writable() {
                Ok(diskfs::free_bytes().unwrap_or(0) << 1 | 1)
            } else {
                Ok(0)
            }
        }
    }
}

/// The screen's mode for whoever holds its memory (`handle`): width,
/// height and bytes per line, as three words at `buf`.
fn screen_mode(handle: u64, buf: u64) -> Result<u64, u64> {
    match sched::with_current_process(|p| p.kind(handle)).flatten() {
        Some(Kind::Mem) => {}
        Some(_) => return Err(ERR_DENIED),
        None => return Err(ERR_BAD_HANDLE),
    }
    if buf % 8 != 0 || !range_ok(buf, 24, true) {
        return Err(ERR_BAD_POINTER);
    }
    let (w, h, pitch) = crate::display::mode();
    let values = [w, h, pitch];
    // Checked above: mapped, writable, aligned and the program's own.
    unsafe { core::ptr::copy_nonoverlapping(values.as_ptr(), buf as *mut u64, 3) };
    Ok(0)
}

fn read(handle: u64, buf: u64, len: u64, offset: u64) -> Result<u64, u64> {
    let (_, data) = file(handle)?;
    let len = len.min(MAX_READ);
    if !range_ok(buf, len, true) {
        return Err(ERR_BAD_POINTER);
    }
    if let FileData::Far(f) = &data {
        let mut part = alloc::vec![0u8; len.min(f.size.saturating_sub(offset)) as usize];
        let n = f.read(offset, &mut part).map_err(disk_error)?;
        // Checked above: mapped, writable and the program's own.
        unsafe { core::ptr::copy_nonoverlapping(part.as_ptr(), buf as *mut u8, n) };
        return Ok(n as u64);
    }
    let data = data.bytes();
    let from = (offset.min(data.len() as u64)) as usize;
    let n = (data.len() - from).min(len as usize);
    // Checked above: mapped, writable and the program's own.
    unsafe { core::ptr::copy_nonoverlapping(data.as_ptr().add(from), buf as *mut u8, n) };
    Ok(n as u64)
}

/// Step 299: many requests in one call (see the table above).
fn io_batch(entries: u64, count: u64) -> Result<u64, u64> {
    const ENTRY: u64 = 32;
    if count == 0 || count > 64 {
        return Err(ERR_DENIED);
    }
    if !range_ok(entries, count * ENTRY, true) {
        return Err(ERR_BAD_POINTER);
    }
    let t = crate::iostat::now();
    let mut bytes = 0u64;
    for k in 0..count {
        let e = (entries + k * ENTRY) as *mut u8;
        // Checked above: mapped, writable and the program's own.
        let (op, handle, offset, buf, len) = unsafe {
            (
                (e as *const u32).read_unaligned(),
                (e.add(4) as *const u32).read_unaligned() as u64,
                (e.add(8) as *const u64).read_unaligned(),
                (e.add(16) as *const u64).read_unaligned(),
                (e.add(24) as *const u32).read_unaligned() as u64,
            )
        };
        let result: i64 = match op {
            0 => 0,
            1 => match read(handle, buf, len, offset) {
                Ok(n) => {
                    bytes += n;
                    n as i64
                }
                Err(ERR_BAD_POINTER) => -2,
                Err(_) => -1,
            },
            2 => match file(handle) {
                Ok((_, data)) => data.long() as i64,
                Err(_) => -1,
            },
            _ => -3,
        };
        unsafe { (e.add(28) as *mut i32).write_unaligned(result.clamp(i32::MIN as i64, i32::MAX as i64) as i32) };
    }
    crate::iostat::batch(count, bytes, t);
    Ok(count)
}

fn list(handle: u64, index: u64, buf: u64, len: u64) -> Result<u64, u64> {
    let volume = dir(handle)?;
    let len = len.min(MAX_READ);
    if !range_ok(buf, len, true) {
        return Err(ERR_BAD_POINTER);
    }
    let copy = |name: &[u8]| {
        let n = name.len().min(len as usize);
        // Checked above: mapped, writable and the program's own.
        unsafe { core::ptr::copy_nonoverlapping(name.as_ptr(), buf as *mut u8, n) };
        name.len() as u64
    };
    match volume {
        Volume::Boot => {
            let fs = bootfs::image().ok_or(ERR_NOT_FOUND)?;
            let f = fs.files().nth(index as usize).ok_or(ERR_NOT_FOUND)?;
            Ok(copy(f.name().as_bytes()))
        }
        Volume::Disk => {
            let files = diskfs::list().map_err(|_| ERR_NOT_FOUND)?;
            let f = files.get(index as usize).ok_or(ERR_NOT_FOUND)?;
            Ok(copy(f.name.as_bytes()))
        }
        Volume::Ram | Volume::Rad => {
            let name = memvol::name_at(mem_index(volume), index as usize).ok_or(ERR_NOT_FOUND)?;
            Ok(copy(name.as_bytes()))
        }
        // Nothing mounted answers as no volume (Neo DOS leaves it out).
        Volume::Mounted(k) if !crate::mounts::present(k as usize) => Err(ERR_BAD_HANDLE),
        Volume::Mounted(k) => {
            let name = crate::mounts::name_at(k as usize, index as usize).map_err(|_| ERR_NOT_FOUND)?;
            Ok(copy(name.as_bytes()))
        }
        Volume::Absent => Err(ERR_BAD_HANDLE),
    }
}

/// When the file `name` in the directory was written (seconds since 1970),
/// or 0 when the volume keeps no dates (the boot volume).
fn file_time(handle: u64, name: u64, len: u64) -> Result<u64, u64> {
    let volume = dir(handle)?;
    if len > 256 || !range_ok(name, len, false) {
        return Err(ERR_BAD_POINTER);
    }
    // Checked above: mapped and the program's own.
    let bytes = unsafe { core::slice::from_raw_parts(name as *const u8, len as usize) };
    let name = core::str::from_utf8(bytes).map_err(|_| ERR_NOT_FOUND)?;
    match volume {
        Volume::Boot => Ok(0),
        Volume::Disk => {
            let files = diskfs::list().map_err(|_| ERR_NOT_FOUND)?;
            files.iter().find(|f| f.name == name).map(|f| f.mtime).ok_or(ERR_NOT_FOUND)
        }
        Volume::Ram | Volume::Rad => memvol::mtime(mem_index(volume), name).ok_or(ERR_NOT_FOUND),
        Volume::Mounted(k) => crate::mounts::mtime(k as usize, name).map_err(|_| ERR_NOT_FOUND),
        Volume::Absent => Err(ERR_BAD_HANDLE),
    }
}

/// The kernel's log, for whoever holds the console (Neo DOS).
fn read_log(handle: u64, buf: u64, len: u64, offset: u64) -> Result<u64, u64> {
    match sched::with_current_process(|p| p.kind(handle)).flatten() {
        Some(Kind::Console) => {}
        Some(_) => return Err(ERR_DENIED),
        None => return Err(ERR_BAD_HANDLE),
    }
    let len = len.min(MAX_READ);
    if !range_ok(buf, len, true) {
        return Err(ERR_BAD_POINTER);
    }
    // Checked above: mapped, writable and the program's own.
    let out = unsafe { core::slice::from_raw_parts_mut(buf as *mut u8, len as usize) };
    Ok(crate::console::read_log(offset as usize, out) as u64)
}

/// How busy the machine is, for the Meter tile.
fn stats(buf: u64) -> Result<u64, u64> {
    if buf % 8 != 0 || !range_ok(buf, 48, true) {
        return Err(ERR_BAD_POINTER);
    }
    use core::sync::atomic::Ordering::Relaxed;
    let values = [
        sched::TICKS.load(Relaxed),
        sched::IDLE_TICKS.load(Relaxed),
        crate::arch::HZ as u64,
        crate::mem::frame::usable_frames() as u64,
        crate::mem::frame::free_frames() as u64,
        sched::thread_count() as u64,
    ];
    // Checked above: mapped, writable, aligned and the program's own.
    unsafe { core::ptr::copy_nonoverlapping(values.as_ptr(), buf as *mut u64, values.len()) };
    Ok(0)
}

/// What the machine has right now, one device a line: the USB devices
/// (0) or the PCI functions (1). Copies what fits; returns the full length.
/// The screen grab and recorder (steps 520 to 522), for the console's
/// program only. `op` 0 takes one picture into `t/grab-NNN.qoi` (`plan` 1:
/// on the disk, else `TEMP:`) and returns NNN; 1 starts a take with `plan` =
/// fps | seconds << 8 | where << 24 and returns its number; 2 stops it and
/// returns its frames; 3 returns `grab::status()`.
fn grab(handle: u64, op: u64, plan: u64) -> Result<u64, u64> {
    match sched::with_current_process(|p| p.kind(handle)).flatten() {
        Some(Kind::Console) => {}
        // The desk's menu (op 7): as Win+Shift+P (plan 0) or Win+Shift+R
        // (plan 1), to GRAB TO's place; the desk is told where it went.
        Some(Kind::KeyFocus) if op == 7 => {
            crate::grab::from_menu(plan == 1);
            return Ok(0);
        }
        Some(_) => return Err(ERR_DENIED),
        None => return Err(ERR_BAD_HANDLE),
    }
    // 3: no place named, GRAB TO's choice (or the first that works).
    let to = |w: u64| match w & 3 {
        1 => crate::grab::TO_DISK,
        2 => crate::grab::TO_USB,
        3 => crate::grab::auto_place(),
        _ => crate::grab::TO_TEMP,
    };
    if op == 5 {
        // GRAB TO <place> (kept in ENVARC:grabto).
        crate::grab::DEFAULT_TO.store(plan & 3, core::sync::atomic::Ordering::Relaxed);
        return Ok(plan & 3);
    }
    let place = to(if op == 0 || op == 6 { plan } else { plan >> 24 });
    if place == crate::grab::TO_DISK && !crate::virtio_blk::writable() {
        return Err(ERR_DENIED);
    }
    if place == crate::grab::TO_USB && !matches!(crate::mounts::status(0), Ok((true, _))) {
        return Err(ERR_DENIED);
    }
    let err = |e: &str| match e {
        "no screen" => ERR_NOT_FOUND,
        "busy" => ERR_DENIED,
        e => disk_error(e),
    };
    match op {
        0 => crate::grab::grab(place).map(|n| n | place << 32).map_err(err),
        6 => crate::grab::grab_bmp(place).map(|n| n | place << 32).map_err(err),
        1 => crate::grab::start(plan & 0xFF, plan >> 8 & 0xFFFF, place).map_err(err),
        2 => Ok(crate::grab::stop()),
        3 => Ok(crate::grab::status()),
        4 => Ok(crate::grab::elapsed()),
        _ => Err(ERR_BAD_POINTER),
    }
}

fn hardware(handle: u64, buf: u64, len: u64, which: u64) -> Result<u64, u64> {
    match sched::with_current_process(|p| p.kind(handle)).flatten() {
        Some(Kind::Console) => {}
        // The version is no secret: the display service shows it in About
        // (the owner's report, 30.11.2026).
        // The last stopped program's report (5) is no secret either: the
        // desk shows it in the Grim Reaper window (step 490). The tasks (3)
        // and the temperature (33) are the Caretaker's (steps 207 to 209).
        // The clipboard (step 771): the terminal copies and pastes.
        Some(Kind::Typing) if which == 44 => {}
        // The Bluetooth program (step 627) has this call and no other.
        Some(Kind::Radio) if which == 62 => {}
        // A program's own sound (step 797, a game's stereo mix): any
        // program may play, as any program may open a window.
        Some(_) if which == 49 || which == 53 => {}
        // Pause and go on from a window's Bar button (step 769): the desk
        // may hold and free a program, never stop it.
        Some(Kind::KeyFocus) if which == 32 => {
            // The words must lie in the desk's own memory.
            if !range_ok(buf, len.min(256), false) {
                return Err(ERR_BAD_POINTER);
            }
            // Checked just above: mapped and the desk's own.
            let b = unsafe { core::slice::from_raw_parts(buf as *const u8, len.min(256) as usize) };
            if !(b.starts_with(b"pause ") || b.starts_with(b"resume ")) {
                return Err(ERR_DENIED);
            }
        }
        Some(Kind::KeyFocus) if matches!(which, 3 | 4 | 5 | 7 | 29 | 33 | 58 | 59 | 62) => {
            if which == 29 {
                crate::kprintln!("Grim Reaper window: the desk shows the report.");
            }
        }
        Some(_) => return Err(ERR_DENIED),
        None => return Err(ERR_BAD_HANDLE),
    }
    // A game's stereo mix (49) is up to 0.9 s: 86 400 bytes.
    let len = if which == 49 { len.min(96 * 1024) } else { len.min(MAX_READ) };
    if !range_ok(buf, len, true) {
        return Err(ERR_BAD_POINTER);
    }
    // MOUNT and DISMOUNT (23, 24) bring their words in the buffer, ended by 0.
    let args = || -> alloc::string::String {
        // Checked above: mapped and the program's own.
        let b = unsafe { core::slice::from_raw_parts(buf as *const u8, len.min(256) as usize) };
        let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
        alloc::string::String::from(core::str::from_utf8(&b[..end]).unwrap_or(""))
    };
    // One TCP connection (step 1346): the answer may be any bytes.
    #[cfg(target_arch = "x86_64")]
    if which == 55 {
        // Checked above: mapped, writable and the program's own.
        let b = unsafe { core::slice::from_raw_parts_mut(buf as *mut u8, len as usize) };
        return Ok(crate::net::tcp::call(b) as u64);
    }
    // The music queue (step 1530): four words, then the frames.
    if which == 60 {
        // Checked above: mapped, writable and the program's own.
        let b = unsafe { core::slice::from_raw_parts_mut(buf as *mut u8, len as usize) };
        #[cfg(target_arch = "x86_64")]
        return Ok(crate::music::call(b) as u64);
        #[cfg(not(target_arch = "x86_64"))]
        {
            // Sound on ARM comes later: "no card".
            b.iter_mut().take(16).for_each(|x| *x = 0);
            return Ok(16);
        }
    }
    // A webcam's pictures (step 738): text, or a picture's bytes.
    #[cfg(target_arch = "x86_64")]
    if which == 61 {
        // Checked above: mapped, writable and the program's own.
        let b = unsafe { core::slice::from_raw_parts_mut(buf as *mut u8, len as usize) };
        return Ok(crate::usbvideo::call(b) as u64);
    }
    // Bluetooth (step 627): packets for its program, words for the others.
    #[cfg(target_arch = "x86_64")]
    if which == 62 {
        let radio = sched::with_current_process(|p| p.kind(handle)).flatten() == Some(Kind::Radio);
        // Checked above: mapped, writable and the program's own.
        let b = unsafe { core::slice::from_raw_parts_mut(buf as *mut u8, len as usize) };
        return Ok(crate::usbblue::call(b, radio) as u64);
    }
    // Sound coming in (step 889): text, or the samples themselves.
    #[cfg(target_arch = "x86_64")]
    if which == 56 {
        // Checked above: mapped, writable and the program's own.
        let b = unsafe { core::slice::from_raw_parts_mut(buf as *mut u8, len as usize) };
        return Ok(crate::soundin::call(b) as u64);
    }
    let text = match which {
        22 => Some(crate::mounts::listing()),
        // The volumes there now, for the desk's disk icons (S-184).
        58 => Some(crate::mounts::volumes()),
        // HANGS (S-184): the freeze finder's record of the last stall.
        59 if args().trim() == "beat" => {
            crate::watchdog::desk_beat();
            // The desk shows a dot while a camera looks (step 741).
            #[cfg(target_arch = "x86_64")]
            let on = crate::usbvideo::on();
            #[cfg(not(target_arch = "x86_64"))]
            let on = false;
            // And the Bar shows Bluetooth (step 628).
            #[cfg(target_arch = "x86_64")]
            let blue = crate::usbblue::for_the_bar();
            #[cfg(not(target_arch = "x86_64"))]
            let blue = 0;
            Some(alloc::format!("{}{}", if on { 'c' } else { '-' }, blue))
        }
        59 => Some(crate::watchdog::text()),
        // TUNE (steps 1477, 1480, 1481).
        57 => Some(crate::tune::call(&args())),
        23 => Some(crate::mounts::mount(&args())),
        24 => Some(crate::mounts::dismount(&args())),
        26 => Some(crate::iostat::listing()),
        28 => Some(crate::syscheck::text()),
        29 => Some(crate::process::last_stop_text()),
        31 => Some(crate::syscheck::chain_text()),
        32 => Some(task_words(&args())),
        33 => Some(crate::sensors::text()),
        // ENERGY (step 579): the package energy counter.
        46 => Some(crate::energy::text()),
        // One directory of a mounted volume (step 1353).
        47 => Some(crate::mounts::list_under(&args())),
        // SOUND OUT (step 1389): auto, line, front or hdmi in the buffer.
        #[cfg(target_arch = "x86_64")]
        48 => Some(crate::usbaudio::set_output(&args())),
        #[cfg(not(target_arch = "x86_64"))]
        48 => Some(alloc::string::String::from("no usb card\nchosen auto\n")),
        // The disk map for the installer and dual boot (steps 230, 231, 673).
        34 => Some(crate::mounts::disk_map()),
        // DISKHEALTH (step 763): the NVMe health log.
        #[cfg(target_arch = "x86_64")]
        41 => Some(crate::nvme::health_text()),
        // DISKS (step 1395): every NVMe drive; "speed" also times reads.
        #[cfg(target_arch = "x86_64")]
        50 => Some(crate::nvme::disks_text(&args())),
        #[cfg(not(target_arch = "x86_64"))]
        50 => Some(alloc::string::String::new()),
        // IMAGE WRITE (step 763): a header line and whole blocks.
        #[cfg(target_arch = "x86_64")]
        52 => {
            // Checked above: mapped and the program's own.
            let b = unsafe { core::slice::from_raw_parts(buf as *const u8, len as usize) };
            Some(crate::mounts::image_write(b))
        }
        #[cfg(not(target_arch = "x86_64"))]
        52 => Some(alloc::string::String::from("error no USB sticks on this build\n")),
        // USB SPEED (step 1407): every stick timed, and how it is driven.
        #[cfg(target_arch = "x86_64")]
        51 => Some(crate::usbstore::speed_text()),
        #[cfg(not(target_arch = "x86_64"))]
        51 => Some(alloc::string::String::new()),
        // AMBIENT (step 1471): `rain 30`, `off`, or nothing for what plays.
        #[cfg(target_arch = "x86_64")]
        54 => Some(crate::hda::ambient(&args())),
        #[cfg(not(target_arch = "x86_64"))]
        56 => Some(alloc::string::String::from("error recording on ARM comes later (AMD64 first)")),
        #[cfg(not(target_arch = "x86_64"))]
        61 => Some(alloc::string::String::from("error cameras on ARM come later (AMD64 first)")),
        #[cfg(not(target_arch = "x86_64"))]
        62 => Some(alloc::string::String::from("adapter absent")),
        #[cfg(not(target_arch = "x86_64"))]
        63 => Some(alloc::string::String::from("card none\n")),
        #[cfg(not(target_arch = "x86_64"))]
        55 => Some(alloc::string::String::from("error the network on ARM comes later (AMD64 first)")),
        #[cfg(not(target_arch = "x86_64"))]
        54 => Some(alloc::string::String::from("Ambient: off.\n")),
        // NTP, ROUTE, TRACE, DNS (step 250): the words in the buffer.
        #[cfg(target_arch = "x86_64")]
        42 => Some(crate::net::tools(&args())),
        #[cfg(not(target_arch = "x86_64"))]
        42 => Some(alloc::string::String::from("error the network on ARM comes later (AMD64 first)\n")),
        #[cfg(not(target_arch = "x86_64"))]
        41 => Some(alloc::string::String::from("none\n")),
        // CLIP (step 771): set, add or get the clipboard's text.
        44 => {
            // Checked above: mapped and the program's own.
            let b = unsafe { core::slice::from_raw_parts(buf as *const u8, len as usize) };
            let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
            Some(crate::clip::run(&b[..end], len as usize))
        }
        // LOCK (step 768): now, pin <sum>, pin off, state.
        43 => Some(crate::lock::run(&args())),
        // PRINTERS (step 708): the USB printers and their Device IDs.
        #[cfg(not(target_arch = "x86_64"))]
        45 => Some(alloc::string::String::new()),
        #[cfg(target_arch = "x86_64")]
        45 => Some({
            let list = crate::usb::PRINTERS.lock();
            let mut t = alloc::string::String::new();
            for l in list.iter() {
                t.push_str(l);
                t.push('\n');
            }
            t
        }),
        // INSTALL DO, UNDO and CHECK (steps 674 to 681): the plan's words,
        // then after a NUL the Windows script, may fill the buffer.
        35 => {
            // Checked above: mapped and the program's own.
            let b = unsafe { core::slice::from_raw_parts(buf as *const u8, len as usize) };
            let end = b.windows(2).position(|w| w == [0, 0]).unwrap_or(b.len());
            Some(crate::install::run(core::str::from_utf8(&b[..end]).unwrap_or("")))
        }
        // The firmware's boot list (step 682) and the restart into Windows (683).
        #[cfg(target_arch = "x86_64")]
        36 => Some(crate::efi::list_text()),
        // The start menu's look (step 806): "menu", "menu neo|classic|switch".
        #[cfg(target_arch = "x86_64")]
        37 if args().starts_with("menu") => Some(match crate::efi::start_menu(args()[4..].trim()) {
            Ok(look) => alloc::format!("menu {}\n", look),
            Err(e) => alloc::format!("error {}\n", e),
        }),
        // The BIOS setup at the next start (round 107).
        #[cfg(target_arch = "x86_64")]
        37 if args().starts_with("setup") => Some(match crate::efi::ask_setup() {
            Ok(()) => alloc::string::String::from("setup\n"),
            Err(e) => alloc::format!("error {}\n", e),
        }),
        #[cfg(target_arch = "x86_64")]
        37 if args().starts_with("first ") => Some(match crate::efi::put_first(args().ends_with("neo")) {
            Ok(n) => alloc::format!("first {:04X}\n", n),
            Err(e) => alloc::format!("error {}\n", e),
        }),
        #[cfg(target_arch = "x86_64")]
        37 => Some(match crate::efi::windows_entry() {
            Some(n) => match crate::efi::set_boot_next(n) {
                Ok(()) => alloc::format!("next {:04X}\n", n),
                Err(e) => alloc::format!("error {}\n", e),
            },
            None if !crate::efi::available() => alloc::string::String::from("error no UEFI here\n"),
            None => alloc::string::String::from("error the firmware has no Windows Boot Manager entry\n"),
        }),
        #[cfg(not(target_arch = "x86_64"))]
        36 => Some(alloc::string::String::from("none\n")),
        #[cfg(not(target_arch = "x86_64"))]
        37 => Some(alloc::string::String::from("error UEFI boot entries on ARM come later (AMD64 first)\n")),
        _ => None,
    };
    #[cfg(target_arch = "x86_64")]
    let text = if let Some(t) = text {
        t
    } else {
        match which {
            0 => crate::usb::listing(),
            1 => crate::pci::listing(),
            2 => crate::smp::listing(),
            3 => crate::sched::listing(),
            4 => crate::version_text(),
            5 => crate::process::last_stop_text(),
            6 => crate::cpufeat::listing(&crate::cpufeat::Features::read()),
            7 => crate::pci::video_text(),
            8 => crate::hda::listing(),
            9 => crate::hda::chime(),
            10 => crate::hda::play(crate::hda::Tune::Frula),
            11 => crate::hda::play(crate::hda::Tune::Knock),
            12 => crate::hda::play(crate::hda::Tune::Truba),
            13 => crate::bench::cores(),
            14 => crate::bench::primes_events(),
            15 => crate::gfx::board(false),
            16 => crate::gfx::board(true),
            17 => crate::hda::set_profile(crate::hda::Profile::Studio),
            18 => crate::hda::set_profile(crate::hda::Profile::Everyday),
            19 => crate::diskfs::check_text(),
            20 => crate::net::listing(),
            21 => crate::net::ping(),
            25 => crate::gfx::edid_over_cable(),
            27 => crate::acpi::numa_text(),
            30 => crate::gfx::mode_text(),
            // GFX FLIP (step 1260): about five seconds, all put back.
            63 => crate::xe::test(),
            38 => crate::hda::chime_side(true),
            39 => crate::hda::chime_side(false),
            // Step 867: a clip the program put in the buffer (16-bit mono
            // samples at 24 kHz). Checked above: mapped and its own.
            40 => {
                // The clip's buffer comes from the TLSF real-time pool
                // (step 777): the same short time every time.
                let n = (len as usize / 2).min(crate::hda::CLIP_RATE);
                match crate::mem::tlsf::RtBuf::new(2 * n) {
                    Some(mut b) => {
                        let bytes = b.bytes();
                        unsafe { core::ptr::copy_nonoverlapping(buf as *const u8, bytes.as_mut_ptr(), 2 * n) };
                        let clip = unsafe { core::slice::from_raw_parts(bytes.as_ptr() as *const i16, n) };
                        crate::hda::play_clip(clip)
                    }
                    None => {
                        let mut clip = alloc::vec![0i16; n];
                        unsafe {
                            core::ptr::copy_nonoverlapping(buf as *const u8, clip.as_mut_ptr() as *mut u8, 2 * n)
                        };
                        crate::hda::play_clip(&clip)
                    }
                }
            }
            // Step 797: a game's stereo mix (16-bit left, right at 24
            // kHz, 0.9 s at most); returns at once.
            49 => {
                let n = (len as usize / 4).min(crate::hda::CLIP_RATE) * 2;
                let mut mix = alloc::vec![0i16; n];
                unsafe { core::ptr::copy_nonoverlapping(buf as *const u8, mix.as_mut_ptr() as *mut u8, 2 * n) };
                crate::hda::play_stereo(&mix)
            }
            // Step 1468: a moment (16-bit mono, 24 kHz, 1 s at most) over
            // what plays now; returns at once.
            53 => {
                let n = (len as usize / 2).min(crate::hda::CLIP_RATE);
                let mut clip = alloc::vec![0i16; n];
                unsafe { core::ptr::copy_nonoverlapping(buf as *const u8, clip.as_mut_ptr() as *mut u8, 2 * n) };
                crate::hda::play_moment(clip)
            }
            _ => return Err(ERR_NOT_FOUND),
        }
    };
    #[cfg(not(target_arch = "x86_64"))]
    let text = if let Some(t) = text {
        t
    } else {
        match which {
            0 | 1 => alloc::string::String::new(),
            2 => crate::smp::listing(),
            3 => crate::sched::listing(),
            4 => crate::version_text(),
            5 => crate::process::last_stop_text(),
            6 => alloc::string::String::from("CPU profiles are for x86_64 PCs so far (docs/CPU-PROFILES.md).\n"),
            7 => {
                let (w, h, pitch) = crate::display::mode();
                alloc::format!("aperture=0 screen={} mode={}x{}\n", h * pitch, w, h)
            }
            13 | 14 => alloc::string::String::from("cores=0 one=0 all=0\n"),
            8..=12 | 17 | 18 | 38..=40 | 49 | 53 => {
                alloc::string::String::from("Sound on ARM comes later (step 146 is HD Audio on PCs).\n")
            }
            15 | 16 => {
                let (w, h, pitch) = crate::display::mode();
                alloc::format!(
                "record id=0000:0000 w={} h={} bpp=32 pitch={} aperture=0 edid=0 hz=0 maxhz=0 bits=0 hdr=0 native=0 xe=0 class=0 classnow=0\nScreen: {} x {} (ramfb). Neo RTG on ARM comes after the PC (AMD64 first).\n",
                w, h, pitch, w, h
            )
            }
            19 => crate::diskfs::check_text(),
            20 | 21 => alloc::string::String::from(
                "Network on ARM comes later (AMD64 first; step 625 is the PC's LAN and Wi-Fi).\n",
            ),
            25 => alloc::string::String::from("GFX EDID reads over the cable of an Intel Arc card (PCs first).\n"),
            27 => alloc::string::String::from(
                "NUMA nodes on ARM come from the device tree later (AMD64 first); one node is assumed.\n",
            ),
            30 => {
                let (w, h, _) = crate::display::mode();
                alloc::format!(
                    "Mode now: {} x {} (ramfb). Neo RTG's modes on ARM come after the PC (AMD64 first).\n",
                    w,
                    h
                )
            }
            _ => return Err(ERR_NOT_FOUND),
        }
    };
    let n = text.len().min(len as usize);
    // Checked above: mapped, writable and the program's own.
    let out = unsafe { core::slice::from_raw_parts_mut(buf as *mut u8, n) };
    out.copy_from_slice(&text.as_bytes()[..n]);
    Ok(text.len() as u64)
}

/// With `now` it does not wait: 0 when nothing was typed (step 1434).
fn read_input(handle: u64, buf: u64, len: u64, now: bool) -> Result<u64, u64> {
    match sched::with_current_process(|p| p.kind(handle)).flatten() {
        Some(Kind::Console) => {}
        Some(_) => return Err(ERR_DENIED),
        None => return Err(ERR_BAD_HANDLE),
    }
    let len = len.min(MAX_READ);
    if len == 0 || !range_ok(buf, len, true) {
        return Err(ERR_BAD_POINTER);
    }
    // Checked above: mapped, writable and the program's own. The kernel
    // buffer keeps the program's memory out of the interrupt path.
    let mut tmp = [0u8; 256];
    let tmp_part = &mut tmp[..len.min(256) as usize];
    let n = if now { crate::input::take(tmp_part) } else { crate::input::read(tmp_part) };
    unsafe { core::ptr::copy_nonoverlapping(tmp.as_ptr(), buf as *mut u8, n) };
    Ok(n as u64)
}

/// Waits for the interrupt line behind `handle`; returns how many times
/// it fired. Fails once the kernel has taken the line back.
/// Waits on the interrupt behind `handle`, and also on the one behind
/// handle `also - 1` when `also` is not 0.
fn irq_wait(handle: u64, also: u64) -> Result<u64, u64> {
    let line = |h: u64| match sched::with_current_process(|p| (p.kind(h), p.irq_line(h))) {
        Some((_, Some(line))) => Ok(line),
        Some((Some(_), None)) => Err(ERR_DENIED),
        _ => Err(ERR_BAD_HANDLE),
    };
    let first = line(handle)?;
    let r = if also == 0 { crate::irq::wait(&[first]) } else { crate::irq::wait(&[first, line(also - 1)?]) };
    r.ok_or(ERR_DENIED)
}

/// Keyboard bytes go to the port behind `target` (a send right is enough),
/// or back to the console with `NO_HANDLE`. Needs the key focus capability.
/// With `hold` 1 the window in focus also holds the mouse and hears keys go
/// down and up (step 1632); 2 lets them go.
fn focus_keys(handle: u64, target: u64, hold: u64) -> Result<u64, u64> {
    match sched::with_current_process(|p| p.kind(handle)).flatten() {
        Some(Kind::KeyFocus) => {}
        Some(_) => return Err(ERR_DENIED),
        None => return Err(ERR_BAD_HANDLE),
    }
    let port = if target == NO_HANDLE { None } else { Some(port(target, RIGHT_SEND)?) };
    match (hold, port) {
        (1, Some(p)) => crate::input::hold(p),
        // The same, and the pointer waits at this place meanwhile.
        (h, Some(p)) if h & 0xFFFF == 1 => {
            crate::pointer::place((h >> 16 & 0xFFFF) as i64, (h >> 32 & 0xFFFF) as i64);
            crate::input::hold(p);
        }
        (2, _) => crate::input::let_go(),
        (_, port) => crate::input::set_focus(port),
    }
    Ok(0)
}

/// The keyboard layout: a keyboard driver (typing capability) sets it when
/// Alt+Shift switches it, the display service (key focus) when the Bar's
/// switch is clicked. 0 or 1 sets it, 2 goes to the next one (US, Latin,
/// Cyrillic, step 374), 3 only asks, 4 sets Serbian Cyrillic. Neo DOS
/// (the console) may set it too: ENVARC:kbd at start, `SETENV kbd`.
/// A keyboard driver's change and the Bar's switch are the user's, so the
/// desk keeps them in ENVARC:kbd (the owner's Cyrillic test, 9.12.2026:
/// after a restart the layout was US again).
fn keyboard_layout(handle: u64, op: u64) -> Result<u64, u64> {
    let by_user = match sched::with_current_process(|p| p.kind(handle)).flatten() {
        Some(Kind::Typing) => true,
        Some(Kind::KeyFocus) => op == 2,
        Some(Kind::Console) => false,
        Some(_) => return Err(ERR_DENIED),
        None => return Err(ERR_BAD_HANDLE),
    };
    let set = |layout: u64| {
        if by_user {
            crate::input::user_layout(layout)
        } else {
            crate::input::set_layout(layout)
        }
    };
    match op {
        0 | 1 => set(op),
        2 => set((crate::input::layout() + 1) % crate::input::LAYOUTS_SHOWN),
        4 => set(2),
        3 => {}
        // Sticky keys (step 152): 5 off, 6 on; 7 asks the layout with
        // sticky keys in bit 8 (the PS/2 keyboard service, every key).
        5 | 6 => crate::input::set_sticky(op == 6),
        // Steps 1505 and 1506: a setting of the keys or the mouse, which
        // one in the high half, from Neo DOS only.
        #[cfg(target_arch = "x86_64")]
        _ if op >> 32 != 0 && !by_user => {
            return if crate::keys::set(op >> 32, op & 0xFFFF_FFFF) { Ok(0) } else { Err(ERR_DENIED) };
        }
        7 => return Ok(crate::input::layout() | (crate::input::sticky() as u64) << 8),
        _ => return Err(ERR_DENIED),
    }
    Ok(crate::input::layout())
}

fn share(pages: u64) -> Result<u64, u64> {
    let sh = process::Shared::new(pages).ok_or(ERR_DENIED)?;
    crate::display::note_shared(&sh);
    sched::with_current_process(|p| p.grant(Cap::Shared(sh))).ok_or(ERR_BAD_HANDLE)
}

fn send_handle(handle: u64, tag: u64, a0: u64, pass: u64) -> Result<u64, u64> {
    let target = port(handle, RIGHT_SEND)?;
    let cap = match sched::with_current_process(|p| p.cap(pass)).flatten().ok_or(ERR_BAD_HANDLE)? {
        // The receiver may send to a passed port, not take its messages.
        Cap::Port { port, rights } => Cap::Port { port, rights: rights & RIGHT_SEND },
        cap => cap,
    };
    let mut m = ipc::Message::new(tag, [a0, pass, sched::current_id()]);
    m.cap = Some(cap);
    target.send(m);
    Ok(0)
}

/// `alone` 1: the new program may not look ports up either, so what it is
/// passed is all it ever has (the document filters, step 1667).
fn spawn(file_handle: u64, pass: u64, alone: u64) -> Result<u64, u64> {
    let (name, data) = file(file_handle)?;
    let data = data.bytes();
    let caps = if pass == NO_HANDLE {
        alloc::vec![]
    } else {
        alloc::vec![sched::with_current_process(|p| p.cap(pass)).flatten().ok_or(ERR_BAD_HANDLE)?]
    };
    // A program started by another may look ports up if its parent may.
    let lookup = alone != 1 && sched::with_current_process(|p| p.may_lookup).unwrap_or(false);
    let id = process::spawn_elf(name, data, caps, lookup).map_err(|_| ERR_DENIED)?;
    sched::with_current_process(|p| p.add_child(id));
    Ok(id)
}

fn print(ptr: u64, len: u64) -> Result<u64, u64> {
    let b = user_bytes(ptr, len).ok_or(ERR_BAD_POINTER)?;
    for &c in b {
        // Text, backspace, and UTF-8 bytes (for č, ž, ...) pass; other
        // control bytes show as '?'.
        crate::arch::putc(if c == b'\n' || c == 0x08 || (0x20..0x7F).contains(&c) || c >= 0x80 { c } else { b'?' });
    }
    crate::console::tee(b);
    if sched::current_name() == crate::display::NAME {
        crate::watchdog::desk_says(b);
    }
    Ok(len)
}

fn find_port(ptr: u64, len: u64) -> Result<u64, u64> {
    if !sched::with_current_process(|p| p.may_lookup).unwrap_or(false) {
        return Err(ERR_DENIED);
    }
    let name = user_bytes(ptr, len).and_then(|b| core::str::from_utf8(b).ok()).ok_or(ERR_BAD_POINTER)?;
    let port = ipc::find(name).ok_or(ERR_NOT_FOUND)?;
    sched::with_current_process(|p| p.grant(Cap::new(port, RIGHT_SEND))).ok_or(ERR_BAD_HANDLE)
}

/// Takes the next message from a port; with `poll`, returns
/// `ERR_NOT_FOUND` at once instead of waiting when there is none.
fn recv(handle: u64, buf: u64, poll: bool) -> Result<u64, u64> {
    if !range_ok(buf, 6 * 8, true) {
        return Err(ERR_BAD_POINTER);
    }
    let p = port(handle, RIGHT_RECV)?;
    let m = if poll { p.try_recv().ok_or(ERR_NOT_FOUND)? } else { p.recv() };
    let reply = match m.reply {
        Some(r) => sched::with_current_process(|p| p.grant(Cap::new(r, RIGHT_SEND))).unwrap_or(NO_HANDLE),
        None => NO_HANDLE,
    };
    let passed = match m.cap {
        Some(c) => sched::with_current_process(|p| p.grant(c)).unwrap_or(NO_HANDLE),
        None => NO_HANDLE,
    };
    let out = [m.tag, m.args[0], m.args[1], m.args[2], reply, passed];
    // Checked above: mapped, writable and the program's own.
    unsafe { core::ptr::copy_nonoverlapping(out.as_ptr(), buf as *mut u64, 6) };
    Ok(0)
}
