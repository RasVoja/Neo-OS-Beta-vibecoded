#!/bin/sh
# Boot tests for Fortress on x86_64 under QEMU.
#   1. Normal boot: banner, memory map, self-tests (exceptions, frames, paging,
#      heap, timer and scheduler), exit status 33 (pass).
#   2. Page fault: reading unmapped memory must be reported, then exit 35 (kernel panic).
#   3. Stack overflow: must hit the guard page and be reported as a double fault.
#   2c. Deadlock: a kernel lock taken twice is found by the freeze finder (S-184).
#   4. Neo DOS: a short session typed on the serial console (with BOOTLOG);
#      Dijana gives a tip after each error and says good night at the end.
#   5. Neo DOS typed on the PS/2 keyboard (QEMU's sendkey), through the
#      keyboard service in user mode.
#   6. USB: an xHCI controller with a USB keyboard, mouse and tablet plugged
#      in; each is set up, and the keyboard and mouse found as boot devices.
#   7. Neo DOS typed on the USB keyboard and the pointer moved by the USB
#      mouse (QEMU's sendkey and mouse_move), with no PS/2 input at all.
#      7b, 7c: typing on a controller with only MSI, and on one with no
#      message interrupts (the USB thread polls).
#   8. The same keyboard and mouse behind a USB hub, as on a PC whose
#      front ports or keyboard have a hub inside.
#   9. Without QEMU's test exit device (and Neo DOS's USB and PCI lists), as on a real PC: when Neo DOS ends
#      the kernel switches the machine off through ACPI (sleep state S5).
#  10. Hot-plug: a USB keyboard plugged in after boot types into Neo DOS,
#      then is pulled out; its slot and memory are given back. (Runs
#      before 9, which leaves out the test exit device.)
#  11. Hot-plug behind a hub: a keyboard plugged into a hub port after
#      boot is set up and pulled out; then a second hub with a keyboard on it
#      is plugged in and pulled out as a whole.
#  12. Shut down from the Neo menu on the Bar, with the mouse only.
set -e
cd "$(dirname "$0")/.."
input=""
extra=""
# The test exit device; boot 9 leaves it out to see the machine switch off.
exitdev="-device isa-debug-exit,iobase=0xf4,iosize=0x04"
cargo build --release
kernel=target/x86_64-unknown-none/release/fortress
bootfs=$(./scripts/make-bootfs.sh x86_64)
# The disk (DH0:) holds the same programs with its own README.
disk=$(./scripts/make-bootfs.sh x86_64 disk)
log=$(mktemp)
sock=$(mktemp -u)
rwdisk=$(mktemp)
trap 'rm -f "$log" "$sock" "$rwdisk"' EXIT
# Boots use the disk read-only, unless a test asks for a writable copy
# (fresh_disk), which the boot may then change.
diskopt="readonly=on"
diskfile="$disk"
diskdev="-device virtio-blk-pci,drive=d0,disable-modern=on"
fresh_disk() { cp "$disk" "$rwdisk"; diskfile="$rwdisk"; diskopt="cache=writethrough"; }
read_only_disk() { diskfile="$disk"; diskopt="readonly=on"; }

boot() { # $1 = kernel command line; sets $status, output in $log
    set +e
    # Typed input (for neo.shell) comes from $input, after a second.
    (sleep 1; printf "$input") | timeout "${longest:-30}" qemu-system-x86_64 -machine q35 -m 512M -display none -serial stdio -no-reboot \
        $exitdev \
        -drive file="$diskfile",format=raw,if=none,id=d0,$diskopt \
        $diskdev \
        -kernel "$kernel" -initrd "$bootfs" $extra -append "$1" >"$log" 2>&1
    status=$?
    set -e
    echo "--- boot: $1 (exit $status)"
    cat "$log"
}
fail() { echo "BOOT TEST FAILED: $1"; exit 1; }
expect() { grep -q "$1" "$log" || fail "missing \"$1\""; }

extra="-smp 4"
# Step 1174: the self-test boot runs with Bedem's walls (neo.mungwall),
# so every kernel test also checks that no heap block is written past.
boot "neo.test neo.mungwall"
extra=""
[ "$status" -eq 33 ] || fail "exit status $status, expected 33"
expect "Neo Boing Platinum OS: Fortress"
expect "Release 0.1-dev, test build "
# Four processors and the power registers, from the ACPI tables; all four
# are started and share the jobs of the self-test (step 124).
expect "SMP: 4 processors listed, 4 running (local APIC IDs 0,1,2,3)."
expect "Self-test: webcam ok"
expect "Self-test: HDR from the EDID ok (PQ true, HLG true, 603 nits, BT.2020 true)"
# Steps 497 to 501: NX, global kernel pages, SMEP and UMIP where the
# processor has them; the entries carry the right bits.
expect "Self-test: page protection ok"
expect "^Page protection: NX on, global kernel pages on, SMEP .*SMAP not yet; 1 GiB pages: not used (steps 497 to 501)."
expect "Self-test: TLSF real-time allocator ok (512 blocks x 8 rounds, pool whole again"
# Step 777 (round 77): the TLSF timing test, counted in steps, not cycles.
expect "Self-test: TLSF.* [0-3] steps per allocation and [0-3] per free at most (constant time)"
expect "Self-test: jobs on every processor ok (256 jobs on 4 of 4 processors)"
expect "Self-test: a block per processor ok (4 blocks"
expect "ACPI [0-9.+]*: 4 CPUs, I/O APIC at 0xfec00000, [0-9]* interrupt overrides, power off ready."
expect "Exception handlers installed."
# Step 495: the CPU profile (QEMU's default processor is Base AMD64 or Middle).
expect "^CPU profile: \\(Base AMD64 (x86-64-v1)\\|Middle (x86-64-v2)\\|Zen 2 / Intel 10th gen class (x86-64-v3)\\) on "
expect "^CPU FPU: x87 yes, MMX yes, SSE2 yes, "
expect "^CPU MMU: NX [a-z]*, global pages yes, PAT yes, .*-bit virtual, [0-9]*-bit physical addresses."
expect "Usable RAM: 5[01][0-9] MiB"
expect "Fortress is up."
expect "Self-test: breakpoint caught"
expect "Free memory 5[01][0-9] MiB"
expect "Self-test: frame allocator ok"
expect "Kernel page tables active: 4 GiB identity mapped"
expect "Self-test: page tables ok"
expect "Self-test: heap ok"
expect "^Bedem (Mungwall): walls around every kernel heap block (neo.mungwall)."
expect "^Self-test: Bedem ok ([0-9]* blocks walled, a write past a block caught)"
[ "$(grep -c '^Bedem: the wall' "$log")" -eq 1 ] || fail "Bedem: a heap wall was written over outside its own test"
expect "Timer running at 100 Hz"
expect "Self-test: scheduler ok"
expect "Self-test: sleep and park ok"
expect "Self-test: message ports ok"
expect "Self-test: FP registers across switches ok"
expect "Hello from ring 3!"
expect "Program peek stopped: page fault"
expect "Program halt stopped: general protection fault"
expect "Self-test: user mode ok (6 programs"
expect "Hello from Rust in user mode!"
expect "fib(50) = 12586269025"
expect "Self-test: Rust programs ok"
expect "Program crash stopped: general protection fault\|Program crash stopped: page fault"
expect "Grim Reaper: Guru Meditation #0000000[DE]\.[0-9A-F]\{8\}; the system carries on."
expect "Boot image at 0x[0-9a-f]*: 76 files"
expect "bin/hello-rust ("
expect "Self-test: boot image ok (76 files"
# Step 342: the system volume checked against its SHA-256 list.
expect "^System volume: 75 files whole (SHA-256), read only."
expect "runner: README says: Neo Boing Platinum OS boot image"
expect "runner: bin/crash was stopped, as it should be"
expect "Disk: virtio, [0-9]* sectors"
expect "Self-test: disk ok (13 files on [0-9]* KiB, programs match the boot image, hello-rust ran from the disk, disk is read-only, writes refused, 0 frames leaked)"
expect "Self-test: faulty program stopped ok"
expect "Hello through the console service!"
expect "6 x 7 = 42 (a longer line, sent in pieces of 16 bytes)"
expect "Self-test: console service ok (client exit 0"
expect "Screen: VGA (Bochs display) 800x600 at 0xfd000000"
expect "Self-test: mouse and pointer ok (3 packets through IRQ 12, pointer at (440, 330) with button 1, arrow drawn, window dragged, 0 frames leaked)"
expect "Self-test: clicks and keys in a window ok (click turned the disc, typing showed in the window, the Bar listed it, it minimized and came back, resized and maximized, its close box closed it and its memory was given back, program ended with 12, keys reach the console after, Welcome closed and came back, 0 frames leaked)"
expect "Self-test: terminal window ok (text shown in its window, a key typed there reached the console, it showed 13 bytes, 0 frames leaked)"
expect "Self-test: shared-memory ring ok (1024 KiB through a 64 KiB ring, 0 bytes wrong, [0-9]* doorbells, writer waited [0-9]* times, 0 frames leaked)"
expect "Self-test: layout switch on the Bar ok (Bar showed US, showed SR after the driver switched, a click went on to Cyrillic, another switched back, 0 frames leaked)"
expect "Self-test: screen grab (QOI) ok ([0-9]* bytes for 97x13, back the same: true; the [0-9]*x[0-9]* screen in [0-9]* KiB)"
expect "Self-test: RAM: and RAD: in memory ok (wrote and read 11 bytes, a damaged file refused, room back; RAM: may grow to [0-9]* MiB, RAD: to [0-9]* MiB)"
expect "Self-test: a program's window ok (hello-window ended with 0, 4 of 4 pixels of its window right, 0 frames leaked)"
expect "Self-test: window pictures, screens and desk keys ok (dragged in"
expect "Self-test: Calculator tile ok (7\*6= shows 42, C clears, 1/0= gave 1 tip, 0 frames leaked)"
expect "Self-test: display service ok (800x600 drawn from user mode at 0x[0-9a-f]*, 8 of 8 pixels right, Dijana [0-9]* pixels and moving (1 tip after an error), clock redrawn [2-9][0-9]* times, 0 frames leaked)"
expect "Self-test: keyboard service ok (38 keys typed .Hi 42.n.*z.*n.*. through IRQ 1, driver ended with 13, 0 frames leaked)"

# The same self-test on a writable copy of the disk: files are written,
# rewritten and deleted, and the host's tar still reads the image.
fresh_disk
boot "neo.test"
[ "$status" -eq 33 ] || fail "writable disk: exit status $status, expected 33"
expect "Self-test: disk ok (13 files on [0-9]* KiB, programs match the boot image, hello-rust ran from the disk, written, rewritten and deleted files, 0 frames leaked)"
tar -tf "$rwdisk" >/dev/null 2>&1 || fail "tar cannot read the disk after writing"
[ "$(tar -tf "$rwdisk" | grep -c '^selftest/note.txt$')" -eq 3 ] || fail "the disk does not hold the three entries of note.txt (first, second, deleted)"
[ "$(tar -xOf "$rwdisk" selftest/note.txt | head -c 5)" = "first" ] || fail "tar does not read the first copy"
read_only_disk

boot "neo.test=pagefault"
[ "$status" -eq 35 ] || fail "exit status $status, expected 35"
expect "CPU EXCEPTION 14: page fault"
expect "page fault at 0x0000004000000000: read on a missing page, kernel mode"
expect "FORTRESS PANIC: unhandled CPU exception 14"
expect "Software Failure. The system has to stop."
expect "Guru Meditation #8000000E\."
expect "Don.t panic: something went wrong with the universe."

boot "neo.test=stackoverflow"
[ "$status" -eq 35 ] || fail "exit status $status, expected 35"
expect "CPU EXCEPTION 8: double fault"
expect "kernel stack overflow"
expect "Guru Meditation #80000008\."

# 2c. The freeze finder (S-184): a kernel lock taken twice is a deadlock;
# the waiter names both places (file and line) on the serial port and in
# the red box, then the PC stays stopped (QEMU ends by the timeout).
boot "neo.test=deadlock"
expect "FREEZE: a kernel lock is never let go (deadlock)."
expect "^Waits at:  fortress/src/start_x86_64.rs:[0-9]*"
expect "^Taken at:  fortress/src/start_x86_64.rs:[0-9]* (never let go)"

# 2d. Anti freeze (step 1638): the desk ends (a panic), then stands still
# (a loop that never calls the kernel); its keeper starts it again both
# times, Neo DOS goes on and sets the look anew, and HANGS says why.
input='setenv look workbench\rhangs test\rwait 2\rhangs\rhangs test stuck\rwait 13\recho still here\rhangs\rwait 1\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "exit status $status, expected 33"
expect "panic: HANGS TEST: the desk ended on purpose (display/src/main.rs:[0-9]*)"
expect "Up [0-9]* s, comeback 1 since the start"
expect "FREEZE: the desk has not drawn for 10 seconds"
expect "Why: it did not draw for 10 seconds, so it was ended"
expect "Up [0-9]* s, comeback 2 since the start"
expect "^still here"
expect "^Display service stopped after"

# Neo DOS: a short session typed on the serial console, on both volumes.
input='help\rinfo\rdir\rtype README\rtype DH0:README\rcd dh0:\rcrash\rnope\rboot:\recho Zdravo, Neo!\rcho Strelice rade\033[He\recho Brisanje Xradi\033[D\033[D\033[D\033[D\010\033[F!\recho DeleteX\033[D\033[3~ radi\r\033[A\033[A\rhistory\recho Nazad na nacrt\033[A\033[A\033[B\033[B\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "exit status $status, expected 33"
expect "Neo DOS 0.7. Type HELP for the commands."
expect "Files: DIR .vol:. .pattern., TYPE <file>, MORE <file>"
expect "  BOOT:  *76 files"
expect "  DH0:  *13 files"
expect "  bin/neodos "
expect "76 files on BOOT:"
expect "Neo Boing Platinum OS boot image"
expect "Neo Boing Platinum OS disk DH0:"
expect "DH0:> crash"
expect "crash was stopped by the system; Neo DOS carries on"
expect "nope: unknown command or program"
# The line as it was typed is looked for in HISTORY: on the serial line the
# kernel's own words (the Grim Reaper window) can come in the middle of it.
expect "^ 10  echo Zdravo, Neo!"
expect "^Zdravo, Neo!"
# Line editing over the serial line (VT100 keys): Home, Left, Backspace, End, Delete.
expect "^Strelice rade"
expect "^Brisanje radi!"
expect "^Delete radi"
# History: Up twice runs "echo Brisanje radi!" again; HISTORY lists the lines;
# Down past the newest brings back the line being typed.
[ "$(grep -c "^Brisanje radi!" "$log")" -eq 2 ] || fail "Up did not bring back an earlier line"
expect "^ 14  echo Brisanje radi!"
expect "^ 15  history"
expect "^Nazad na nacrt"
expect "Neo DOS ended (code 0), [1-9][0-9]* input interrupts."
expect "Display service stopped after [1-9][0-9]* clock redraws; Dijana gave 2 tips and said good night."
expect "Terminal showed [1-9][0-9]* bytes."

# Hidden commands and lines for the day (docs/EASTER-EGGS.md), in a session
# of their own: typed-ahead serial input over 256 bytes is lost.
input='plan9\rulla\rboing\rkoan\rknight\rhaiku\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Easter eggs: exit status $status, expected 33"
expect "^Plan 9: from Bell Labs"
expect "^Ulla! Ulla!"
expect "^Boing! The platinum ball bounces."
expect "BOOT:> koan"
expect "^Ni! Ni! Ni!"
expect "BOOT:> haiku"

# The Grim Reaper box and GURU (docs/AMIGA.md A11), in a session of its own.
input='guru\rcrash\rguru\rguru off\rcrash\rguru again\rguru on\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Grim Reaper: exit status $status, expected 33"
expect "^No program has been stopped since start. Nothing to meditate on."
expect "  .-- Grim Reaper ---"
expect "  | crash was stopped: general protection fault\|  | crash was stopped: page fault"
expect "Guru Meditation #0000000[DE]\.[0-9A-F]\{8\}"
expect "  | Neo DOS and your other programs are fine."
expect "  | Programs stopped since start: [0-9]"
expect "^A stopped program now gets one line."
expect "^Running crash again."
expect "^A stopped program gets the Grim Reaper box again."
[ "$(grep -c '  .-- Grim Reaper' "$log")" -eq 2 ] || fail "Grim Reaper: expected the box twice (crash, GURU), GURU OFF must keep it to one line"

# Neo DOS typed on the PS/2 keyboard: QEMU's monitor presses the keys, the
# keyboard service in user mode turns them into characters.
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 2 'echo Typed on PS/2!\rcho Strelice na PS/2{sendkey home}e{sendkey end}!\recho AXB{sendkey left}{sendkey left}{sendkey delete}C\r{sendkey alt-shift}{sleep 1}echo ;[]\recho {sendkey alt-shift}{sleep 1}qwe;{sendkey apostrophe}\r{sendkey alt-shift}{mouse_move 30 20}{mouse_move 10 5}endcli\r' &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "exit status $status, expected 33"
expect "BOOT:> echo Typed on PS/2!"
expect "Pointer: [1-9][0-9]* moves, at (4[0-9][0-9], 3[0-9][0-9])."
expect "^Typed on PS/2!"
# Alt+Shift switched to Serbian Latin: the keys right of L and P typed č, š, đ.
expect "BOOT:> echo čšđ"
expect "^čšđ"
# The second Alt+Shift: Serbian Cyrillic (step 374); a third brings US back.
expect "^љњечћ"
# Arrows, Home, End and Delete on the PS/2 keyboard.
expect "^Strelice na PS/2!"
expect "^ACB"
expect "Neo DOS ended (code 0)"

# 6. USB: the controller starts, its rings work, all three devices are set up.
# As on a real PC, the controller sits behind a PCI Express root port.
input=""
extra="-device pcie-root-port,id=rp1,chassis=1 -device qemu-xhci,bus=rp1 -device usb-kbd -device usb-mouse -device usb-tablet"
boot "neo.test"
[ "$status" -eq 33 ] || fail "USB boot: exit status $status, expected 33"
expect "PCI: [0-9]* functions on 2 buses."
expect "USB controller at PCI 01:00.0, registers at 0x"
expect "USB: xHCI 1\.[0-9], [0-9]* ports, 3 with a device plugged in, [0-9]* scratchpad pages; command ring ok; interrupts by MSI-X"
expect "USB port [0-9]*: 0627:0001, .*, keyboard (boot protocol), reports on endpoint 0x81, 8 bytes"
# Mice and tablets are read in their own report protocol (step 121): the
# report descriptor says where the buttons, movement and wheel are.
expect "USB port [0-9]*: 0627:0001, .*, mouse (report protocol, 8-bit movement, wheel), reports on endpoint 0x81, 4 bytes"
expect "USB port [0-9]*: 0627:0001, .*, tablet (report protocol, 16-bit positions, wheel), reports on endpoint 0x81, 8 bytes"
expect "Self-test: HID report descriptors ok"
expect "Self-test: USB sound outputs ok"
expect "Self-test: HDMI sound ok"
extra=""

# 7. Neo DOS on the USB keyboard and mouse.
extra="-device qemu-xhci -device usb-kbd -device usb-mouse -monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 3 'abc{sendkey ctrl-x}echo Typed on USB!\r{mouse_move 30 20}{mouse_move 10 5}{sleep 0.3}{mouse_move 0 0 -1}{sleep 0.3}{mouse_move 0 0 -1}{sleep 0.3}endcli\r' &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "USB keyboard: exit status $status, expected 33"
expect "USB keyboard and mouse: reading reports."
expect "USB interrupts: MSI-X on vector 48 (a No-Op command raised one)."
# "abc" then Ctrl+X (AmigaDOS: clear the line), step 122.
expect "BOOT:> abc.*echo Typed on USB!"
expect "^Typed on USB!"
expect "Neo DOS ended (code 0), 0 input interrupts."
expect "Pointer: [1-9][0-9]* moves, at (4[0-9][0-9], 3[0-9][0-9])."
expect "USB: [1-9][0-9]* keys, [1-9][0-9]* mouse reports, [1-9][0-9]* interrupts."
# The wheel (the fifth report): two steps, passed on to the desk.
expect "^Wheel: -*[1-9][0-9]* steps in all"

# 7b and 7c. QEMU's xHCI above uses MSI-X; here a controller with only
# MSI, then one with no message interrupts at all (the USB thread polls):
# typing works both ways.
for mode in "msix=off:MSI" "msi=off,msix=off:polling"; do
    props=${mode%%:*}
    want=${mode#*:}
    extra="-device nec-usb-xhci,$props -device usb-kbd -monitor unix:$sock,server,nowait"
    python3 scripts/sendkeys.py "$sock" 3 'echo Typed with '"$want"'!\rendcli\r' &
    keys=$!
    boot "neo.shell"
    wait $keys || true
    extra=""
    [ "$status" -eq 33 ] || fail "USB keyboard ($want): exit status $status, expected 33"
    expect "command ring ok; interrupts by $want"
    expect "^Typed with $want!"
    if [ "$want" = polling ]; then
        expect "USB controller has no MSI or MSI-X; polling 100 times a second."
        expect "USB: [1-9][0-9]* keys, 0 mouse reports, 0 interrupts."
    else
        expect "USB interrupts: MSI on vector 48 (a No-Op command raised one)."
        expect "USB: [1-9][0-9]* keys, 0 mouse reports, [1-9][0-9]* interrupts."
    fi
done

# 8. Neo DOS on a USB keyboard and mouse behind a hub.
extra="-device qemu-xhci,id=xhci -device usb-hub,bus=xhci.0,port=1 -device usb-kbd,bus=xhci.0,port=1.1"
extra="$extra -device usb-mouse,bus=xhci.0,port=1.3 -monitor unix:$sock,server,nowait -smp 2"
python3 scripts/sendkeys.py "$sock" 3 'echo Through the hub!\r{mouse_move 30 20}usb\rcpu\rendcli\r' &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "USB hub: exit status $status, expected 33"
expect "USB port [0-9]*: 0409:55aa, full speed, slot 1, hub, 8 ports"
expect "USB port [0-9]*\.1: 0627:0001, .*, keyboard (boot protocol)"
expect "USB port [0-9]*\.3: 0627:0001, .*, mouse (report protocol"
expect "^Through the hub!"
# USB lists what is there now, in port order.
expect "^USB port [0-9]*: 0409:55aa, .*, hub, 8 ports"
expect "^USB port [0-9]*\.1: 0627:0001, .*, keyboard (boot protocol)"
expect "^3 USB devices."
# CPU: both processors run (step 124).
expect "^2 processors running of 2 listed"
expect "^CPU  1 (APIC   1, L3 0): "
expect "USB: [1-9][0-9]* keys, [1-9][0-9]* mouse reports, [1-9][0-9]* interrupts."

# 10. A USB keyboard plugged in while Neo DOS runs, used, then pulled out.
# Afterwards the PS/2 keyboard ends Neo DOS.
extra="-device qemu-xhci,id=xhci -monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 3 '{device_add usb-kbd,bus=xhci.0,id=hot}{sleep 2}echo Plugged in!\r{sleep 1}{device_del hot}{sleep 2}endcli\r' &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "USB hot-plug: exit status $status, expected 33"
expect "USB: no keyboard or mouse yet; watching the ports."
expect "Plugged in: USB port [0-9]*: 0627:0001, .*, keyboard (boot protocol)"
expect "^Plugged in!"
expect "Pulled out: USB port [0-9]* (1 device)."
expect "USB hot-plug: 1 plugged in, 1 pulled out."
expect "Neo DOS ended (code 0)"

# 11. Hot-plug behind a hub (its status change endpoint), and a hub
# plugged into a hub. The keyboard that ends Neo DOS stays on the first hub.
extra="-device qemu-xhci,id=xhci -device usb-hub,bus=xhci.0,port=1,id=h1 -device usb-kbd,bus=xhci.0,port=1.1"
extra="$extra -monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 3 '{device_add usb-kbd,bus=xhci.0,port=1.4,id=hot}{sleep 2}{device_del hot}{sleep 2}{device_add usb-hub,bus=xhci.0,port=1.2,id=h2}{sleep 3}{device_add usb-kbd,bus=xhci.0,port=1.2.3,id=k2}{sleep 2}{device_del h2}{sleep 2}endcli\r' &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "USB hot-plug behind a hub: exit status $status, expected 33"
expect "USB port [0-9]*: 0409:55aa, .*, hub, 8 ports, reports on endpoint 0x81"
expect "Plugged in: USB port [0-9]*\.4: 0627:0001, .*, keyboard (boot protocol)"
expect "Pulled out: USB port [0-9]*\.4 (1 device)."
expect "Plugged in: USB port [0-9]*\.2: 0409:55aa, .*, hub, 8 ports"
expect "Plugged in: USB port [0-9]*\.2\.3: 0627:0001, .*, keyboard (boot protocol)"
expect "Pulled out: USB port [0-9]*\.2 (2 devices)."
expect "USB hot-plug: 3 plugged in, 2 pulled out."
expect "Neo DOS ended (code 0)"

# The same disk behind an NVMe controller: read, written and kept as before;
# a disk that is not a Neo disk is read but never written.
fresh_disk
diskdev="-device nvme,drive=d0,serial=neo0001"
boot "neo.test"
[ "$status" -eq 33 ] || fail "NVMe disk: exit status $status, expected 33"
expect "^Disk: NVMe, [0-9]* sectors (16 MiB)"
expect "Self-test: disk ok (13 files on [0-9]* KiB, programs match the boot image, hello-rust ran from the disk, written, rewritten and deleted files, 0 frames leaked)"
tar -tf "$rwdisk" >/dev/null 2>&1 || fail "tar cannot read the NVMe disk after writing"
head -c 4194304 /dev/zero > "$rwdisk"
input='info\rwrite dh0:x no\rdiskhealth\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "NVMe disk of someone else's: exit status $status, expected 33"
expect "^Disk: NVMe, [0-9]* sectors (4 MiB), read only (not a Neo disk)"
expect "^DH0: is a 16 MiB memory disk"
expect "(disk, read and write, [0-9]* KiB free)"
expect "Wrote 2 bytes to dh0:x"
# Step 763: the NVMe health log.
expect "^NVMe disk: QEMU NVMe Ctrl"
expect "^Verdict: the disk is healthy."
# Steps 279, 768 and 771 (17 December 2026): Renewal with nothing
# installed, the lock screen's PIN, the clipboard in both scripts and the
# last command's whole output.
input='renewal\rlock state\rlock pin 2468\rlock state\rlock pin off\rclip Zdravo svete, ljubav i Džem\rclip\rclip cyrillic\rclip latin\rver\rclip last\rclip\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "RENEWAL, LOCK, CLIP: exit status $status, expected 33"
expect "^Neo is not installed on this PC's disk; Renewal refreshes an installed Neo"
expect "^No update file on a flash stick"
expect "^Screen: open; PIN: not set (Enter unlocks); wrong tries: 0"
expect "^The PIN is set; only its SHA-256 is kept, in ENVARC:lockpin."
expect "^Screen: open; PIN: set; wrong tries: 0"
expect "^The PIN is gone: Enter unlocks."
expect "^Zdravo svete, ljubav i Džem"
expect "^Здраво свете, љубав и Џем"
expect "^The last command's whole output is in the clipboard: [1-9][0-9]* bytes"
expect "^Neo Boing Platinum OS"
[ "$(tr -d '\0' < "$rwdisk" | wc -c)" -eq 0 ] || fail "something was written to a disk that is not a Neo disk"
# Steps 739, 708 to 710, 814, 813 (17 December 2026), a session of their
# own (typed-ahead serial input over 256 bytes is lost).
input='jpeg test\rjpeg ram:test.jpg to ram:t.qoi\rthumb ram:t.qoi\rthumb ram:test.jpg\rdatatype ram:test.jpg\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "JPEG: exit status $status, expected 33"
# Step 739: a JPEG photo decoded, compared with libjpeg, turned into QOI.
expect "^JPEG TEST: 64 x 48, 4:2:0; mean difference from libjpeg [0-3]\.[0-9], largest [0-9]* (OK)"
expect "^  Thumbnail: 64 x 48 (OK)"
expect "^  Half a file: refused, not shown half-read. (OK)"
expect "^JPEG ram:test.jpg: 64 x 48, 4:2:0, baseline (2019 bytes; jpeg.datatype 0.1)"
expect "^  Written as QOI: ram:t.qoi"
expect "^THUMB ram:t.qoi: 64 x 48 -> 64 x 48"
expect "^THUMB ram:test.jpg: 64 x 48 -> 64 x 48"
expect "^ram:test.jpg: picture, JPEG 64 x 48, 4:2:0 (2019 bytes)"
input='printers\rprinters id MFG:HP;MDL:HP LaserJet 1020;CMD:ZJS;\rprint test to ram:t.pcl\rkopiraj boot:README u ram:r.txt\rприкажи ram:r.txt\rkomande\rbugreport Probni izvestaj\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "PRINT, KOMANDE, BUGREPORT: exit status $status, expected 33"
# Steps 708 to 710: printers, the LaserJet table, the Serbian test page in PCL.
expect "^  No USB printer found."
expect "^    In the LaserJet table: LaserJet 1020; duplex: by hand"
expect "^    Takes: host-based (GDI): needs HP's firmware file"
expect "^PRINT: 1 pages of the test page (A4, one side, 300 dpi, toner normal, 1 cop.) written to ram:t.pcl ([0-9]* bytes of PCL)."
# Step 814: Serbian command names in both scripts, Serbian argument words.
expect "^Neo Boing Platinum OS boot image (x86_64)"
expect "^  KOPIRAJ  *КОПИРАЈ  *COPY"
expect "^  OBRIŠI  *ОБРИШИ  *DELETE"
# Step 813: the bug report, written to RAM:, never sent.
expect "^The bug report is in RAM:bug-report.txt.* ([0-9]* lines, [0-9]* bytes)."
# ENVARC: on RAD: and boot from RAD: (queue item 5, RAD.md): with DH0: in
# memory, saved settings are kept in RAD: too and come back after a restart
# Neo starts, the boot screen takes its look from them, and RAD:'s own
# startup sequence runs.
set +e
(sleep 1; printf 'setenv save kraj dobar\rsetenv save look roots\rwrite rad:s/startup-sequence echo Zdravo sa RAD:\rrestart\r'
    sleep 10; printf 'getenv kraj\rendcli\r') |
    timeout 60 qemu-system-x86_64 -machine q35 -m 512M -display none -serial stdio $exitdev \
        -drive file="$rwdisk",format=raw,if=none,id=d0,readonly=on $diskdev \
        -kernel "$kernel" -initrd "$bootfs" -append "neo.shell" >"$log" 2>&1
status=$?
set -e
echo "--- boot: ENVARC: on RAD: over a restart (exit $status)"
cat "$log"
[ "$status" -eq 33 ] || fail "ENVARC: on RAD:: exit status $status, expected 33"
expect "so ENVARC: is kept in RAD: too:"
expect "^RAD: kept 3 files (29 bytes) for the restart."
expect "^RAD: came back after the restart: 3 files, 29 bytes."
expect "^Boot screen: Roots."
expect "^ENVARC: 2 settings came back from RAD: (kept over the restart)"
expect "^Running RAD:s/startup-sequence"
expect "^Zdravo sa RAD:"
expect "^dobar"
# A blank NVMe disk (128 MiB of zeros, nothing of anyone's on it) is taken
# for DH0: and written.
truncate -s 128M "$rwdisk"
input='info\rwrite dh0:blank.txt Prazan disk\rtype dh0:blank.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "blank NVMe disk: exit status $status, expected 33"
expect "Disk: NVMe, [0-9]* sectors (128 MiB), blank disk"
expect "Wrote 11 bytes to dh0:blank.txt"
tar -tf "$rwdisk" >/dev/null 2>&1 || fail "tar cannot read the blank disk after writing"
diskdev="-device virtio-blk-pci,drive=d0,disable-modern=on"
read_only_disk

# Neo DOS writing to the disk (WRITE, COPY, DELETE), and that what it wrote
# is still there in a second boot of the same disk. BOOT: stays read only.
fresh_disk
input='info\rwrite dh0:notes/hello.txt Zdravo disk\rcopy boot:README dh0:copy.txt\rtype dh0:notes/hello.txt\rdelete dh0:copy.txt\rwrite boot:x no\rdelete boot:README\rwrite dh0:bin/x no\rdelete dh0:nope\rinfo\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "writing from Neo DOS: exit status $status, expected 33"
expect "(disk, read and write, [0-9]* KiB free)"
expect "Wrote 11 bytes to dh0:notes/hello.txt"
expect "Copied [0-9]* bytes to dh0:copy.txt"
expect "^Zdravo disk"
expect "Deleted dh0:copy.txt"
expect "boot:x: that volume is read only"
expect "boot:README: that volume is read only"
expect "dh0:bin/x: that volume is read only (or bin/ is kept)"
expect "dh0:nope: no such file"
tar -tf "$rwdisk" >/dev/null 2>&1 || fail "tar cannot read the disk after Neo DOS wrote to it"
[ "$(tar -xOf "$rwdisk" notes/hello.txt)" = "Zdravo disk" ] || fail "tar does not read the file Neo DOS wrote"
# Dijana's Bin: DELETE keeps a copy, BIN lists it, RESTORE brings it back,
# EMPTYBIN deletes for good.
input='write dh0:bin1.txt Dijana cuva\rdelete dh0:bin1.txt\rbin\rtype dh0:bin1.txt\rrestore bin1.txt\rtype dh0:bin1.txt\rdelete dh0:bin1.txt\remptybin\rbin\rrestore bin1.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Dijana's Bin: exit status $status, expected 33"
expect "Dijana put it in the Bin"
expect "^  bin1.txt"
expect "Restored DH0:bin1.txt"
expect "Bin emptied: [0-9]* files* deleted for good."
expect "bin1.txt: not in the Bin"
# The real-PC report of 29 November 2026 (steps 131 to 133): a plain WRITE
# from BOOT: goes to DH0:, VER and MEM answer, TASKS lists the threads, a
# mistyped command gets a "Did you mean", BOOT.LOG is BOOTLOG.
input='write t1.txt hi\rtype dh0:t1.txt\rver\rver display\rver all:\rmem\ravail\ravail boot:\ravail vram\ravail fun\rbench\rprofile\rwrite ram:a.txt zdravo\rcopy ram:a.txt rad:b.txt\rdir rad:\rprocs\rbootlg\rboot.log usb\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "real-PC report fixes: exit status $status, expected 33"
expect "(BOOT: is read only, so this goes to DH0:t1.txt)"
expect "^hi"
expect "^Neo DOS 0.7 on Fortress"
# VER (step 137): the release, build and kernel; $VER strings in programs.
expect "^Neo Boing Platinum OS 0.1-dev (test build [0-9-]*, [0-9a-f]*, x86_64)"
expect "^Kernel: Fortress "
# The fifth report (30.11.2026): the processor and the memory in VER and About.
expect "^Machine: [0-9]* cores*, [0-9]* threads*, [0-9]*\.[0-9] GB RAM"
expect "^display 0.6 (29.11.2026)"
# PROFILE (step 495): every feature and a fallback for each missing one.
expect "^Fortress uses today: integer code and software floating point"
expect "^  SSE2 registers saved per thread (FXSAVE): ready"
expect "^  PCID: \\(ready\\|not here, fallback: a full TLB flush\\)"
expect "^Programs on BOOT:"
expect "^  terminal 0.6 (17.12.2026)"
expect "^  crash 0.2 (29.11.2026)"
# The third report (30 November 2026): runner's whole $VER string, AVAIL
# only what is free, PROCS the processes.
expect "^  runner 0.2 (29.11.2026)"
grep -q "^  runne$" "$log" && fail "VER ALL cut a name"
expect "^Memory available: [0-9]*\.[0-9] GB ([0-9]* MiB). MEM shows all of it."
expect "^BOOT: read only."
expect "^Memory: [0-9]*\.[0-9] GB of [0-9]*\.[0-9] GB in use ([0-9]*%), [0-9]*\.[0-9] GB free."
expect "^RAM  *[0-9]* *[0-9]* *[0-9]*  ([0-9]*\.[0-9] GB total, [0-9]*% in use)"
# AVAIL BOOT: only that volume (one RAM line in the whole run, from AVAIL).
# AVAIL and AVAIL FUN list RAM; AVAIL BOOT: and AVAIL VRAM do not.
[ "$(grep -c "^Memory available:" "$log")" -eq 2 ] || fail "AVAIL BOOT: or AVAIL VRAM listed RAM too"
# Step 442: AVAIL the Amiga way, VRAM (CHIP), RAM (FAST) and DISK; QEMU's
# VGA shows 16 MiB on the PCI bus.
expect "^Type    Available     In use    Maximum  (MiB)"
expect "^VRAM  *[0-9]*  *[0-9]*  *16  CHIP: graphics card, [0-9]*x[0-9]* screen"
expect "^RAM  *[0-9]*  *[0-9]*  *[0-9]*  FAST: system memory"
expect "^DISK  *[0-9]*  *[0-9]*  *[0-9]*  DH0:"
expect "^Plenty of CHIP and FAST left, the Guru stays asleep."
# RAM: and RAD: in memory (docs/RAD.md, level 1).
expect "^Wrote 6 bytes to ram:a.txt"
expect "^Copied 6 bytes to rad:b.txt"
expect "^1 file on RAD:"
expect "^RAD:  available: [0-9]* MiB free to write (in memory, grows as needed)."
expect "^RAM: holds [0-9]* KiB, RAD: [0-9]* KiB"
# BENCH: ten mixed memory tests and one score (the owner's ask, 30.11.2026).
expect "^BENCH: memory, MB/s"
expect "^  Small copies 1-256 B, random *[1-9][0-9]*  *[0-9]*\.[0-9]x  [a-z]*$"
expect "^  Copy 16 MiB backwards (overlap) *[1-9][0-9]*  *[0-9]*\.[0-9]x  [a-z]*$"
expect "^Neo memory score: [1-9][0-9]* (average MB/s / 10)."
# Steps 419 and 420: the processor tests, against the references, a mark.
expect "^BENCH: processor, millions of operations a second"
expect "^  Integer, one processor *[1-9][0-9]*  *[0-9]*\.[0-9]x"
expect "^  Integer, all processors *[1-9][0-9]*  *[0-9]*\.[0-9]x  [a-z]* ([1-9][0-9]* processors\?)$"
expect "^  Raspberry Pi 5 *[0-9]*\.[0-9]x$"
expect "^Verdict: "
expect "^[0-9]* processes: [0-9]* programs, [0-9]* in the kernel"
expect "  neodos  *running  *system"
expect "bootlg: unknown command or program. Did you mean BOOTLOG?"
# The ICE Look (step 149): SETENV look ice draws the desk in the QL
# colours while everything runs, UNSETENV look goes back to Neo Silver.
input='setenv look ice\rsetenv look ice8\rsetenv look roots\ronelove\ririe\rsetenv look office\rsetenv look mate\runsetenv look\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ICE Look: exit status $status, expected 33"
expect "Look: ICE Look"
expect "Look: ICE 8"
# Roots (step 382) and two of its eggs (step 385).
expect "Look: Roots"
# Step 145: Grey Office and Clear Grey, a small preview each.
expect "Look: Grey Office"
expect "Look: Clear Grey"
expect "^One love. Neo is for everyone."
expect "Irie! Everything is all right."
expect "Look: Neo Silver"
# TEMP: and the screen recorder (steps 520 to 525): GRAB into TEMP:, a
# two-second take while Neo DOS waits, T: and TEMP: as RAM:t/, TEMP CLEAN;
# GRAB DH0 on the disk, read back with tar as a QOI picture of the screen.
# A disk of its own, so the later boots find the disk as they left it.
saved_disk="$diskfile"
saved_opt="$diskopt"
grabdisk=$(mktemp)
cp "$disk" "$grabdisk"
diskfile="$grabdisk"
diskopt="cache=writethrough"
input='grab temp\rrecord 2 5 temp\rwait 3\rrecord\rdir temp:\rtemp\rtemp clean\rtemp\rgrab dh0\rt:\rassign\rtemphours\rtemphours 2\rendcli\r'
boot "neo.shell"
input=""
diskfile="$saved_disk"
diskopt="$saved_opt"
[ "$status" -eq 33 ] || fail "TEMP: and RECORD: exit status $status, expected 33"
expect "^The screen is in TEMP:grab-001.qoi"
expect "^Recording 2 s, 5 pictures a second, into TEMP:rec-01-NNNN.qoi"
expect "^Take 01 has [0-9]* pictures, t/rec-01-\*.qoi\.$"
expect "^  t/grab-001.qoi"
expect "^  t/rec-01-0001.qoi"
expect "^TEMP: (RAM:t/): [1-9][0-9]* files, [0-9]* KiB"
expect "^TEMP: is empty now ([1-9][0-9]* files deleted)."
expect "^TEMP: (RAM:t/): 0 files, 0 KiB"
expect "^Cleaned: at every restart, and files older than 24 hours"
expect "^The screen is in DH0:t/grab-002.qoi"
# The owner's report of 3.12.2026: T: alone, ASSIGN, TEMPHOURS, the real rate.
expect "^They took [0-9]*\.[0-9] s: [0-9]*\.[0-9] pictures a second (asked for 5)."
expect "^0 files on RAM:"
expect "^  TEMP: *RAM:t/"
expect "^TEMP: keeps files 24 hours."
expect "TEMPHOURS=2"
frames=$(sed -n 's/^Take 01 has \([0-9]*\) pictures.*/\1/p' "$log")
[ "$frames" -ge 5 ] && [ "$frames" -le 10 ] || fail "a 2 s take at 5 a second has $frames pictures"
tar -xOf "$grabdisk" t/grab-002.qoi | python3 -c '
import sys
d = sys.stdin.buffer.read()
assert d[:4] == b"qoif" and d[-8:] == bytes(7) + b"\x01", "not a QOI file"
w, h = int.from_bytes(d[4:8], "big"), int.from_bytes(d[8:12], "big")
assert w >= 640 and h >= 480, (w, h)
' || fail "GRAB DH0 did not write a QOI picture of the screen"
rm -f "$grabdisk"
# ENV: and ENVARC: (steps 134 and 135): SETENV SAVE keeps a setting on
# the disk, DELETE will not take it without FORCE, and the next boot loads
# it into ENV: by itself.
input='setenv save boja plava\rgetenv boja\rdelete dh0:envarc/boja\rdelete dh0:envarc/*\renvarc\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ENVARC: exit status $status, expected 33"
expect "Saved boja=plava to ENVARC:"
expect "^plava"
expect "ENVARC: keeps your saved settings and is protected."
expect "(envarc/boja in ENVARC: left alone: it is protected)"
expect "^boja = plava"
input='getenv boja\renv\runsetenv save boja\rgetenv boja\rsetenv kraj dobar\rsetenv save\runsetenv save kraj\rset env a b\rver neo dos\rver Terminal:\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ENV: from ENVARC: exit status $status, expected 33"
expect "ENV: has 1 setting from ENVARC:"
expect "^plava"
expect "boja is gone from ENV: and ENVARC:"
expect "boja: not set in ENV:"
expect "Saved kraj=dobar to ENVARC:"
expect "^1 setting of ENV: saved to ENVARC:."
expect "^kraj = dobar in ENV: until restart"
expect "Did you mean: SETENV a b?"
expect "^Neo DOS 0.7 on Fortress"
expect "^neodos 0.7 (30.11.2026)"
expect "^terminal 0.6 (17.12.2026)"
expect "kraj is gone from ENV: and ENVARC:"
# Step 148: the look chooser. LOOKMENU picks a look (2 = ICE Look) and
# keeps it in ENVARC:look; A asks at every start. The next start asks
# before anything else (3 = ICE 8); then both are taken away again.
input='lookmenu\r2\rlooks\ra\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "LOOKMENU: exit status $status, expected 33"
expect "^Look chooser (Izbor izgleda)"
expect "^  3  ICE 8"
expect "^Saved look=ice to ENVARC:"
expect "^  2  ICE Look   <- now"
expect "^Saved lookmenu=on to ENVARC:"
input='3\runsetenv save lookmenu\runsetenv save look\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "look chooser at start: exit status $status, expected 33"
expect "^Boot screen: ICE Look."
expect "^Look for this start (Izbor izgleda)"
expect "^Saved look=ice8 to ENVARC:"
expect "lookmenu is gone from ENV: and ENVARC:"
expect "look is gone from ENV: and ENVARC:"
# Scripts: ECHO > and >> make one a line at a time, EXECUTE runs it, and a
# startup sequence on the disk runs by itself at the next boot.
input='cd dh0:\recho echo Zdravo iz skripte > s/startup-sequence\recho ; komentar >> s/startup-sequence\recho info ; d >> s/startup-sequence\rexecute s/startup-sequence\rwrite s/nest execute s/startup-sequence\rexecute s/nest\rexecute nope\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "scripts: exit status $status, expected 33"
expect "Wrote 23 bytes to s/startup-sequence"
expect "Added 11 bytes to s/startup-sequence"
expect "^DH0:> echo Zdravo iz skripte"
expect "^Zdravo iz skripte"
# A comment after a space ends a script line (AmigaDOS style).
expect "^DH0:> info$"
expect "EXECUTE: scripts do not run scripts"
expect "nope: no such file"
# The same disk, booted again: the file is still there, the deleted one is not.
input='dir dh0:\rtype dh0:notes/hello.txt\rtype dh0:copy.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "second boot of the written disk: exit status $status, expected 33"
expect "  notes/hello.txt "
# Today or yesterday (UTC): a run that crosses midnight wrote the file before it.
expect "  notes/hello.txt  *11 bytes  \($(date -u +%Y-%m-%d)\|$(date -u -d yesterday +%Y-%m-%d)\) [0-9][0-9]:[0-9][0-9]"
expect "^Running DH0:s/startup-sequence"
expect "^BOOT:> echo Zdravo iz skripte"
expect "^Zdravo disk"
expect "dh0:copy.txt: no such file"
if grep -q "  copy.txt " "$log"; then fail "the deleted file is listed after a reboot"; fi
# RENAME and SEARCH, on the same disk.
input='write dh0:r/a.txt Zdravo svete\rrename dh0:r/a.txt dh0:r/b.txt\rrename dh0:r/b.txt boot:x\rtype dh0:r/b.txt\rtype dh0:r/a.txt\rrename boot:README boot:z\rsearch ZDRAVO dh0:\rsearch Neo boot:\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "rename and search: exit status $status, expected 33"
expect "Renamed dh0:r/a.txt to dh0:r/b.txt"
expect "RENAME stays on one volume"
expect "^Zdravo svete"
expect "dh0:r/a.txt: no such file"
expect "boot:README: that volume is read only"
expect "^notes/hello.txt:1: Zdravo disk"
expect "^r/b.txt:1: Zdravo svete"
expect "^s/startup-sequence:1: echo Zdravo iz skripte"
expect "^3 lines in 3 files on DH0:"
expect "^README:1: Neo Boing Platinum OS boot image"
tar -tf "$rwdisk" >/dev/null 2>&1 || fail "tar cannot read the disk after RENAME"
# HEAD and TAIL, on a file of four lines.
input='echo uno > dh0:l.txt\recho dva >> dh0:l.txt\recho tri >> dh0:l.txt\recho cet >> dh0:l.txt\rhead dh0:l.txt 1\rtail dh0:l.txt 2\rdelete dh0:l.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "HEAD and TAIL: exit status $status, expected 33"
expect "^uno"
expect "^tri"
expect "^cet"
if grep -q "^dva" "$log"; then fail "HEAD or TAIL shows a line it should not"; fi
# WC, on a file of two lines and three words.
input='echo uno dva > dh0:w.txt\recho tri >> dh0:w.txt\rwc dh0:w.txt\rdelete dh0:w.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "WC: exit status $status, expected 33"
expect "^2 lines, 3 words, 12 bytes"
# FIND, files by a part of their names.
input='write dh0:f/aaa.txt x\rwrite dh0:f/bbb.txt y\rfind AAA dh0:\rdelete dh0:f/aaa.txt\rdelete dh0:f/bbb.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "FIND: exit status $status, expected 33"
expect "^DH0:f/aaa.txt"
expect "^1 of [0-9]* files on DH0:"
if grep -q "^DH0:f/bbb.txt" "$log"; then fail "FIND lists a file it should not"; fi
# CMP, the same files and different ones.
input='write dh0:c1 abcd\rwrite dh0:c2 abcd\rwrite dh0:c3 abXd\rwrite dh0:c4 abc\rcmp dh0:c1 dh0:c2\rcmp dh0:c1 dh0:c3\rcmp dh0:c1 dh0:c4\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "CMP: exit status $status, expected 33"
expect "^The files are the same."
expect "^The files differ at byte 3 (line 1)."
expect "^The files differ in size: 4 and 3 bytes."
# SORT, three lines out of order.
input='echo cc > dh0:s.txt\recho aa >> dh0:s.txt\recho bb >> dh0:s.txt\rsort dh0:s.txt\rdelete dh0:s.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "SORT: exit status $status, expected 33"
expect "^aa"
[ "$(sed -n '/> sort /,/> delete /p' "$log" | grep -E '^(aa|bb|cc)$' | tr -d '\r\n')" = "aabbcc" ] || fail "SORT does not put the lines in order"
# HEXDUMP, a three-byte file.
input='write dh0:h.txt ABC\rhexdump dh0:h.txt\rdelete dh0:h.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "HEXDUMP: exit status $status, expected 33"
expect "^00000000  41 42 43 .*|ABC|"
# CALC, precedence and brackets, and a mistake.
input='calc 2+3*4\rcalc (2+3)*4-6/2\rcalc 7/0\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "CALC: exit status $status, expected 33"
expect "^14"
expect "^17"
expect "^CALC <sum>, for example"
# Step 1423: decimals, percent, units, rates typed by hand, DO answers;
# step 1425: TODAY keeps tasks with their files in DH0:system/today.list.
input='calc 15 %% of 2400\rcalc 10/4\rconvert 5 inches to cm\rconvert 72 F to C\rconvert 10 EUR to RSD\rrate EUR 117,2\rconvert 10 EUR to RSD\rdo 2^10\rtoday add call the bank with DH0:a.txt\rtoday add buy bread\rtoday pin 2\rtoday\rtoday done 1\rtoday clear\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "CALC 1423: exit status $status, expected 33"
expect "^360"
expect "^2.5"
expect "^5 in = 12.7 cm"
expect "^72 °F = 22.2222 °C"
expect "^No rate for EUR. Neo never fetches one"
expect "^10 EUR = 1172 RSD"
expect "^= 1024 "
expect "^   1. \[\*\] buy bread"
expect "^   2. \[ \] call the bank   (with DH0:a.txt)"
expect "^Done tasks put away: 1"
# Steps 1424 and 1426: LIGHTS says why, a date moves a task up and says
# late, a recent file sharing a word stands beside it, the rules switch.
input='today add pay rent by 20.12.\recho hi > DH0:rent-note.txt\rtype DH0:rent-note.txt\rtoday\rlights\rtoday rules 2 off\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "TODAY 1426: exit status $status, expected 33"
expect "^   1. \[ \] pay rent by 20.12.  (late)"
expect "^        maybe with: DH0:rent-note.txt"
expect "^Changed today (FIND ALL new:1):"
expect "^Status strip: "
expect "^  \[~\] Open tasks for today: "
expect "^  2. \[OFF\] a recent file sharing a word"
# Steps 1413, 1415 and 1419: the gestures table, the long press switch,
# the desk's answer times and the look preview switch.
input='gestures\rgestures hold off\rspeed answer\rwait 1\rmenu set preview off\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "GESTURES 1413: exit status $status, expected 33"
expect "^One layer for all: the mouse, the keys and touch"
expect "^  Long press "
expect "^  Long press = right click (HOLD): off"
# The desk writes it, so it can come behind the prompt.
expect "ANSWER [0-9]"
expect "^  A look shows when pointed at (PREVIEW): off"
# Steps 1416 and 1418: Win+Space knows a verb, windows keep their place.
input='find all write a letter\rwindow places off\rwindow places forget\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "PLACES 1418: exit status $status, expected 33"
expect "^For that: "
expect "^  A window opens where it was (PLACES): off"
expect "^Window places are forgotten."
# CANDY 1408 (round 63): the Candy look by its word and its Serbian name,
# and the Quill keys in MANUAL QUILL.
input='setenv save look candy\rsetenv save look ratluk\rmanual quill\rsetenv save look silver\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "CANDY 1408: exit status $status, expected 33"
expect "^Look: Candy"
expect "F7 *fixes a word with red dots"
expect "Ctrl+T, Ctrl+N, Ctrl+P  contents, footnote, symbols"
# NEON 1409 (round 64): the Night Neon look by its word and its Serbian
# name.
input='setenv save look neon\rsetenv save look terazije\rsetenv save look silver\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "NEON 1409: exit status $status, expected 33"
expect "^Look: Night Neon"
# KIDSOFT 1410 (round 65): the Kids Soft look by its word and its
# Serbian name.
input='setenv save look kidsoft\rsetenv save look meko\rsetenv save look silver\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "KIDSOFT 1410: exit status $status, expected 33"
expect "^Look: Kids Soft"
# DESK ICONS 1411 (round 66): the disks and the Bin on the desk, off and on.
input='desk icons off\rsto ikone da\rdesk icons\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "DESK ICONS 1411: exit status $status, expected 33"
expect "^The desk without disk and Bin icons."
expect "^On the desk: DH0:, RAM: and the Bin (a double click opens)."
expect "^DESK ICONS ON|OFF"
# TRANSLUCENT 430a (round 67): the see-through Bar, set and capped at 80.
input='menu set translucent 50\rmenu set translucent 95\rmenu set translucent 0\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "TRANSLUCENT 430a: exit status $status, expected 33"
expect "^Saved bartranslucent=50 to ENVARC:"
expect "^Saved bartranslucent=80 to ENVARC:"
# ROUND 696 (round 68): rounded menus can be switched off and on.
input='menu set round off\rmenu set round on\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ROUND 696: exit status $status, expected 33"
expect "^Saved menuround=off to ENVARC:"
expect "^Saved menuround=on to ENVARC:"
# COPY LINK 773 (round 69): what Prefs › Copy link runs.
input='link copy prefs look\rclip\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "COPY LINK 773: exit status $status, expected 33"
expect "^neo:prefs/look"
expect "^The link is in the clipboard"
expect "^Clipboard (14 bytes):"
# IMAGE WRITE 763 (round 78): an image to a whole stick, its .sha256
# checked first, every piece read back; refused from the stick itself.
if command -v mkfs.fat >/dev/null && command -v mcopy >/dev/null; then
    iw=$(mktemp -d)
    head -c 300000 /dev/urandom >"$iw/small.img"
    (cd "$iw" && sha256sum small.img >small.img.sha256)
    printf '%064d  bad.img\n' 0 >"$iw/bad.img.sha256"
    cp "$iw/small.img" "$iw/bad.img"
    truncate -s 16M "$iw/src.img"
    mkfs.fat -F 16 "$iw/src.img" >/dev/null
    mcopy -i "$iw/src.img" "$iw/small.img" "$iw/small.img.sha256" "$iw/bad.img" "$iw/bad.img.sha256" ::/
    truncate -s 8M "$iw/dst.img"
    extra="-drive file=$iw/src.img,format=raw,if=none,id=st0 -drive file=$iw/dst.img,format=raw,if=none,id=st1 -device qemu-xhci -device usb-storage,drive=st0 -device usb-storage,drive=st1"
    input='image write usb0:small.img to usb1\rimage write usb0:small.img to usb0 yes\rimage write usb0:bad.img to usb1 yes\rimage write usb0:small.img to usb1 yes\rendcli\r'
    boot "neo.shell"
    input=""
    extra=""
    [ "$status" -eq 33 ] || fail "IMAGE WRITE 763: exit status $status, expected 33"
    expect "^The image's SHA-256 matches its .sha256 file."
    expect "^Everything on the stick now will be erased and cannot come back."
    expect "^The image is on the very stick that would be erased."
    expect "^The SHA-256 does not match the .sha256 file"
    expect "^Written 292 KiB to USB1, every piece read back and the same."
    cmp -n 300000 "$iw/small.img" "$iw/dst.img" || fail "IMAGE WRITE 763: the stick does not hold the image"
    rm -rf "$iw"
fi
# LIGHTS and DISKHEALTH 763 (round 80): a failing NVMe disk (QEMU's
# critical warning) lights the status strip amber, the Lamp on the Bar.
olddev=$diskdev
diskdev="-device nvme,drive=d0,serial=neo0002,smart_critical_warning=4"
input='diskhealth\rlights\rendcli\r'
boot "neo.shell"
input=""
diskdev=$olddev
[ "$status" -eq 33 ] || fail "LIGHTS 763: exit status $status, expected 33"
expect "^Verdict: the disk is failing. Copy your work now (BACKUP DH0:)."
expect "The disk is failing: copy your work now (BACKUP DH0:); DISKHEALTH says why."
# WHATSNEW 765 (round 76): what this release brings, and its kind.
input='whatsnew\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "WHATSNEW 765: exit status $status, expected 33"
expect "^What is new in this release (every fourth release is a Generalka, only fixes):"
expect "^  - The Drawer with keys and mouse: DRAWER DH0: GO"
# DRAWER 764 (round 71): hidden files switch, the link needs an open drawer.
input='drawer link\rdrawer hidden on\rdrawer hidden off\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "DRAWER 764: exit status $status, expected 33"
expect "^Open a drawer first: DRAWER <volume:>."
expect "^Saved drawerhidden=on to ENVARC:"
expect "^Saved drawerhidden=off to ENVARC:"
# KIT (step 222): the Neo Kit list over 100 000 rows, sorted, found, drawn.
input='ver\rkit\rkit mil\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "KIT: exit status $status, expected 33"
expect "^Neo Kit (step 222): a list of 100000 rows."
expect "^  Sorted by name in [0-9]* ms; first: Ana "
expect "^  Sorted by size in [0-9]* ms; first: 0"
expect "^  A second click turns it round: largest first."
expect "^  Found \"Voj\": place [0-9]* (Vojin "
expect "^  Found \"mil\": place [0-9]* (Mil"
expect "^  End: place 100000 chosen"
[ "$(grep -c '^KIT: all good.' "$log")" -eq 2 ] || fail "KIT is not all good"
# SOUND FONTS 1466-1469 (round 85): 33 made fonts, 40 moments, a font of
# your own in SOUNDS: made from Candy, read back and used. On a disk of
# its own, so the writable DH0: the next blocks use stays as it was.
sfdisk=$(mktemp)
cp "$disk" "$sfdisk"
olddiskfile=$diskfile
olddiskopt=$diskopt
diskfile="$sfdisk"
diskopt="cache=writethrough"
input='soundfont\rsoundfont moments\rsoundfont use neon\rsoundfont play done\rsoundfont make moj from candy\rsoundfont info moj\rsoundfont use moj\rsoundfont play mail\rsoundfont use nema\rendcli\r'
boot "neo.shell"
input=""
diskfile=$olddiskfile
diskopt=$olddiskopt
rm -f "$sfdisk"
[ "$status" -eq 33 ] || fail "SOUND FONTS 1466: exit status $status, expected 33"
expect "^    31 neon        Night Neon: a synth$"
expect "^    battery    the battery is low$"
expect "^Sound font: Night Neon: a synth"
expect "^Playing: Done · Night Neon: a synth"
expect "^Made: SOUNDS:moj.neosound/font.txt (from Candy: sugar bells); SOUNDFONT USE moj"
expect "^Font: moj · author - · licence CC0 · moments 40/40"
expect "^Sound font: your font moj"
expect "^Playing: Mail · moj"
expect "^No sound font called nema"
# SOUND LIBRARY 1468, 1470, 1473, 1474 (round 87): change a moment, put a
# WAV in, save as, one ZIP out and in again, volumes, spoken moments, and
# SOUND MOMENT in Neo BASIC, on a disk of its own.
sfdisk=$(mktemp)
cp "$disk" "$sfdisk"
olddiskfile=$diskfile
olddiskopt=$diskopt
diskfile="$sfdisk"
diskopt="cache=writethrough"
input='talas new 300\rtalas save dh0:udar.wav\rsoundfont use silver\rsoundfont set done synth 440:100 880:200\rsoundfont set nema synth 440:1\rsoundfont set open dh0:udar.wav\rsoundfont info mine\rsoundfont save as drugi\rsoundfont reset done\rendcli\r'
boot "neo.shell"
mid=$status
cat "$log" > "$sfdisk.log"
input='soundfont export drugi\rsoundfont import dh0:drugi.neosound.zip\rsoundfont import dh0:udar.wav\rsoundfont use drugi\rsoundfont volume 60\rspeak volume 40\rsoundfont say on\rsoundfont moment save\rclicks on\rbasic SOUND MOMENT "done"\rendcli\r'
boot "neo.shell"
input=""
diskfile=$olddiskfile
diskopt=$olddiskopt
cat "$sfdisk.log" >> "$log"
rm -f "$sfdisk" "$sfdisk.log"
[ "$status" -eq 33 ] && [ "$mid" -eq 33 ] || fail "SOUND LIBRARY 1468: exit status $status, expected 33"
expect "^Done · done=synth 440:100 880:200  (SOUNDS:mine.neosound)"
expect "^SOUNDFONT SET <moment>"
expect "^Open · open=open.wav  (SOUNDS:mine.neosound)"
expect "^Font: mine · author - · licence CC0 · moments 40/40"
expect "^Saved: SOUNDS:drugi.neosound (WAV: 1); SOUNDFONT USE drugi"
expect "^PACK: DH0:drugi.neosound.zip 2 files"
expect "^  font.txt .*CRC ok"
expect "^Sound font: your font drugi"
expect "^  Moments  *60 %  <-"
expect "^  Voice  *40 %  <-"
expect "^Spoken moments: on"
expect "^Clicks you feel: on"
# A moment over the music: BEEP holds 440 Hz for a second on USB sound and
# the moment (Neo Silver's done: 880, 1109, 1319 Hz) comes inside it.
if qemu-system-x86_64 -device help 2>/dev/null | grep -q '"usb-audio"'; then
wav=$(mktemp -u).wav
extra="-device qemu-xhci,id=xhci -device usb-audio,audiodev=snd0,bus=xhci.0 -audiodev wav,id=snd0,path=$wav"
input='soundfont use silver\rbasic BEEP 1000,440: SOUND MOMENT "done"\rendcli\r'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "MOMENT over music: exit status $status, expected 33"
python3 - "$wav" <<'PY' || fail "SOUND MOMENT did not sound over the music"
import math, struct, sys, wave
w = wave.open(sys.argv[1])
rate, ch = w.getframerate(), w.getnchannels()
d = w.readframes(w.getnframes())
s = struct.unpack("<%dh" % (len(d) // 2), d)[::ch]
def power(a, hz):
    n = rate // 20
    x = s[a:a + n]
    k = 2 * math.cos(2 * math.pi * hz / rate)
    p = q = 0.0
    for v in x:
        p, q = v + k * p - q, p
    return math.sqrt(max(0, p * p + q * q - k * p * q)) * 2 / n
both = [a for a in range(0, len(s) - rate // 20, rate // 20) if power(a, 440) > 500 and power(a, 880) + power(a, 1109) > 500]
print("pieces of 50 ms with the music and the moment:", len(both))
sys.exit(0 if both else 1)
PY
rm -f "$wav"
fi
# The same on HD Audio, where a clip plays to its end first: the moment on
# its own (the call does not wait) ends by itself.
wav=$(mktemp -u).wav
extra="-audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0"
input='soundfont use silver\rsoundfont moment done\rendcli\r'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "MOMENT on HD Audio: exit status $status, expected 33"
python3 - "$wav" <<'PY' || fail "the moments did not sound on HD Audio"
import struct, sys, wave
w = wave.open(sys.argv[1])
d = w.readframes(w.getnframes())
s = struct.unpack("<%dh" % (len(d) // 2), d)[::w.getnchannels()]
n = w.getframerate() // 10
loud = [max(map(abs, s[a:a + n])) > 800 for a in range(0, len(s) - n, n)]
starts = sum(1 for a, b in zip([False] + loud, loud) if b and not a)
print("sounds heard:", starts, "tenths of a second:", sum(loud))
sys.exit(0 if starts >= 1 and sum(loud) < 14 else 1)
PY
rm -f "$wav"
# AMBIENT 1471 (round 88): the quiet bed runs without holes on USB sound
# (a moment over it) and on HD Audio, Focus keeps it quiet, OFF ends it;
# copying five files is a rising tone.
bed_check() {
    python3 - "$1" "$2" <<'PY'
import math, struct, sys, wave
w = wave.open(sys.argv[1])
rate, ch = w.getframerate(), w.getnchannels()
d = w.readframes(w.getnframes())
s = struct.unpack("<%dh" % (len(d) // 2), d)[::ch]
n = rate // 10
loud = [math.sqrt(sum(v * v for v in s[a:a + n]) / n) for a in range(0, len(s) - n, n)]
on = [v > 25 for v in loud]
best = run = 0
for v in on:
    run = run + 1 if v else 0
    best = max(best, run)
print(sys.argv[2], "bed without a hole:", best / 10, "s; tenths:", " ".join("%d" % v for v in loud))
sys.exit(0 if best >= 15 and max(loud) < 6000 else 1)
PY
}
for card in "usb -device qemu-xhci,id=xhci -device usb-audio,audiodev=snd0,bus=xhci.0" "hda -device intel-hda -device hda-output,audiodev=snd0"; do
kind=${card%% *}
[ "$kind" = usb ] && ! qemu-system-x86_64 -device help 2>/dev/null | grep -q '"usb-audio"' && continue
wav=$(mktemp -u).wav
extra="${card#* } -audiodev wav,id=snd0,path=$wav"
input='ambient volume 80\rambient rain\rwait 3\rfocus work\rambient\rfocus off\rambient state on\rambient off\rendcli\r'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "AMBIENT 1471 on $kind: exit status $status, expected 33"
expect "^Ambient sound: Rain, volume 80 %"
expect "^  quiet for now: Focus is on"
expect "^State as sound: on"
expect "^Ambient sound: off."
bed_check "$wav" "$kind" || fail "AMBIENT 1471: the bed had holes on $kind"
rm -f "$wav"
done
# The state as sound: copying eight files or more rises from 220 Hz.
if qemu-system-x86_64 -device help 2>/dev/null | grep -q '"usb-audio"'; then
wav=$(mktemp -u).wav
extra="-audiodev wav,id=snd0,path=$wav -device qemu-xhci,id=xhci -device usb-audio,audiodev=snd0,bus=xhci.0"
input='ambient state on\rcopy BOOT:*.* RAM:\rwait 1\rendcli\r'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "AMBIENT STATE 1471: exit status $status, expected 33"
python3 - "$wav" <<'PY' || fail "copying many files was not a rising tone"
import struct, sys, wave
w = wave.open(sys.argv[1])
rate, ch = w.getframerate(), w.getnchannels()
d = w.readframes(w.getnframes())
s = struct.unpack("<%dh" % (len(d) // 2), d)[::ch]
n = rate // 20
hz = []
for a in range(0, len(s) - n, n):
    p = s[a:a + n]
    if max(map(abs, p)) > 100:
        hz.append(sum(1 for x, y in zip(p, p[1:]) if x < 0 <= y) * 20)
print("copy tones, Hz:", hz)
sys.exit(0 if len(hz) > 5 and hz[-1] > 1.5 * hz[0] and hz[0] < 400 else 1)
PY
rm -f "$wav"
fi
# MINI PLAYER 1347 (round 89): the switch, kept.
input='soundbox mini\rsoundbox mini off\rsoundbox mini\rsoundbox mini on\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "SOUNDBOX MINI 1347: exit status $status, expected 33"
expect "^Mini player on the Bar: on. SOUNDBOX MINI ON|OFF"
expect "^Mini player on the Bar: off. SOUNDBOX MINI ON|OFF"
# RADIO 1346 (round 90): a station and a directory on this computer; the
# list, a station of one's own, then five seconds heard without a hole.
wav=$(mktemp --suffix=.wav)
radiolog=$(mktemp)
sock=$(mktemp -u)
port=18093
python3 scripts/radio-test-server.py docs/html/en/sound/Neo-theme.mp3 $port >"$radiolog" 2>&1 &
station=$!
# A disk of its own: later tests still need what the first one holds.
kept=$(mktemp)
cp "$rwdisk" "$kept"
olddiskfile=$diskfile
olddiskopt=$diskopt
fresh_disk
extra="-netdev user,id=n0 -device e1000,netdev=n0 -audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0 -monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "setenv radioserver 10.0.2.2:$port\\rradio list srb\\r{sleep 2}radio add http://10.0.2.2:$port/list Moja\\rradio stations\\rradio play moja\\r{sleep 9}{sendkey esc}{sleep 1}endcli\\r" &
boot "neo.shell"
kill $station
extra=""
[ "$status" -eq 33 ] || fail "RADIO 1346: exit status $status, expected 33"
expect "^Stations: 2"
expect "1 Moja"
expect "2 Radio Proba, Beograd"
expect "3 Čačak uživo"
grep -q "asked /csv/stations/search.*countrycode=RS" "$radiolog" || fail "RADIO 1346: the directory was not asked for Serbia"
python3 - "$wav" <<'PY' || fail "RADIO 1346: the station was not heard for five seconds without a hole"
import struct, sys
d = open(sys.argv[1], "rb").read()
ch, rate = struct.unpack("<HI", d[22:28])
s = struct.unpack("<%dh" % ((len(d) - 44) // 2), d[44:44 + (len(d) - 44) // 2 * 2])[::ch]
n = rate // 10
loud = "".join("x" if max(map(abs, s[a:a + n])) > 200 else "." for a in range(0, len(s) - n, n))
print("radio, tenths of a second:", loud)
sys.exit(0 if "x" * 50 in loud else 1)
PY
rm -f "$wav" "$radiolog"
mv "$kept" "$rwdisk"
diskfile=$olddiskfile
diskopt=$olddiskopt
# Quill as printed 1433 (round 93): what is on the page of a Markdown
# document and of the web page made from it, and the setting.
input='setenv lang en\rquill new ram:n.md\rquill printed ram:n.md\rquill mode ram:n.md html\rquill printed ram:n.html\rtype ram:n.html\rmenu set quillview off\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Quill as printed: exit status $status, expected 33"
expect "^As printed: ram:n.md"
expect "^As printed: ram:n.html"
[ "$(grep -c "headings 1, paragraphs 1, items 2, tables 0, pictures 0" "$log")" -eq 2 ] || fail "the web page has another content than its Markdown"
expect "^<p>Prvi pasus. <strong>Podebljano</strong>, <em>iskošeno</em>, <a href=\"https://example.org\">link</a>."
expect "Quill as printed (QUILLVIEW): off"
# Quill as a small Word 1600 to 1611 (round 100): a template, the font,
# the styles, the page, a table, the count, a PDF with its fonts, a print
# job, DOCX and back with everything, the owner's own template.
input='cd dh0:
quill new template paper s.odt
quill font s.odt "Open Sans" 13
quill style s.odt h1 size=22 color=#2040a0
quill page s.odt a4 landscape margins 2 header "Neo | | {page}"
quill table s.odt 2x3
quill count s.odt
basic quillstats "s.odt"
endcli
'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "Quill as a small Word: exit status $status, expected 33"
expect "^New document: s.odt"
expect "^s.odt: Heading 1 · size=22 color=#2040a0"
expect "^s.odt: A4 landscape, margins 2 / 2 / 2 / 2 cm, pages 3"
expect "^A table of 2 x 3 at the end of s.odt"
expect "^  pages 3"
expect "^Document: s.odt"
expect "^  text 1 KB of at most 4096 KB"
expect "^Opening: [0-9]* ms  within 1000 ms"
input='cd dh0:
quill save s.odt as docx
quill save s.docx as md t.md
type t.md
quill export s.docx pdf
quill fix add omw on my way
quill fix try "omw -- ok"
quill phrase add tel 011 123
quill phrase
synonym quick
endcli
'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "Quill, DOCX and PDF: exit status $status, expected 33"
expect "^Saved as s.docx"
expect "^page: A4 landscape"
expect "^header: Neo |  | {page}"
expect "^style.normal: .*font=\"Open Sans\" size=13"
expect "^style.h1: .*size=22 color=#2040a0"
expect "^Quill, export: s.docx → s.pdf (PDF, 3 pages"
# Quick correct (step 1663).
expect "^on my way – ok"
# Phrases and synonyms (step 1664).
expect "^  tel .* yours .* 011 123"
expect "^  adjective: agile, nimble"
input='cd dh0:
quill print s.docx pages 1 to s.pcl
quill save s.odt as template skola
quill templates
quill new template skola u.odt
quill view u.odt
quill codes u.odt
basic quillkeys "wp"
quill keys set ctrl+d=footnote
quill keys neo
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Quill, print and own templates: exit status $status, expected 33"
expect "^Printer job: s.pcl (pages 1,"
expect "^Template: DH0:Templates/skola.odt"
expect "^New document: u.odt"
# Show codes (step 1661), the keys (step 1662).
expect "^  \[Cell 1, 1\]"
expect "^Keys in Quill: WordPerfect"
expect "^  footnote .*Ctrl+D  (Footnote)  yours"
# Step 1675: Quill's tabs, the strip, a button on Mine.
input='quill bar add link\rquill bar add nothing\rquill bar strip\rquill bar tabs\rquill bar remove link\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "QUILL BAR: exit status $status, expected 33"
expect "^Saved quillmine=link to ENVARC:"
expect "^QUILL BAR ADD .*QUILL KEYS LIST"
expect "^Quill.s bar: the strip"
expect "^Quill.s bar: tabs with buttons"
expect "^  Mine: link"
# Steps 1676 to 1678: the panel, the small bar, the zoom and the paper.
input='quill panel left slide\rquill panel off\rquill minibar bold,link\rquill minibar nothing\rquill zoom 120\rquill zoom 9\rquill paper night desk dark side off\rquill paper white\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "QUILL PANEL: exit status $status, expected 33"
expect "^Quill.s panel: at the left, over the page"
expect "^Quill.s panel: closed"
expect "^The small bar over marked words: bold, link"
expect "^QUILL MINIBAR ON|OFF|<action,action>"
expect "^Saved quillzoom=120 to ENVARC:"
expect "^QUILL ZOOM 20[.][.]400|WIDTH|WHOLE|PAIR"
expect "^Paper: night, dark desk: yes, shadow: yes, pages side by side: no"
expect "^Paper: white, dark desk: yes"
# Steps 1687 to 1689: letters side by side, the fonts of a document and
# what stands in for them, a chart as SVG and as a PNG that opens again.
input='fonts shape "PT Serif" italic "fi AV"\recho Zdravo > ram:f.md\rquill font ram:f.md "Calibri" 12\rquill fonts ram:f.md\rquill fonts instead "Calibri" "Roboto"\rquill fonts instead "Calibri" off\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "QUILL FONTS: exit status $status, expected 33"
expect "^  fi .*grown together"
expect "^  Calibri -> Carlito: letters as wide"
expect "^In place of Calibri: Roboto"
input='echo Mart;120;30;120;30 > ram:c.csv\rchart ram:c.csv pie title "Proba" to ram:c.svg\rchart bar "Plata",60,"Kirija",25 to ram:c.png\rendcli\r'
boot "neo.shell"
input=""
expect "^ram:c.svg: Pie, rows: 1"
expect "^ram:c.png: Bars, rows: 2"
input='chart bar "Plata",60,"Kirija",25 to ram:c.png\rchart ram:c.png line to ram:d.svg\rchart "Plata"\rchart "Plata",x\rgrafikon ram:nema.csv to ram:e.svg\rtype ram:d.svg\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "CHART: exit status $status, expected 33"
expect "^ram:d.svg: Line, rows: 2"
expect "^CHART: Plata: has no number"
expect "^CHART: x: that is not a number"
expect "<svg xmlns=.*viewBox=.0 0 960 600."
# The window on the page: words marked, a size picked on the tab Home, a
# note with fonts is kept as an ODT beside it; Ctrl and the wheel, undo.
# Italics on, and off again by deleting their code (Alt+F3, step 1661);
# closed from the command line (F9 and Q, step 1662).
sock=$(mktemp -u)
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "setenv lang en\\recho Prvi red > ram:w.md\\rquill open ram:w.md page\\r{sleep 2}{sendkey ctrl-a}{sendkey f6}{sleep 0.3}{sendkey down}{sendkey right}{sendkey right}{sendkey right}{sendkey right}{sendkey right}{sendkey right}{sendkey ret}{sleep 0.3}{sendkey down}{sendkey ret}{sleep 0.3}{sendkey ctrl-i}{sleep 0.3}{sendkey alt-f3}{sleep 0.5}{sendkey left}{sleep 0.2}{sendkey delete}{sleep 0.3}{sendkey esc}{sleep 0.3}{sendkey ctrl-a}{sendkey ctrl-b}{sleep 0.3}{sendkey f11}{sleep 0.8}{sendkey f11}{sleep 0.5}{sendkey ctrl-s}{sleep 2}{sendkey f9}{sleep 0.4}q{sleep 1}quill save ram:w.odt as md ram:x.md\\rtype ram:x.md\\rtype ram:w.md\\rquill write mode goal 300\\rendcli\\r" &
boot "neo.shell"
extra=""
[ "$status" -eq 33 ] || fail "Quill's page: exit status $status, expected 33"
expect "^Saved quillcodes=on to ENVARC:"
# The writing mode there and back (F11, step 1665); the goal of the day.
expect "^  words today: 0 of 300"
expect "^Saved as ram:w.odt (fonts and colours do not fit in .md"
expect "^\[\*\*Prvi red\*\*\]{size=13}"
expect "^Prvi red"
# A macro's commands (step 1666): typed, and a style from the list.
sock=$(mktemp -u)
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "basic address quill \"type ab\": address quill \"style quote\"\\rquill open ram:m.md page\\r{sleep 2}{sendkey esc}{sleep 1}type ram:m.md\\rendcli\\r" &
boot "neo.shell"
extra=""
[ "$status" -eq 33 ] || fail "Quill's macro: exit status $status, expected 33"
expect "^> ab"
# The Neo menu open and a click above it and below it (round 100): the desk
# used to end there ("index out of bounds"), which looked like a freeze.
sock=$(mktemp -u)
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "setenv lang en\\r{mouse_move -100 -100}{mouse_move -100 -100}{mouse_move -100 -100}{mouse_move -100 -100}{mouse_move -100 -100}{mouse_move 35 100}{mouse_move 0 100}{mouse_move 0 100}{mouse_move 0 100}{mouse_move 0 100}{mouse_move 0 80}{sleep 0.3}{mouse_button 1}{mouse_button 0}{sleep 0.6}{mouse_move 100 -100}{mouse_move 0 -100}{mouse_move 0 -100}{mouse_move 0 -100}{mouse_move 0 -100}{sleep 0.3}{mouse_button 1}{mouse_button 0}{sleep 0.6}{mouse_move -100 100}{mouse_move 0 100}{mouse_move 0 100}{mouse_move 0 100}{mouse_move 0 100}{sleep 0.3}{mouse_button 1}{mouse_button 0}{sleep 0.6}{mouse_button 1}{mouse_button 0}{sleep 0.6}hangs\\rendcli\\r" &
boot "neo.shell"
extra=""
[ "$status" -eq 33 ] || fail "Neo menu, a click beside it: exit status $status, expected 33"
! grep -q "panic:" "$log" || fail "Neo menu, a click beside it: the desk ended"
expect "^Display service stopped after"
# A lesson as a card 1434 (round 94): the card stands beside Quill, its
# check sees the heading in the file, a finished lesson gets its tick.
sock=$(mktemp -u)
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "setenv lang en\\rlearn card\\rlearn quill window\\r{sleep 2}# Naslov{sleep 1}{sendkey esc}{sleep 1}learn card check\\rlearn card next\\rlearn card check\\rlearn card close\\rlearn room window\\r{sleep 2}{sendkey esc}{sleep 1}learn card next\\rlearn card next\\rlearn card next\\rlearn\\rendcli\\r" &
boot "neo.shell"
extra=""
[ "$status" -eq 33 ] || fail "lesson card: exit status $status, expected 33"
expect "^No lesson's card is open"
expect "^The card QUILL: step 1/5, done"
expect "^The card QUILL: step 2/5, to do"
expect "^The card QUILL: step 2/5, not yet"
expect "^The card is closed."
expect "^The card ROOM: step 3/3, the lesson is done"
expect "^  \[x\] ROOM "
expect "^  \[ \] QUILL "
# NEO KIT 617 to 619 (round 96): columns sorted by a title and moved by a
# drag, a cell edited, a tab closed by its mark, the button sets, colours.
input='setenv lang en\rui new list\rui text 0 Ime;Str|Zeka;9|Caki;100\rui set 0 columns 2\rui set 0 edit 1\rui show 30\rui drag 9 1 9 1\rui drag 3 1 9 1\rui set 0 value 1\rui edit 0 2 Maja\rui buttons iskra\rcolour #C0302A\rcolour last\rclip\rhelp colour\rhelp programs\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Neo Kit lists: exit status $status, expected 33"
expect "^#0: Ime;Str|Zeka;9|Caki;100"
expect "^#0: Str;Ime|9;Zeka|100;Caki"
expect "^#0: Str;Ime|9;Maja|100;Caki"
expect "^> ISKRA "
expect "^#C0302A  RGB 192 48 42  HSV 2 78 75"
expect "^Colour picker · short help (F1)"
expect "^  notes        DreamCatcher notes"
[ "$(grep -c "^#C0302A" "$log")" -ge 2 ] || fail "COLOUR LAST or the clipboard lost the colour"
# MENU 1412 (round 96): the right-click menu in the windows that had none.
# Lessons: a right click on a lesson, down twice, Enter starts it in its
# program; the Room: down twice (a greyed row is stepped over) goes back
# to the flat desk; Esc closes only the menu.
kept=$(mktemp)
cp "$rwdisk" "$kept"
keptdisk="$diskfile $diskopt"
fresh_disk
extra="-monitor unix:$sock,server,nowait"
right='{sleep 0.3}{mouse_button 2}{sleep 0.2}{mouse_button 0}{sleep 0.6}'
down='{sendkey down}{sleep 0.2}'
python3 scripts/sendkeys.py "$sock" 5 "room dh0:\r{sleep 2}$right{sendkey esc}{sleep 0.6}$right$down$down{sendkey ret}{sleep 1}icons edit\r{sleep 1}$right{sendkey esc}{sleep 0.6}{sendkey esc}{sleep 1}endcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
read_only_disk
[ "$status" -eq 33 ] || fail "Menus 1412, Room: exit status $status, expected 33"
expect "^Back to the flat desk."
expect "^Icon editor: click a colour"
fresh_disk
python3 scripts/sendkeys.py "$sock" 5 "lessons\r{sleep 2}$right$down$down{sendkey ret}{sleep 3}{sendkey esc}{sleep 1}learn card close\rendcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
read_only_disk
[ "$status" -eq 33 ] || fail "Menus 1412, Lessons: exit status $status, expected 33"
extra=""
expect "^The card is closed."
expect "^Lessons in a window"
mv "$kept" "$rwdisk"
diskfile=${keptdisk%% *}
diskopt=${keptdisk#* }
# TUNE 1477 to 1481 (round 97): measured on an NVMe disk and two
# processors, kept, seen by the next start; another processor is measured
# again by itself. HANGS answers on its own call number (it did not).
kept=$(mktemp)
cp "$rwdisk" "$kept"
keptdisk="$diskfile $diskopt"
keptdev=$diskdev
fresh_disk
diskdev="-device nvme,drive=d0,serial=neo0003"
extra="-smp 2 -cpu max"
longest=90
input='hangs\rtune test disk\rtune use\rtune show\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "TUNE 1477: exit status $status, expected 33"
expect "^Hangs: none since the start"
expect "1024 KiB × 8: .* MB/s"
expect "^Best: "
expect "^Tuned for this PC"
expect "^In use: measured for this PC"
extra="-smp 2"
input='tune off\rtune show\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "TUNE 1477, another processor: exit status $status, expected 33"
expect "^This PC has changed"
expect "^The plain ways, as before tuning"
expect "keyed    PLAIN"
extra=""
input=""
longest=
diskdev=$keptdev
mv "$kept" "$rwdisk"
diskfile=${keptdisk%% *}
diskopt=${keptdisk#* }
# ASSIST 1428 (round 95): key sentences, dates, related texts and the
# next step, by rules; a date goes into Today once.
texts=$(mktemp -d)
mkdir "$texts/school"
cat > "$texts/school/a.txt" <<'TXT'
The school gets ten computers in March. Lunch was at one and the coffee was cold.
The computers for the school need programs. The walls are blue and the door is new.
Send the list of programs for the school by Friday, please. It rained all day.
TXT
echo "Computers and programs of the school." > "$texts/school/b.txt"
echo "A pie with cheese and eggs." > "$texts/school/c.txt"
kept=$(mktemp)
cp "$rwdisk" "$kept"
keptdisk="$diskfile $diskopt"
fresh_disk
tar --format=ustar --owner=0 --group=0 --numeric-owner -rf "$rwdisk" -C "$texts" school
rm -r "$texts"
input='setenv lang en\rassist dh0:school/a.txt summary\rassist dh0:school/a.txt dates add\rassist dh0:school/a.txt dates add\rassist dh0:school/a.txt related\rassist dh0:school/a.txt next\rnote call the bank tomorrow\rassist notes add\rassist\rassist ram:none.md\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ASSIST: exit status $status, expected 33"
expect "^  - The school gets ten computers in March.$"
grep -q "^  - Lunch was" "$log" && fail "ASSIST picked the lunch"
expect "a deadline: Send the list of programs for the school by Friday, please.$"
expect "^Added to Today: 1"
expect "^Added to Today: 0"
expect "^Related texts: 1"
expect " %  DH0:school/b.txt"
expect "^The next step: Look at a related text: DH0:school/b.txt"
expect "^It names a date: ASSIST NOTES ADD"
expect "^  today:\|^  this week:"
expect "^No file ram:none.md"
mv "$kept" "$rwdisk"
diskfile=${keptdisk%% *}
diskopt=${keptdisk#* }
# CATCH 889 (round 92): a tone into the line input comes back out of the
# WAV with its pitch, without a jump, over two files. SDL's disk driver
# feeds the tone; where QEMU has no SDL the input is silence and only the
# lengths are checked.
kept=$(mktemp)
cp "$rwdisk" "$kept"
olddiskfile=$diskfile
olddiskopt=$diskopt
fresh_disk
truncate -s 32M "$rwdisk"
tone=$(mktemp)
python3 -c '
import math, struct, sys
one = b"".join(struct.pack("<hh", int(8000 * math.sin(math.tau * k / 100)), int(4000 * math.sin(math.tau * k / 50))) for k in range(100))
sys.stdout.buffer.write(one * 24000)
' >"$tone"
if qemu-system-x86_64 -audiodev help 2>/dev/null | grep -qx sdl; then in=sdl; else in=none; fi
export SDL_AUDIODRIVER=disk SDL_DISKAUDIOFILEIN="$tone" SDL_DISKAUDIOFILE=/dev/null
extra="-audiodev $in,id=snd0 -device intel-hda -device hda-duplex,audiodev=snd0"
input='catch list\rcatch test 1\rcatch to proba 23\rcatch quality voice\rcatch to glas 2\rcatch from 9\rprivacy on\rcatch test 1\rendcli\r'
longest=60
boot "neo.shell"
input=""
extra=""
longest=30
unset SDL_AUDIODRIVER SDL_DISKAUDIOFILEIN SDL_DISKAUDIOFILE
[ "$status" -eq 33 ] || fail "CATCH: exit status $status, expected 33"
expect "^> 1  Line in"
expect "^CATCH: DH0:Music/proba.wav (23000 ms, parts 2, lost 0)"
expect "^CATCH: DH0:Music/glas.wav (2000 ms, parts 1, lost 0)"
expect "^CATCH | LIST | FROM"
expect "^CATCH .*PRIVACY OFF"
takes=$(mktemp -d)
tar -xf "$rwdisk" -C "$takes" Music
python3 - "$takes/Music" "$in" <<'PY' || fail "CATCH: the recording is not the tone"
import struct, sys
def wav(name):
    d = open(sys.argv[1] + "/" + name, "rb").read()
    assert d[:4] == b"RIFF", name
    ch, rate = struct.unpack("<HI", d[22:28])
    return ch, rate, struct.unpack("<%dh" % ((len(d) - 44) // 2), d[44:])
a, b, v = wav("proba.wav"), wav("proba_2.wav"), wav("glas.wav")
assert a[:2] == b[:2] == (2, 48000) and v[:2] == (1, 24000), (a[:2], v[:2])
left = (a[2] + b[2])[::2]
assert len(left) == 23 * 48000 and len(v[2]) == 2 * 24000, (len(left), len(v[2]))
if sys.argv[2] == "sdl":
    # A busy host may lose a buffer of its own before Neo hears of it: one
    # or two jumps in 23 s. A fault of the driver would come back with every
    # turn of its ring, many times.
    jumps = [k for k, (p, q) in enumerate(zip(left, left[1:])) if abs(q - p) >= 700]
    # SDL's driver runs at 44.1 or 48 kHz: 441 to 480 Hz.
    pitch = sum(p < 0 <= q for p, q in zip(left, left[1:])) / 23
    print("catch: loudest", max(left), "jumps at", jumps[:9], "pitch", round(pitch))
    assert 7000 < max(left) < 8100 and len(jumps) <= 2 and 430 < pitch < 490
    assert max(v[2]) > 3000
PY
rm -rf "$takes" "$tone"
mv "$kept" "$rwdisk"
diskfile=$olddiskfile
diskopt=$olddiskopt

# PRODUCTION 885, 886, 888 (round 91): a song made, changed, written out as
# MIDI and WAV and read back, without the window; then the demo plays.
kept=$(mktemp)
cp "$rwdisk" "$kept"
olddiskfile=$diskfile
olddiskopt=$diskopt
fresh_disk
input='production new kolo 160 7/8 a hijaz\rproduction set kolo DRUMS pattern A 0:1:0:120 4:1:0:100\rproduction set kolo drums order AAAA\rproduction set kolo drums sub\rproduction export kolo all\rproduction import kolo.mid\rproduction show kolo-2\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "PRODUCTION: exit status $status, expected 33"
expect "^New song: DH0:Music/kolo.neosong"
expect "^I do not understand: drums sub"
expect "^  DH0:Music/kolo-drums.wav"
expect "^Done: 5.2 s of music"
expect "^Notes taken: 8$"
expect "^  160 BPM, 7/8, .* 4 bars, 0:05"
tar -xOf "$rwdisk" Music/kolo.wav | python3 -c '
import struct, sys
d = sys.stdin.buffer.read()
assert d[:4] == b"RIFF" and struct.unpack("<HI", d[22:28]) == (2, 24000), d[:44]
s = struct.unpack("<%dh" % ((len(d) - 44) // 2), d[44:])[::2]
# 7/8 at 160: a bar is 14 sixteenths, the drum on 0 and on 4.
six = 24000 * 15 // 160
loud = lambda k: max(map(abs, s[k * six : k * six + six // 2])) > 2000
assert [loud(k) for k in (0, 4, 14, 18, 28, 42)] == [True] * 6, "the drum is not on its steps"
assert not loud(13), "the drum does not stop"
' || fail "PRODUCTION: the WAV is not the song"
wav=$(mktemp --suffix=.wav)
sock=$(mktemp -u)
extra="-audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0 -monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "production demo\\r{sleep 2}{sendkey spc}{sleep 8}{sendkey esc}{sleep 1}endcli\\r" &
boot "neo.shell"
extra=""
[ "$status" -eq 33 ] || fail "PRODUCTION DEMO: exit status $status, expected 33"
expect "^Production: DH0:Music/cocek.neosong"
python3 - "$wav" <<'PY' || fail "PRODUCTION: four seconds of the demo were not heard without a hole"
import struct, sys
d = open(sys.argv[1], "rb").read()
ch, rate = struct.unpack("<HI", d[22:28])
s = struct.unpack("<%dh" % ((len(d) - 44) // 2), d[44:44 + (len(d) - 44) // 2 * 2])[::ch]
# Half seconds: a drum pattern has quiet moments between its hits.
n = rate // 2
loud = "".join("x" if max(map(abs, s[a:a + n])) > 200 else "." for a in range(0, len(s) - n, n))
print("production, halves of a second:", loud)
sys.exit(0 if "x" * 8 in loud else 1)
PY
rm -f "$wav"
mv "$kept" "$rwdisk"

# Hi Fi Sound Box with a modern face 1739 to 1752 (round 125): words of both
# languages find the command, Make takes more tracks, and the room Edit opens a
# WAV, runs an own recipe (backwards, then saved beside the old file) and
# leaves the old file as it was.
kept=$(mktemp)
cp "$rwdisk" "$kept"
fresh_disk
add=$(mktemp -d)
mkdir -p "$add/Music" "$add/Recipes"
python3 - "$add" <<'PY'
import struct, sys
# Quiet at the beginning, loud at the end: backwards it is the other way.
s = [(300 if k < 24000 else 12000) * (1 if k // 40 % 2 else -1) for k in range(48000)]
b = struct.pack("<48000h", *s)
h = b"RIFF" + struct.pack("<I", 36 + len(b)) + b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 1, 24000, 48000, 2, 16) + b"data" + struct.pack("<I", len(b))
open(sys.argv[1] + "/Music/glas.wav", "wb").write(h + b)
open(sys.argv[1] + "/Recipes/naopako.txt", "w").write("open DH0:Music/glas.wav\nreverse\nsave\n")
PY
(cd "$add" && tar --format=ustar -cf "$rwdisk" Music Recipes)
truncate -s 32M "$rwdisk"
sock=$(mktemp -u)
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "soundbox do podkast\\rsoundbox do hiss\\rsoundbox workspace\\rproduction new mnogo\\rproduction set mnogo tracks 12\\rproduction show mnogo\\r{sleep 1}soundbox edit recipe file DH0:Recipes/naopako.txt\\r{sleep 5}{sendkey ret}{sleep 4}{sendkey esc}{sleep 1}soundbox find glas\\r{sleep 2}soundbox\\r{sleep 3}{sendkey alt-5}{sleep 2}{sendkey esc}{sleep 1}endcli\\r" &
longest=60
boot "neo.shell"
longest=30
extra=""
[ "$status" -eq 33 ] || fail "SOUNDBOX 1739: exit status $status, expected 33"
expect "SOUNDBOX edit podcast"
expect "SOUNDBOX edit fx hiss"
expect "^\* all "
expect "^Saved: DH0:Music/glas-2.wav"
expect "^Found: 2"
# Alt+5 goes to the room Sounds.
expect "^Saved soundboxroom=sounds"
tar -xf "$rwdisk" -C "$add" Music
python3 - "$add/Music" <<'PY' || fail "SOUNDBOX 1743: the sound is not backwards, or the old file changed"
import struct, sys
def loud(name):
    d = open(sys.argv[1] + "/" + name, "rb").read()
    s = struct.unpack("<%dh" % ((len(d) - 44) // 2), d[44:])
    h = len(s) // 2
    return len(s), max(map(abs, s[: h - 2000])), max(map(abs, s[h + 2000 :]))
a, b = loud("glas.wav"), loud("glas-2.wav")
print("soundbox edit:", a, b)
assert a == (48000, 300, 12000) and b[0] in (48000, 96000) and b[1] > 9000 and b[2] < 900
PY
rm -rf "$add"
mv "$kept" "$rwdisk"
diskfile=$olddiskfile
diskopt=$olddiskopt
# ICON SETS 1437 (round 83): every look has its own set; ICONS SET picks
# one by hand, LOOK follows the look again.
input='icons set geos\ricons sets\ricons set look\ricons set nema\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ICON SETS 1437: exit status $status, expected 33"
expect "^Icon set: GEOS (pixel)"
expect "^  13 geos  *GEOS  *pixel  *GEOS  <- now"
expect "^  31 neon  *Night Neon  *neon  *Night Neon$"
expect "^The icons follow the look: Neo Retrofuture"
expect "^No icon set called nema"
# ICON EDITOR 1438 (round 84): my set needs the editor's colours first.
input='icons set mine\rsetenv iconbase classic\rsetenv iconmine FF0000,959595,FFFFFF,3B67A2,7B7B7B,AFAFAF,AA907C,FFA997\rsetenv iconmine2 C86F00,0D6F78,2E8B3A,C0302A,E8C547,6B4A2B,9FC6E8,3A3A50\ricons set mine\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ICON EDITOR 1438: exit status $status, expected 33"
expect "^No set of your own yet: ICONS EDIT makes one (S keeps it)."
expect "^Icon set: my set"
# ICONS 1436 to 1438, second part (round 86): 60 icons by group, a group
# from another set, one icon taken from another set, the desk size, and
# back to factory.
input='icons list\ricons mix files neon\ricons mix\ricons take 20 geos\ricons take 99 geos\ricons size 64\ricons size next\rtheme reset\ricons mix\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ICONS 1436-1438 round 86: exit status $status, expected 33"
expect "^The base set of icons (step 1436): 60 icons in four groups."
expect "34 NVMe/SSD    35 Network drive$"
expect "56 Mouse    57 Screen    58 Headphones$"
expect "^file types from the set Night Neon"
expect "^  files    file types  *Night Neon"
expect "^Program from the set GEOS"
expect "^ICONS TAKE <icon> <set>|OFF"
expect "^Desk icons: 64 px"
expect "^Desk icons: 96 px"
expect "^Icons back to factory: they follow the look, 48 px, no mixing."
expect "^  files    file types  *(the set in use)"
# Steps 223, 224, 225, 302, 333 to 336, 366, 367 and 227 (11 December
# 2026): Neo Kit gadgets, the theme file, Neo icons, thumbnails and their
# cache, GFX MODE, Help for the whole system, TOUR FROM, NOTIFY.
input='kit gadgets\rtheme test\ricons\rthumb\rthumb\rgfx mode\rgfx flip go\rhelp topics\rhelp disks\rhelp disks do\rtour from amiga\rnotify Zdravo\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "gadgets: exit status $status, expected 33"
# Step 1260: no Arc card in QEMU, so the try of flips says so.
expect "^This try is for an Intel Arc B card\|^Ova proba je za Intel Arc B"
expect "^  ProgressBar: 37/100 = 74 px of 200"
expect "^  Unknown time: the block walks, and stands still with reduced motion.$"
expect "^  PieChart (50, 25, 25): "
expect "^GADGETS: all good."
expect "^  A bad colour found at byte 12.$"
expect "^THEME: all good."
expect "^  Help         16:"
expect "^ICONS: all good."
expect "^  9 icons of a look's own, each in its look's set$"
expect "^  33 look sets, each draws all 60 icons: 3960$"
expect "^THUMB test 640x360: 640 x 360 -> 96 x 54 in [0-9]* ms; in the cache 1 thumbnails"
expect "^  The gradient is kept in the thumbnail.$"
expect "^THUMB test 640x360: 96 x 54 from the cache"
expect "^Target: 1920 x 1080 at 60.00 Hz: total 2000 x 1111, 133.320 MHz, from VESA CVT-RB v2."
expect "^  crash      When a program crashes"
expect "^  Do it: HELP disks DO   (MOUNT)"
expect "^DH0 (the first disk)"
expect "^  Shift+Alt+Alt is the warm restart, as Ctrl+Amiga+Amiga."
expect "^Notification sent: Zdravo"
# Steps 655 to 657, 206 to 209, 226, 228 and 368 (11 December 2026): the
# AmigaOS-like layout, the start scripts, the Secure Boot chain, tasks with
# BREAK, PAUSE and RESUME, the Caretaker and the sensors (a made-up sensor:
# QEMU has none), the Drawer and datatypes, iconify, KEYS FROM.
input='assign\rtype boot:s/startup-sequence\rstartup\rsecureboot\rrun hello-window &\rpause 8\rtasks\rresume 8\rbreak 8\rbreak 7\rsensors\rcaretaker\rdatatype BOOT:s/startup-sequence\rdrawer boot:\rdrawer close\riconify back\rkeys from amiga\rtour from ql\rendcli\r'
boot "neo.shell neo.temptest"
input=""
[ "$status" -eq 33 ] || fail "layout and tasks: exit status $status, expected 33"
expect "^  C: *BOOT:bin/ *commands and programs"
expect "^  S: *DH0:s/ + BOOT:s/"
expect "^  LIBS: *BOOT:libs/"
expect "^; S:Startup-Sequence, the system's start script (step 656)."
expect "^  1 BOOT:s/startup-sequence   ran"
expect "^Secure Boot: not used (started by GRUB, the normal stick)."
expect "^  yes  5 Fortress checks every file of BOOT: against SYSTEM.sha256"
expect "^\\[Task 8\\] hello-window (runs in the background"
expect "^Task 8 (hello-window) is paused."
expect "^   8  hello-window   paused    program"
expect "^Task 8 (hello-window) runs again."
expect "^BREAK sent to task 8 (hello-window)"
expect "^Task 7 (neodos) keeps the system going"
# The line may land after another one without a line break (two tasks write at once).
expect "Program hello-window ended by BREAK."
expect "^Processor: 52.5 °C (made up for the test (neo.temptest)), limit 95.0 °C"
expect "^The Caretaker is on the desk"
expect "^BOOT:s/startup-sequence: script (446"
expect "^DRAWER BOOT: 15 icons (more not shown)"
expect "^   12 Neo program"
expect "^Ctrl+Amiga+Amiga *Shift+Alt+Alt or Ctrl+Alt+Del"
expect "^  CALC 2+2 is like PRINT 2+2."
# UNIQ, repeated lines in a row.
input='echo aa > dh0:u.txt\recho aa >> dh0:u.txt\recho bb >> dh0:u.txt\recho aa >> dh0:u.txt\runiq dh0:u.txt\rdelete dh0:u.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "UNIQ: exit status $status, expected 33"
[ "$(sed -n '/> uniq /,/> delete /p' "$log" | grep -E '^(aa|bb)$' | tr -d '\r\n')" = "aabbaa" ] || fail "UNIQ shows the wrong lines"
# NUMBER, lines with numbers.
input='echo aa > dh0:n.txt\recho bb >> dh0:n.txt\rnumber dh0:n.txt\rdelete dh0:n.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "NUMBER: exit status $status, expected 33"
expect "^   1  aa"
expect "^   2  bb"
# REPEAT, a command three times.
input='repeat 3 echo ponovo\rrepeat 0 echo no\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "REPEAT: exit status $status, expected 33"
[ "$(grep -c '^ponovo' "$log")" -eq 3 ] || fail "REPEAT does not run the command three times"
expect "^REPEAT <1 to 20>"
# TAC, lines backwards.
input='echo aa > dh0:t.txt\recho bb >> dh0:t.txt\recho cc >> dh0:t.txt\rtac dh0:t.txt\rdelete dh0:t.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "TAC: exit status $status, expected 33"
[ "$(sed -n '/> tac /,/> delete /p' "$log" | grep -E '^(aa|bb|cc)$' | tr -d '\r\n')" = "ccbbaa" ] || fail "TAC shows the lines in the wrong order"
# ALIAS, a short name with and without more words after it.
input='alias hi echo Zdravo\rhi\rhi svete\ralias\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ALIAS: exit status $status, expected 33"
[ "$(sed -n "/> hi/,\$p" "$log" | grep -c "^Zdravo")" -ge 2 ] || fail "the alias does not run"
expect "^Zdravo svete"
expect "^hi = echo Zdravo"
# WAIT, two seconds by the clock.
input='wait 2\rwait 0\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "WAIT: exit status $status, expected 33"
expect "^Waited 2 seconds."
expect "^WAIT <1 to 60> seconds"
# DIR with a pattern.
input='write dh0:p/ab.txt 1\rwrite dh0:p/cd.dat 2\rdir dh0: p/*.TXT\rdir dh0:p/?d.*\rdelete dh0:p/ab.txt\rdelete dh0:p/cd.dat\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "DIR pattern: exit status $status, expected 33"
[ "$(sed -n '/> dir dh0: p/,/> delete /p' "$log" | grep -c '^  p/')" -eq 2 ] || fail "DIR with a pattern lists the wrong files"
expect "^1 file on DH0:"
# TOUCH, a new empty file and an old file that keeps its text.
input='touch dh0:e.txt\rwrite dh0:o.txt Zdravo\rtouch dh0:o.txt\rdir dh0: e.txt\rtype dh0:o.txt\rdelete dh0:e.txt\rdelete dh0:o.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "TOUCH: exit status $status, expected 33"
expect "^Made dh0:e.txt"
expect "^Touched dh0:o.txt"
expect "^  e.txt  *0 bytes"
expect "^Zdravo"
# REPLACE, a word changed twice in a file.
input='write dh0:r.txt mir i mir\rreplace dh0:r.txt mir svet\rtype dh0:r.txt\rreplace dh0:r.txt xyz a\rdelete dh0:r.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "REPLACE: exit status $status, expected 33"
expect "^Replaced 2 times in dh0:r.txt"
expect "^svet i svet"
expect "^dh0:r.txt: nothing to replace"
# SET, a variable used with $, an unset one, and the list.
input='set kome svete\recho Zdravo $kome$\recho [$nema]\rset\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "SET: exit status $status, expected 33"
expect "^Zdravo svete"
expect "^\\[\\]"
expect "^kome = svete"
# IF, with a file and with two words (one of them from a variable).
input='set a x\rif exists boot:README echo ima\rif not exists boot:nema echo nema\rif $a = x echo isto\rif $a = y echo NIJE\rif x\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "IF: exit status $status, expected 33"
expect "^ima"
expect "^nema"
expect "^isto"
expect "^IF \\[NOT\\] EXISTS"
if grep -q "^NIJE" "$log"; then fail "IF ran a command it should not"; fi
# FOR, a command for each word, and a wrong line.
input='for x in a b c do echo slovo $x\rfor x in a\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "FOR: exit status $status, expected 33"
expect "^slovo a"
expect "^slovo b"
expect "^slovo c"
expect "^FOR <name> IN"
# EDIT, a new file made with A and I, listed, saved and shown.
input='edit dh0:ed.txt\ra uno\ra tri\ri 2 dva\rr 3 TRI\rd 1\rl\rq\rw\rq\rtype dh0:ed.txt\rdelete dh0:ed.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "EDIT: exit status $status, expected 33"
expect "^   1  dva"
expect "^   2  TRI"
expect "^2 lines."
expect "^There are changes."
expect "^Saved 2 lines to dh0:ed.txt"
[ "$(sed -n '/> type dh0:ed.txt/,/> delete /p' "$log" | grep -E '^(dva|TRI)' | tr -d '\r\n')" = "dvaTRI" ] || fail "EDIT saved the wrong text"
# COPY with a pattern, into a folder.
input='write dh0:c/a.txt 1\rwrite dh0:c/b.txt 2\rwrite dh0:c/z.dat 3\rcopy dh0:c/*.txt dh0:bk/\rcopy dh0:c/*.txt dh0:bk\rdir dh0:bk/*\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "COPY pattern: exit status $status, expected 33"
expect "^2 files copied."
expect "^COPY with a pattern needs a place"
[ "$(sed -n '/> dir dh0:bk/,$p' "$log" | grep -c '^  bk/')" -eq 2 ] || fail "COPY with a pattern copied the wrong files"
# DELETE with a pattern.
input='write dh0:d/a.tmp 1\rwrite dh0:d/b.tmp 2\rwrite dh0:d/c.txt 3\rdelete dh0:d/*.tmp\rdir dh0:d/*\rdelete dh0:d/c.txt\rdelete boot:*\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "DELETE pattern: exit status $status, expected 33"
expect "^2 files deleted."
expect "^1 file on DH0:"
expect "boot:\\*: that volume is read only"
# MORE, a file of 25 lines: the first page, a key, the rest.
input='for x in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 do echo $x>>dh0:m.txt\rfor x in 16 17 18 19 20 21 22 23 24 25 do echo $x>>dh0:m.txt\rmore dh0:m.txt\r delete dh0:m.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "MORE: exit status $status, expected 33"
expect "^20"
expect "^-- more (20 of 25 lines; Q stops) --"
expect "^25"
# TREE, two folders with a file or two each.
input='write dh0:u1/a 1\rwrite dh0:u1/b 22\rwrite dh0:u2/c 333\rtree dh0: u?/*\rdelete dh0:u*\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "TREE: exit status $status, expected 33"
expect "^DH0:u1/"
expect "^  a  *1 bytes"
expect "^  b  *2 bytes"
expect "^DH0:u2/"
expect "^  c  *3 bytes"
expect "^3 files in 2 folders on DH0:"
# MOVE with a pattern, and COPY into a folder its own pattern matches.
input='write dh0:v/a.txt 1\rwrite dh0:v/b.txt 2\rcopy dh0:v/*.txt dh0:v/bk/\rmove dh0:v/bk/*.txt dh0:w/\rmove dh0:v/*.txt dh0:w/\rtree dh0: w/*\rdelete dh0:w/*\rdelete dh0:v/*\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "MOVE: exit status $status, expected 33"
expect "^2 files copied."
expect "^2 files moved."
expect "dh0:w/a.txt: already there, left alone"
expect "^0 files moved."
expect "^2 files in 1 folder on DH0:"
# PROMPT, a changed prompt and the plain one again.
input='prompt <%%v>\recho a\rprompt\recho b\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "PROMPT: exit status $status, expected 33"
expect "^<BOOT:> echo a"
expect "^BOOT:> echo b"
# !n and !!, earlier lines run again.
input='echo uno\recho dva\r!1\r!!\r!9\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "recall: exit status $status, expected 33"
[ "$(grep -c '^uno' "$log")" -eq 2 ] || fail "!1 does not run the first line again"
[ "$(grep -c '^dva' "$log")" -eq 2 ] || fail "!! does not run the line before again"
expect "^!<number> runs a line of HISTORY"
# SAVECFG, an alias, a variable and a prompt kept for the next start.
input='alias hi echo Zdravo2\rset k v\rprompt [%%v]\rsavecfg\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "SAVECFG: exit status $status, expected 33"
expect "^Saved to dh0:s/user-startup"
tar -xOf "$rwdisk" s/user-startup | grep -q "^alias hi echo Zdravo2" || fail "SAVECFG wrote the wrong file"
input='hi\rset\rdelete dh0:s/user-startup\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "user-startup: exit status $status, expected 33"
expect "^Running DH0:s/user-startup"
expect "^Zdravo2"
expect "^k = v"
expect "^\\[BOOT:\\] hi"
# DU, NEWEST and CRC on a file of known text.
input='write dh0:crc.txt 123456789\rdu dh0:\rnewest dh0:\rcrc dh0:crc.txt\rdelete dh0:crc.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "DU/NEWEST/CRC: exit status $status, expected 33"
expect "^[0-9]* files\?, [0-9]* bytes on DH0:"
expect "^crc.txt (20"
expect "^cbf43926 dh0:crc.txt"
# The clock: DATE shows the machine's time (QEMU's is the host's), and a
# file written to the disk carries it as its modification time.
input='date\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "DATE: exit status $status, expected 33"
# Today or yesterday (UTC), for a run that crosses midnight.
today="\($(date -u +%Y-%m-%d)\|$(date -u -d yesterday +%Y-%m-%d)\)"
expect "^Clock: $today [0-9][0-9]:[0-9][0-9]:[0-9][0-9] UTC"
expect "^$today [0-9][0-9]:[0-9][0-9]:[0-9][0-9] UTC"
tar -tvf "$rwdisk" notes/hello.txt | grep -q "$today" || fail "a written file does not carry today's date"
read_only_disk

# 12. The Neo menu: a click on "Neo" on the Bar opens it, "About" makes
# Dijana answer, then "Shut down" ends Neo DOS (as ENDCLI) and the system
# stops with Dijana's good night. Nothing is typed at all.
extra="-monitor unix:$sock,server,nowait"
click='{sleep 0.2}{mouse_button 1}{sleep 0.2}{mouse_button 0}{sleep 0.3}'
python3 scripts/sendkeys.py "$sock" 4 "{mouse_move -360 280}$click{mouse_move 60 -302}$click{mouse_move -60 302}$click{mouse_move 60 -42}$click" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "Neo menu: exit status $status, expected 33"
expect "^Bye."
expect "Neo DOS ended (code 0)"
expect "Dijana gave 0 tips and said good night."
grep -q "^Restarting." "$log" && fail "Shut down restarted the PC"
# Step 142: the first start opens the first-steps tour in the Welcome
# window; Next goes to page 2, a click on *Do not show again* (30 pixels
# above Next) has the desk type TOUR OFF, which keeps it in ENVARC:, and
# Skip ends the tour; then TOUR AGAIN takes that back.
fresh_disk
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "{mouse_move 60 40}$click{mouse_move 0 -30}$click{sleep 1}{mouse_move -290 30}$click{sleep 1}envarc\rtour again\rtour\rtour bad\rendcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
read_only_disk
[ "$status" -eq 33 ] || fail "tour: exit status $status, expected 33"
expect "^First start: the First steps tour is on the desk. TOUR shows it again, TOUR OFF stops showing it."
expect "^Saved tour=done to ENVARC:"
expect "^The tour will not open at the start. TOUR, Help or Neo menu > First steps show it."
expect "^tour = done"
expect "^tour is gone from ENV: and ENVARC:"
expect "^The First steps tour is on the desk."
expect "^TOUR \[OFF|ON\]"
# Step 151: the look button on the Bar (left of US) switches to the next
# look with one click; GRAB DH0 then shows the ICE Look's black desk.
saved_disk="$diskfile"
saved_opt="$diskopt"
lookdisk=$(mktemp)
cp "$disk" "$lookdisk"
diskfile="$lookdisk"
diskopt="cache=writethrough"
extra="-monitor unix:$sock,server,nowait"
input='wait 7\rgrab dh0\rendcli\r'
python3 scripts/sendkeys.py "$sock" 4 "{mouse_move 278 280}$click" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
input=""
diskfile="$saved_disk"
diskopt="$saved_opt"
[ "$status" -eq 33 ] || fail "look button: exit status $status, expected 33"
expect "^The screen is in DH0:t/grab-001.qoi"
tar -xOf "$lookdisk" t/grab-001.qoi | python3 -c '
import sys
d = sys.stdin.buffer.read()
w = int.from_bytes(d[4:8], "big")
px, idx, (r, g, b), at = [], [0] * 64, (0, 0, 0), 14
while len(px) < w * 50:
    op = d[at]; at += 1; run = 1
    if op == 0xFE:
        r, g, b = d[at:at + 3]; at += 3
    elif op >> 6 == 0:
        r, g, b = idx[op]
    elif op >> 6 == 1:
        r, g, b = (r + (op >> 4 & 3) - 2) & 255, (g + (op >> 2 & 3) - 2) & 255, (b + (op & 3) - 2) & 255
    elif op >> 6 == 2:
        dg = (op & 63) - 32; n = d[at]; at += 1
        r, g, b = (r + dg + (n >> 4) - 8) & 255, (g + dg) & 255, (b + dg + (n & 15) - 8) & 255
    else:
        run = (op & 63) + 1
    idx[(r * 3 + g * 5 + b * 7 + 255 * 11) % 64] = (r, g, b)
    px += [(r, g, b)] * run
r, g, b = px[40 * w + 10]  # under the menu bar (step 614)
assert r + g + b < 60, ("the desk is not the ICE black", r, g, b)
' || fail "a click on the look button did not switch to the ICE Look"
rm -f "$lookdisk"
# Steps 382 to 384: in the Roots look the Gramophone tile is on the desk
# (palm-wood plinth at the top left, beside the desk icons and under the
# menu bar since round 89) over the Roots backdrop (no Neo
# Silver blue-grey at the top of the desk). Step 143: the pointer is white
# with a black edge in every look, also on the Roots sand.
lookdisk=$(mktemp)
cp "$disk" "$lookdisk"
diskfile="$lookdisk"
diskopt="cache=writethrough"
extra="-monitor unix:$sock,server,nowait"
input='setenv look roots\rwait 5\rgrab dh0\rendcli\r'
python3 scripts/sendkeys.py "$sock" 3 "{mouse_move 1 1}" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
input=""
diskfile="$saved_disk"
diskopt="$saved_opt"
[ "$status" -eq 33 ] || fail "Roots Gramophone: exit status $status, expected 33"
expect "^The screen is in DH0:t/grab-001.qoi"
tar -xOf "$lookdisk" t/grab-001.qoi | python3 -c '
import sys
d = sys.stdin.buffer.read()
w = int.from_bytes(d[4:8], "big")
px, idx, (r, g, b), at = [], [0] * 64, (0, 0, 0), 14
while len(px) < w * 310:
    op = d[at]; at += 1; run = 1
    if op == 0xFE:
        r, g, b = d[at:at + 3]; at += 3
    elif op >> 6 == 0:
        r, g, b = idx[op]
    elif op >> 6 == 1:
        r, g, b = (r + (op >> 4 & 3) - 2) & 255, (g + (op >> 2 & 3) - 2) & 255, (b + (op & 3) - 2) & 255
    elif op >> 6 == 2:
        dg = (op & 63) - 32; n = d[at]; at += 1
        r, g, b = (r + dg + (n >> 4) - 8) & 255, (g + dg) & 255, (b + dg + (n & 15) - 8) & 255
    else:
        run = (op & 63) + 1
    idx[(r * 3 + g * 5 + b * 7 + 255 * 11) % 64] = (r, g, b)
    px += [(r, g, b)] * run
assert px[65 * w + 110] == (0x7A, 0x4E, 0x2D), ("no Gramophone plinth", px[65 * w + 110])
r, g, b = px[2 * w + w // 2]
assert not (b > r and b > 0x40), ("the desk is not the Roots backdrop", r, g, b)
assert px[301 * w + 401] == (0, 0, 0), ("the pointer has no black edge", px[301 * w + 401])
assert px[305 * w + 402] == (255, 255, 255), ("the pointer is not white", px[305 * w + 402])
' || fail "the Roots look has no Gramophone, no Roots backdrop or no white pointer"
rm -f "$lookdisk"
# RESTART typed in Neo DOS (the owner's report, 3.12.2026): as the Neo menu.
# RESTART FULL goes through the BIOS: QEMU (-no-reboot) stops with 0.
input='restart full\r'
boot "neo.shell"
input=""
[ "$status" -eq 0 ] || fail "RESTART FULL: exit status $status, expected 0 (a reset)"
expect "^Neo DOS ends; the PC starts again through the BIOS"
expect "^Restarting."
expect "no warm jump (a restart through the BIOS was asked for)"
# A plain RESTART is warm (kexec, docs/RAD.md): Neo jumps back into itself
# without the firmware, so QEMU (-no-reboot) does not stop; the second
# Neo DOS reads the next line, RAD: kept its file, four processors again.
set +e
(sleep 1; printf 'write rad:warm.txt toplo\rrestart\r'; sleep 9; printf 'type rad:warm.txt\rendcli\r') |
    timeout 40 qemu-system-x86_64 -machine q35 -m 512M -smp 4 -display none -serial stdio -no-reboot $exitdev \
        -device qemu-xhci -device usb-kbd -device intel-hda -device hda-duplex \
        -kernel "$kernel" -initrd "$bootfs" -append "neo.shell" >"$log" 2>&1
status=$?
set -e
echo "--- boot: warm restart (exit $status)"
cat "$log"
[ "$status" -eq 33 ] || fail "warm restart: exit status $status, expected 33"
expect "^Restart: warm, without the BIOS (kexec): Neo jumps back into itself..."
expect "^Warm start: Neo jumped back into itself without the BIOS (kexec); memory was kept."
expect "^Command line: neo.shell neo.warm=1"
expect "^RAD: came back after the restart: 1 file, 5 bytes."
expect "^toplo"
[ "$(grep -c '^SMP: 4 processors listed, 4 running' "$log")" -eq 2 ] || fail "warm restart: the processors did not all start again"
[ "$(grep -c '^USB keyboard and mouse: reading reports.' "$log")" -eq 2 ] || fail "warm restart: USB did not come back"
# RAD: on the disk (level 2, step 616): with DH0: a Neo disk, Neo DOS
# writes RAD: to DH0:radkeep/ when it ends, and the next cold start puts
# it back (the copy is then removed from the disk).
fresh_disk
input='write rad:dok.txt na disku\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "RAD: to the disk: exit status $status, expected 33"
expect "^RAD: 1 file written to DH0:radkeep/ for the next start"
input='type rad:dok.txt\recho\rdir dh0:radkeep\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "RAD: from the disk: exit status $status, expected 33"
expect "^RAD: 1 file came back from DH0:radkeep/ (written there at the last shut down)"
expect "^na disku"
read_only_disk
input=""
# Step 374: Cyrillic (and č) typed, written and shown as letters, not dots.
input='echo Здраво, Србијо! ЉЊЏЂЋЖЧШ љњџђћжчш\rwrite ram:ћирилица.txt Ја волим Србију\rtype ram:ћирилица.txt\recho\rhead ram:ћирилица.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Cyrillic: exit status $status, expected 33"
expect "^Здраво, Србијо! ЉЊЏЂЋЖЧШ љњџђћжчш"
expect "^Wrote 28 bytes to ram:ћирилица.txt"
expect "^Ја волим СрбијуBOOT:> echo"
[ "$(grep -c '^Ја волим Србију' "$log")" -ge 2 ] || fail "Cyrillic: HEAD did not show the line"
# Step 373: Neo DOS speaks the desk's language: Serbian, then Cyrillic
# (made from the Latin; commands, volumes and keys stay as they are).
input='setenv lang sr\rtype nema.txt\rsetenv lang cyr\rtype nema.txt\rhelp\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Neo DOS in Serbian: exit status $status, expected 33"
expect "^Jezik: srpski, latinica (dugme jezika gore desno ga menja)"
expect "^nema.txt: nema takvog fajla"
expect "^Језик: српски, ћирилица (дугме језика горе десно га мења)"
expect "^nema.txt: нема таквог фајла"
expect "^Фајлови: DIR \\[вол:\\] \\[узорак\\], TYPE <фајл>"
expect "^Стрелице, Home, End и Delete уређују ред"
expect "^Довиђења."
# Steps 590, 594 and 596: the look Ја волим Србију. Neo DOS speaks
# Cyrillic in it, the prompt is Бре>, ДИР is DIR, RECNIK finds a word typed
# without its marks, BRE answers.
input='setenv look srbija\rrecnik komsibut\rbre\rдир\rsetenv look silver\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Ja volim Srbiju: exit status $status, expected 33"
# Neo DOS speaks Cyrillic in this look, so the look line does too (step 758).
expect "^Изглед: Ja volim Srbiju (I love Serbia) (Win+L"
expect "^BOOT: Бре> recnik komsibut"
expect "^комшибут: Покретање толико гласно да комшија зна да си будан."
expect "^Фајлова на BOOT: 76"
expect "^Look: Neo Silver"
expect "^Bye."
# Steps 592 and 593: the feast, the backdrop and Čika Bre, set from Neo DOS
# while the look speaks Cyrillic.
input='setenv look srbija\rsetenv gozba jagnje\rsetenv pozadina vasar\rsetenv cikabre ne\rsetenv kolo 30s\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Srbija feast: exit status $status, expected 33"
expect "^Гозба: јагње"
expect "^Позадина: Вашар"
expect "^Чика Бре се одмара."
expect "^Коло креће после 30 s."
# Step 421: BENCH SAVE writes the anonymous result file (RAM: when DH0:
# is read-only), with the processor, the tests and the mark.
extra="-smp 2"
input='bench save\rtype ram:bench-result.txt\rbench standard\rendcli\r'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "BENCH SAVE: exit status $status, expected 33"
expect "^Saved RAM:bench-result.txt ([0-9]* bytes, anonymous)"
expect "^# Anonymous: no names, serial numbers or addresses."
expect "^processors=2$"
expect "^int=[1-9][0-9]*$"
expect "^all=[1-9][0-9]*$"
expect "^mark_pi5_milli=[1-9][0-9]*$"
# Step 423: BENCH STANDARD runs the work of sysbench (cpu on 1 and on 2
# processors, memory, threads as port messages, fileio on RAM:).
expect "^BENCH STANDARD: the work of sysbench 1.0"
expect "^  cpu, primes to 10000, 1 thread  *events/s  *[0-9]*\.[0-9][0-9]  sysbench cpu run$"
expect "^  cpu, primes to 10000, 2 threads  *events/s  *[0-9]*\.[0-9][0-9]  sysbench cpu --threads=2 run$"
expect "^  memory, write, block 1K  *MiB/s  *[1-9][0-9]*\.[0-9][0-9]  sysbench memory run$"
expect "^  threads (messages through a port)  *events/s  *[1-9][0-9]*\.[0-9][0-9]  sysbench threads run$"
expect "^  fileio, seqwr, 128 KiB on RAM:  *MiB/s  *[1-9][0-9]*\.[0-9][0-9]  sysbench fileio"
expect "^  fileio, seqrd, 128 KiB on RAM:  *MiB/s  *[1-9][0-9]*\.[0-9][0-9]  sysbench fileio"
# Step 596: RECNIK DODAJ keeps the user's word on DH0:, RECNIK LISTA lists
# it; after a restart in the look, the word of the day greets in Cyrillic
# and the added word is found.
fresh_disk
input='recnik dodaj zmajkafa = Kafa posle ponoci.\rrecnik lista\rsetenv save look srbija\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "RECNIK DODAJ: exit status $status, expected 33"
expect "^Added to the dictionary: zmajkafa"
expect "prasebajt, zmajkafa"
expect "^9 words; RECNIK ADD word = meaning adds yours."
input='recnik zmajkafa\rsetenv save look silver\rendcli\r'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "RECNIK after restart: exit status $status, expected 33"
expect "^Реч дана: "
expect "^змајкафа: Кафа после поноци."
# Step 594: the boot screen of Ја волим Србију, its own line and Dijana's
# words (Cyrillic on the screen, Latin letters in the log).
boot "neo.look=srbija neo.test"
[ "$status" -eq 33 ] || fail "Srbija boot screen: exit status $status, expected 33"
expect '^Boot screen: Ja volim Srbiju. "\(Polako, bre\.\|Samo da provri kafa\.\|Stize, stize\.\)"'
expect "^Dijana: \(Cika Bre\|Izuvaj se\|Jos malo, bre\)"
# Step 372: the desk's language. SETENV lang sr, then a click on the menu bar's
# language button (step 615; the time until then) goes on to Cyrillic, which the desk has Neo DOS keep (SETENV SAVE).
fresh_disk
extra="-monitor unix:$sock,server,nowait"
input='setenv lang sr\r'
python3 scripts/sendkeys.py "$sock" 5 "{mouse_move 375 -288}$click{sleep 1}getenv lang\rendcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "Language: exit status $status, expected 33"
expect "^Jezik: srpski, latinica (dugme jezika gore desno ga menja)"
expect "^Језик: српски, ћирилица (дугме језика горе десно га мења)"
expect "^Сачувано lang=cyr у ENVARC:"
expect "^cyr"
# Step 613: the right-click menu. A right click on the Bar opens the desk's
# menu; its Jezik item switches the language as the Neo menu's does. Then
# Shift+F10 opens the same menu from the keyboard, where the pointer is.
# (Six items since step 614: the menu stands at y 387, Jezik at 456.)
fresh_disk
extra="-monitor unix:$sock,server,nowait"
rclick='{sleep 0.2}{mouse_button 2}{sleep 0.2}{mouse_button 0}{sleep 0.5}'
python3 scripts/sendkeys.py "$sock" 5 "{mouse_move 100 280}$rclick{mouse_move 20 -124}$click{sleep 1}{mouse_move -20 124}{sleep 0.3}{sendkey shift-f10}{sleep 0.8}{mouse_move 20 -124}$click{sleep 1}endcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
read_only_disk
[ "$status" -eq 33 ] || fail "Right-click menu: exit status $status, expected 33"
expect "^Language: English (the language button at the top right switches it)"
expect "^Jezik: srpski, latinica (dugme jezika gore desno ga menja)"
# Step 614: the menu bar at the top. A click on Izgled pulls its menu down,
# Jezik in it switches the language; SETENV menubar off takes the bar away.
fresh_disk
extra="-monitor unix:$sock,server,nowait"
input=''
python3 scripts/sendkeys.py "$sock" 5 "{mouse_move -260 -288}$click{sleep 0.5}{mouse_move 20 78}$click{sleep 1}setenv menubar off\rendcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
read_only_disk
[ "$status" -eq 33 ] || fail "Menu bar: exit status $status, expected 33"
expect "^Language: English (the language button at the top right switches it)"
expect "^Menu bar at the top: off (a right click on the desk brings it back)"
# Step 597: Help › Rečnik in the menu bar types RECNIK DANA into Neo DOS
# (step 1375: Help in headings, Rečnik the 8th row, under Learning;
# round 42 added Manual for this program as the 3rd).
extra="-monitor unix:$sock,server,nowait"
input=''
python3 scripts/sendkeys.py "$sock" 5 "{mouse_move -100 -296}$click{sleep 0.5}{mouse_move 0 219}$click{sleep 1}endcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "Help Recnik: exit status $status, expected 33"
expect "^BOOT:> recnik dana"
expect "^Word of the day: "
# Step 438: View › Choose a look... opens the look chooser on the desk; a
# click on ICE Look puts it on at once and Neo DOS keeps it in ENVARC:.
fresh_disk
extra="-monitor unix:$sock,server,nowait"
input=''
# (Step 1375: Choose a look... is View's second row.)
python3 scripts/sendkeys.py "$sock" 5 "{mouse_move -260 -288}$click{sleep 0.5}{mouse_move 20 55}$click{sleep 1}{mouse_move 0 130}$click{sleep 1}endcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
read_only_disk
[ "$status" -eq 33 ] || fail "Look chooser: exit status $status, expected 33"
# (the kernel's boot line can land before the prompt on a slow runner)
expect "setenv save look ice$"
expect "^Saved look=ice to ENVARC:"
# Step 147: Neo DOS's window in front (its button on the Bar), then
# Window › Widget or window: it becomes a widget; Neo DOS goes on.
extra="-monitor unix:$sock,server,nowait"
input=''
python3 scripts/sendkeys.py "$sock" 5 "{mouse_move -170 280}$click{sleep 0.5}{mouse_move -150 -568}$click{sleep 0.5}{mouse_move 0 81}$click{sleep 1}echo widget ok\rendcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "Widget: exit status $status, expected 33"
expect "^widget ok"
# Step 422: Neo › Neo SysInfo with no BENCH marks yet types BENCH into Neo
# DOS; when BENCH ends, the Neo SysInfo window opens with the bars.
extra="-monitor unix:$sock,server,nowait"
input=''
# (Step 1375: in the group Computer, which opens to the side.)
python3 scripts/sendkeys.py "$sock" 5 "{mouse_move -370 -296}$click{sleep 0.5}{mouse_move 0 115}$click{sleep 0.5}{mouse_move 470 0}$click{sleep 14}endcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "Neo SysInfo: exit status $status, expected 33"
expect "^BOOT:> bench"
expect "^Verdict: "
# Steps 490 to 494: a program Neo DOS runs is stopped; the desk opens the
# Grim Reaper window (the kernel logs that it gave the report), Details
# shows the registers, Save report types GURU SAVE, Continue closes it.
# GURU DETAILS, GURU STYLE CLASSIC (a frame of stars) in Neo DOS.
extra="-monitor unix:$sock,server,nowait"
input=''
python3 scripts/sendkeys.py "$sock" 5 "crash\r{sleep 4}{mouse_move -26 41}$click{sleep 1}{mouse_move 109 0}$click{sleep 2}{mouse_move -327 0}$click{sleep 1}guru details\rguru style classic\rguru\rendcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "Grim Reaper window: exit status $status, expected 33"
expect "Grim Reaper window: the desk shows the report."
expect "^Saved to RAM:guru-report.txt ([0-9]* bytes)"
expect "^crash (page fault), Guru Meditation #0000000E\.[0-9A-F]\{8\}"
expect "^  rax=[0-9a-f]* rbx=[0-9a-f]* rcx="
expect "^  Return addresses: "
expect "^  \* crash was stopped: page fault"
# Step 493: on a writable disk the Guru number is kept and said once at the
# next start (QEMU restarts with the disk as it was).
fresh_disk
set +e
(sleep 1; printf 'crash\rrestart\r'; sleep 9; printf 'endcli\r') |
    timeout 40 qemu-system-x86_64 -machine q35 -m 512M -display none -serial stdio $exitdev \
        -drive file="$diskfile",format=raw,if=none,id=d0,$diskopt $diskdev \
        -kernel "$kernel" -initrd "$bootfs" -append "neo.shell" >"$log" 2>&1
status=$?
set -e
read_only_disk
echo "--- boot: the Guru number at the next start (exit $status)"
cat "$log"
[ "$status" -eq 33 ] || fail "Guru at the next start: exit status $status, expected 33"
expect "^Last time the system stopped a program: crash, Guru Meditation #0000000E\."
[ "$(grep -c '^Last time the system stopped a program' "$log")" -eq 1 ] || fail "Guru at the next start: said more than once"
# RAD: level 3 (docs/RAD.md): RAD: survives a restart Neo starts itself.
# Without -no-reboot QEMU starts again with its RAM as it was; the second
# boot finds the files; one deleted (into RAD:'s Bin), the third boot finds
# the file and the Bin.
set +e
(sleep 1; printf 'write ram:a.txt zdravo\rcopy ram:a.txt rad:b.txt\rwrite ram:c.txt jos\rcopy ram:c.txt rad:dva.txt\rrestart\r'
    sleep 9; printf 'dir rad:\rtype rad:b.txt\rtype rad:dva.txt\rdelete rad:dva.txt\rrestart\r'
    sleep 9; printf 'dir rad:\rendcli\r') |
    timeout 60 qemu-system-x86_64 -machine q35 -m 512M -display none -serial stdio $exitdev \
        -drive file="$disk",format=raw,if=none,id=d0,readonly=on $diskdev \
        -kernel "$kernel" -initrd "$bootfs" -append "neo.shell" >"$log" 2>&1
status=$?
set -e
echo "--- boot: RAD: over two restarts (exit $status)"
cat "$log"
[ "$status" -eq 33 ] || fail "RAD: level 3: exit status $status, expected 33"
expect "^RAD: kept 2 files (9 bytes) for the restart."
expect "^RAD: came back after the restart: 2 files, 9 bytes."
expect "^zdravo"
# DELETE puts the file in RAD:'s own Bin, which is kept too.
expect "^  trash/dva.txt  *3 bytes"
[ "$(grep -c '^RAD: kept 2 files (9 bytes) for the restart.' "$log")" -eq 2 ] || fail "RAD: level 3: not kept at both restarts"
[ "$(grep -c '^RAD: came back' "$log")" -eq 2 ] || fail "RAD: level 3: the files did not come back twice"
# Both restarts were warm (no firmware): the second says so in its command line.
expect "^Command line: neo.shell neo.warm=2"
# Step 138: the Neo menu's Restart ends Neo DOS the same way, and then the
# PC restarts (QEMU, with -no-reboot, stops with 0 on a reset).
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "{mouse_move -360 280}$click{mouse_move 60 -94}$click" &
keys=$!
boot "neo.shell neo.restart=bios"
wait $keys || true
extra=""
[ "$status" -eq 0 ] || fail "Restart: exit status $status, expected 0 (a reset)"
expect "Neo DOS ended (code 0)"
expect "^Restarting."
# Step 149 (Q12): in the ICE Look the RESET square on the Bar (left of
# Dijana) asks Restart, Shut down or Cancel; Restart restarts the PC.
extra="-monitor unix:$sock,server,nowait"
input='setenv look ice\r'
python3 scripts/sendkeys.py "$sock" 5 "{mouse_move 178 280}$click{mouse_move -280 -241}$click" &
keys=$!
boot "neo.shell neo.restart=bios"
wait $keys || true
extra=""
input=""
[ "$status" -eq 0 ] || fail "RESET: exit status $status, expected 0 (a reset)"
expect "Neo DOS ended (code 0)"
expect "^Restarting."
# Ctrl+Amiga+Amiga: Ctrl with both Win keys on a USB keyboard, held 2.5 s
# (step 697: the salute is held 2 seconds and saves the state first).
extra="-device qemu-xhci -device usb-kbd -monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "{sendkey ctrl-meta_l-meta_r 2500}" &
keys=$!
boot "neo.shell neo.restart=bios"
wait $keys || true
extra=""
[ "$status" -eq 0 ] || fail "Ctrl+Win+Neo: exit status $status, expected 0 (a reset)"
expect "Soft reset (keyboard)."
# Shift + left Alt + right Alt (the owner's soft reset, 2 December 2026):
# on a USB keyboard and on the PS/2 one (through the keyboard service).
extra="-device qemu-xhci -device usb-kbd -monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "{sendkey shift_r-alt-alt_r 2500}" &
keys=$!
boot "neo.shell neo.restart=bios"
wait $keys || true
extra=""
[ "$status" -eq 0 ] || fail "Shift+Alt+Alt (USB): exit status $status, expected 0 (a reset)"
expect "Soft reset (keyboard)."
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 "{sendkey shift-alt-alt_r 2500}" &
keys=$!
boot "neo.shell neo.restart=bios"
wait $keys || true
extra=""
[ "$status" -eq 0 ] || fail "Shift+Alt+Alt (PS/2): exit status $status, expected 0 (a reset)"
expect "Soft reset (keyboard)."

# Steps 697 and 698: the state save. The salute held 2.5 s on the USB
# keyboard asks Neo DOS to save the state first (ENV:, aliases, the
# volume, the lines typed) to DH0:state/, then the OS reset; the next
# start picks up where it was left.
fresh_disk
extra="-device qemu-xhci -device usb-kbd -monitor unix:$sock,server,nowait"
input='set kept yes\rcd ram:\r'
python3 scripts/sendkeys.py "$sock" 5 "{sendkey ctrl-alt-delete 2500}" &
keys=$!
boot "neo.shell neo.restart=bios"
wait $keys || true
extra=""
input=""
[ "$status" -eq 0 ] || fail "salute with state save: exit status $status, expected 0 (a reset)"
expect "Three-finger salute: hold it for 2 seconds (it saves the state first)..."
expect "^Soft reset (keyboard): asking Neo DOS to save the state first."
expect "^State saved to DH0:state/ (1 setting, 0 programs, 2 lines typed); now the OS reset."
expect "^Restarting."
input='set\rstate\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "state restore: exit status $status, expected 33"
expect "^Picking up where you left off (restart, [0-9:]* UTC): 1 setting, 0 programs, 2 lines typed."
expect "^kept = yes"
expect "^RAM:"
expect "^  DH0:state/snap-a  #1 "
# Shut down (ENDCLI) is a clean end: the snapshots go.
input='state\rendcli\r'
boot "neo.shell"
grep -q "^Picking up where you left off" "$log" && fail "a clean end still brought the state back"
expect "^  No state snapshots (STATE SAVE makes one)."
# A short press does nothing (a slip of the hand).
input=""
extra="-device qemu-xhci -device usb-kbd -monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 5 "{sendkey ctrl-alt-delete}{sleep 1}endcli\r" &
keys=$!
boot "neo.shell neo.restart=bios"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "short salute: exit status $status, expected 33 (no reset)"
expect "Three-finger salute let go too soon"
grep -q "^Soft reset (keyboard)" "$log" && fail "a short salute restarted"
# The automatic snapshot (step 698, a beat a second here) and a power
# cut (QEMU quits): the next start is back where it was.
fresh_disk
extra="-monitor unix:$sock,server,nowait"
input='set kept power\r'
python3 scripts/sendkeys.py "$sock" 10 "{quit}" &
keys=$!
boot "neo.shell neo.statetick=1"
wait $keys || true
extra=""
input='set\rstate\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "after a power cut: exit status $status, expected 33"
expect "^Picking up where you left off (automatic snapshot, [0-9:]* UTC): 1 setting"
expect "^After a power cut: the last automatic snapshot came back. STATE FORGET starts clean."
expect "^kept = power"
expect "^If the power goes out, you are 5 minutes back where you left off."
# Step 699: Prefs and Advanced Prefs with one search; step 691: the
# tester's desk.
input='prefs\rprefs advanced\rprefs find zvuk\rtester\rtester tasks\rtester pass 1\rtester fail 2\rtester export\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "PREFS and TESTER: exit status $status, expected 33"
expect "^Prefs (the everyday ones; PREFS ADVANCED for the rest, PREFS FIND <word> searches both):"
expect "^  Effects: Off, Calm, Full: default  (EFFECTS OFF|CALM|FULL)"
expect "^Advanced Prefs (everything that is not everyday; PREFS for the everyday ones):"
expect "^  Hard reset (full PC reset through the BIOS)  (RESTART FULL, Shift+Shift+Esc)"
expect "^  RAD: in memory (experiment)"
expect "^  System sound: default  (SETENV SAVE zvuk on|off) \[Prefs\]"
expect "^Tester's desk"
# The count and the first task come from the ISO's own list, which
# changes every round.
tasks=$(grep -c '^[0-9]' system/tools/tester/tasks-en.txt)
first=$(grep -m1 '^1 |' system/tools/tester/tasks-en.txt | cut -d'|' -f2 | sed 's/^ *//; s/ *$//' | sed 's/^\[[^]]*\] //' | cut -c1-12)
expect "^  This ISO's test tasks: $tasks (TESTER TASKS)"
expect "^  1. \[-\] \[S-[0-9]* [0-9a-z]*/[0-9]*\] $first"
expect "^Task 2: Failed"
expect "^Written to DH0:tester-results.md"
# The whole Word list (600 tasks and more) pages by 20; the results file
# is read from the disk (typing it takes longer than the boot's time).
expect "^More: TESTER TASKS 21 (or TESTER TASKS ALL)"
tar -xOf "$diskfile" tester-results.md | grep -q "^| 1 | \[S-[0-9]* [0-9a-z]*/[0-9]*\] $first" || fail "TESTER EXPORT: task 1 is not in tester-results.md"

# Step 146: sound. An HD Audio controller with QEMU's output codec; the
# kernel finds the way out (pin, converter), SOUND shows it, SOUND TEST
# plays the chime into a WAV file: A (440 Hz), then E (660 Hz).
wav=$(mktemp --suffix=.wav)
extra="-audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0"
input='sound\rsound test\rsound bad\rendcli\r'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "SOUND: exit status $status, expected 33"
expect "^Sound: HD Audio controller 8086:2668, codec 1af4:"
expect "^Sound out: line out (rear green) (codec 0, pin 0x[0-9a-f]*) <- 0x[0-9a-f]* (converter), 48 kHz, 16 bits, stereo."
expect "^Played Neo's chime: A, then E (0.6 s)."
expect "^Sound mode: Everyday, 48 kHz, 16 bits"
expect "^SOUND \[TEST | FRULA | KUCANJE | TRUBA | STUDIO | EVERYDAY\]"
python3 - "$wav" <<'PY' || fail "SOUND TEST did not play the chime"
import struct, sys, wave
w = wave.open(sys.argv[1])
d = w.readframes(w.getnframes())
left = [struct.unpack_from("<h", d, 4 * i)[0] for i in range(len(d) // 4)]
loud = [i for i, x in enumerate(left) if abs(x) > 1000]
assert loud, "silence"
rate = w.getframerate()
seg = left[loud[0]:loud[0] + rate // 10]
f = sum(1 for a, b in zip(seg, seg[1:]) if a < 0 <= b) * rate / len(seg)
assert 400 < f < 480, ("the first note is not A", f)
assert 0.4 * rate < loud[-1] - loud[0] < 0.9 * rate, ("the chime is not 0.6 s", loud[-1] - loud[0])
PY
rm -f "$wav"
grep -q "^Sound: no HD Audio controller." "$log" && fail "SOUND: the controller was not found"
# Step 331: Sonic Weapon's Studio profile plays in the best mode the
# converter takes (96 kHz with QEMU's codec); the chime still starts on A.
wav=$(mktemp --suffix=.wav)
fresh_disk
extra="-audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0"
input='sound studio
sound test
sound
endcli
'
boot "neo.shell"
input=""
extra=""
read_only_disk
[ "$status" -eq 33 ] || fail "SOUND STUDIO: exit status $status, expected 33"
expect "^Sound profile: Studio, 96 kHz, 16 bits, stereo."
expect "^Saved sound=studio to ENVARC:"
expect "(converter), 96 kHz, 16 bits, stereo"
python3 - "$wav" <<'PY' || fail "SOUND STUDIO did not play the chime"
import struct, sys, wave
w = wave.open(sys.argv[1])
d = w.readframes(w.getnframes())
left = [struct.unpack_from("<h", d, 4 * i)[0] for i in range(len(d) // 4)]
loud = [i for i, x in enumerate(left) if abs(x) > 1000]
assert loud, "silence"
rate = w.getframerate()
seg = left[loud[0]:loud[0] + rate // 10]
f = sum(1 for a, b in zip(seg, seg[1:]) if a < 0 <= b) * rate / len(seg)
assert 400 < f < 480, ("the first note is not A", f)
PY
rm -f "$wav"
# Step 868: the sound cards view and the channel test. SOUND CARDS lists
# QEMU's HD Audio as the board's card in use, SOUND TEST LEFT plays the
# chime on the left side only (the right stays silent in the WAV), SOUND
# WHY finds the way out. Step 875: GOODBYE, its test on the desk and the
# setting kept in ENVARC:. Step 861: LIBSTAT reads LIBS:LIBSTAT.list.
wav=$(mktemp --suffix=.wav)
fresh_disk
extra="-audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0"
input='sound cards
sound test left
sound why
goodbye
goodbye test
goodbye off
goodbye on
libstat
libstat neo-gfx
endcli
'
boot "neo.shell"
input=""
extra=""
read_only_disk
[ "$status" -eq 33 ] || fail "SOUND CARDS: exit status $status, expected 33"
expect "^Sound cards (Settings › Sound › Cards):"
expect "^  1. Built-in (HD Audio, the board's jacks)  \[8086:2668 "
expect "^     Driver: Neo HD Audio (step 146)"
expect "^     Plays: 48 kHz, 16 bits, 2 channels (stereo)"
expect "^     State: IN USE (SOUND TEST)"
expect "^Played Neo's chime on the left side only: A, then E (0.6 s)."
expect "^Why no sound? The checks in order:"
expect "^  2. Neo has a way out to the speakers: OK."
expect "^So: it should work."
expect "^Goodbye screens: on"
expect "^Goodbye screen on the desk for two seconds: Dijana is sad to see you go."
expect "^Saved goodbye=off to ENVARC:"
expect "^Goodbye screens: off."
expect "^Libraries (LIBS:, Settings › Libraries):"
expect "^  neo-rt.library *0.0.1 *12 "
expect "^  neo-gfx.library *0.0.1 *5 "
expect "^  neo-guide.library *0.1.0 *1 "
expect "^  neo-dos.library *0.1.0 *1 "
expect "^  neo-hw.library *0.1.0 *1 "
expect "^  neo-look.library *0.1.0 *2 "
expect "^Today every program carries its own copy ("
expect "^Sharing would save about [1-9][0-9]* KB of code"
expect "^neo-gfx.library 0.0.1 (also as: graphics.library)"
expect "^  Carried by: .*display"
python3 - "$wav" <<'PY' || fail "SOUND TEST LEFT did not play on the left only"
import struct, sys, wave
w = wave.open(sys.argv[1])
d = w.readframes(w.getnframes())
n = len(d) // 4
left = [struct.unpack_from("<h", d, 4 * i)[0] for i in range(n)]
right = [struct.unpack_from("<h", d, 4 * i + 2)[0] for i in range(n)]
assert any(abs(x) > 1000 for x in left), "the left side is silent"
assert all(abs(x) < 50 for x in right), "the right side played too"
PY
rm -f "$wav"
# Steps 852 to 854: the guides of neo-guide.library. WIZARD lists them;
# the sound guide at the Guide me level asks one question at a time,
# refuses an answer that is not a choice, goes back with <, and as a dry
# run (PRETEND) only tells its plan. Ask only what matters asks one
# question of three; Expert takes everything on one line and runs it.
fresh_disk
input='wizard
wizard zvuk pretend

9
2
<
1
no
wizard look level=essential pretend
roots
wizard language level=expert
lang=en kbd=us
wizard level expert
wizard level
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "WIZARD: exit status $status, expected 33"
expect "^Guides (Tools › Guides…):"
expect "^  sound *zvuk *Sound"
expect "^Guide: Sound (Guide me)"
expect "That is not one of the choices; type the word or its number."
expect "^   = studio"
expect "^   = everyday"
expect "^  - The sound profile will be everyday; test sound: no."
expect "^A dry run (PRETEND): nothing was changed."
expect "^Guide: The desk's look (Ask only what matters)"
expect "^  - The look will be roots, effects calm, goodbye screens on."
expect "^Everything on one page (name=value, Enter = defaults):"
expect "^  - The system's language will be en, the keyboard us."
expect "^Doing: SETENV SAVE kbd us"
expect "^Guide done: 2 commands."
expect "^Saved wizlevel=expert to ENVARC:"
expect "^Guide level: Expert"
grep -q "^2\. Efekti\|^2\. Effects" "$log" && fail "Ask only what matters asked about the effects"
# Step 855: a guide as a Neo DOS script and its answers in a file, then
# the same guide with no questions. Step 859: WIZARD ? shows the template,
# a keyword with no value gets neo-dos.library's error, DIR takes #?.
# Step 860: HW lists the devices by class, HW USB one class.
fresh_disk
extra="-device qemu-xhci -device usb-kbd"
input='wizard ?
wizard zvuk level
wizard zvuk pretend script save=dh0:z.answers

2
no
wizard zvuk answers=dh0:z.answers pretend
type dh0:z.answers
dir dh0: #?.answers
hw
hw usb
hw foo
endcli
'
boot "neo.shell"
input=""
extra=""
read_only_disk
[ "$status" -eq 33 ] || fail "WIZARD SCRIPT, HW: exit status $status, expected 33"
expect "^WIZARD: NAME,LEVEL/K,PRETEND=PROBA=TRY/S,ANSWERS=ODGOVORI/K"
expect "^WIZARD: keyword needs a value (LEVEL), error 114"
expect "^As a Neo DOS script (EXECUTE runs it with no questions):"
expect "^  ; WIZARD sound card= profile=studio test=no"
expect "^  SOUND studio"
grep -q "^  SOUND TEST" "$log" && fail "the script runs SOUND TEST though the answer was no"
expect "^Answers saved to dh0:z.answers (3 answers)"
expect "^Answers in advance: 3 from dh0:z.answers"
expect "^2. Sound profile = studio"
expect "^profile=studio"
expect "z.answers"
expect "^This computer's devices (neo-hw.library, Settings › Devices):"
expect "^Network (1):"
expect "^  00:02.0 *8086:10d3  Ethernet"
expect "^  -> LAN: 8086:10d3"
expect "^USB devices (1):"
expect "^  USB port [0-9]* *0627:0001  .*keyboard"
expect "^HW: foo is not a kind of device (HW ? for the template)."
# Step 860: HW WATCH sees a USB keyboard plugged in while it watches.
extra="-device qemu-xhci,id=xhci -monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 3 'hw watch 5\r{sleep 2}{device_add usb-kbd,bus=xhci.0,id=hot}{sleep 6}endcli\r' &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "HW WATCH: exit status $status, expected 33"
expect "^Watching the devices for 5 s"
expect "^  + USB port [0-9]* 0627:0001 .*keyboard.*(USB devices)"
expect "^HW WATCH: 1 changes in 5 s."
# Step 856: what ENV: and neo-hw.library know is not asked (the sound
# card, a look already set), ALL asks anyway. Step 857: a stopped guide
# goes on with WIZARD RESUME; WIZARD UNDO puts the look back. Step 858:
# WIZARD MAKE makes a guide from the lines typed.
fresh_disk
extra="-device intel-hda -device hda-output,audiodev=none0 -audiodev none,id=none0"
input='setenv look ice
wizard look level=essential pretend
wizard look level=essential all
roots
wizard undo
wizard zvuk pretend
2
x
wizard resume
no
wizard make from=history as=moj
wizard
endcli
'
boot "neo.shell"
input=""
extra=""
read_only_disk
[ "$status" -eq 33 ] || fail "WIZARD RESUME, UNDO, MAKE: exit status $status, expected 33"
expect "^(already known) 1. Look = ice"
expect "^Doing: SETENV SAVE look roots"
expect "^WIZARD UNDO puts it back as it was."
expect "^Undoing the guide look"
expect "^Doing: SETENV SAVE look ice"
expect "^Undone: 1 commands."
expect "^(already known) 1. Sound card = HD Audio controller 8086:2668"
expect "^WIZARD RESUME goes on with it, also after a restart."
expect "^Going on with the guide: zvuk pretend"
expect "^2. Sound profile = studio"
expect "^  - The sound profile will be studio; test sound: no."
expect "^Guide made: DH0:guides/moj.guide (1 questions, 1 commands). WIZARD moj runs it."
expect "^  Yours (DH0:guides/):"
expect "^    moj"
# Step 862: LOOK lists the looks from neo-look.library, LOOK roots its
# colours, resident and sounds. Step 863: LOCALE dates, Serbian plurals
# and cases. Step 864: LUX lists the actions and runs one.
input='look
look roots
locale plural 22
locale plural 11
locale cases Dijana
locale catalog save
lux sound
lux desk effects full
lux desk look
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "LOOK, LOCALE, LUX: exit status $status, expected 33"
expect "^Looks (neo-look.library):"
expect "^  srbija *Ja volim Srbiju (I love Serbia) *Dijana (opanci)"
expect "^Roots (roots, number 2)"
expect "^  Colours: wall #3A2616 window #F4E9D2 ink #141414 accent #1E8C3A"
expect "^  Theme sounds: wood"
expect "^22 fajla | 22 фајла | 22 files"
expect "^11 fajlova | 11 фајлова | 11 files"
expect "^  instrumental *s kim, s čim *Dijanom *Дијаном"
expect "^  genitiv *od koga, od čega Dijane"
expect "^save: Sačuvaj | Сачувај | Save"
expect "^  sound *profile *PROFILE/A *Sound profile: everyday, studio"
expect "^LUX desk effects: EFFECTS full"
expect "^Effects: Full"
expect "^LUX desk look: needs (LOOK/A)"
# Step 865: BASIC runs Neo BASIC from neo-basic.library, a DOS command
# inside it too. Step 878: INSTALL GROUPS keeps the choice.
input='basic for i=1 to 3: print i*i;" ";: next: print
basic print len("Dijana"); " "; 7 mod 4: dos "echo iz basica"
basic
install groups small
install groups music,games
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC, INSTALL GROUPS: exit status $status, expected 33"
expect "^1 4 9 $"
expect "^6 3$"
expect "^iz basica$"
expect "^Neo BASIC (neo-basic.library): BASIC <file> runs a program"
expect "^  \\[x\\] basics     Basics  *40 MB  Neo DOS, the desk"
expect "^  \\[x\\] retro      Retro and Arcade  *350 MB"
expect "^Choice: Small, ~390 MB."
expect "^  \\[x\\] music      Music  *700 MB  Hi Fi Sound Box, Wave, Production"
expect "^Choice: My choice, ~1340 MB."
# Step 866: WIZARD CATALOG writes a guide's texts as three catalogs,
# LOCALE CATALOG reads one back.
fresh_disk
input='wizard catalog sound
locale catalog sound.en title
locale catalog sound.sr-Cyrl title
locale catalog sound.sr-Latn ask.profile
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "WIZARD CATALOG: exit status $status, expected 33"
expect "^  DH0:catalogs/sound.sr-Latn.catalog"
expect "^  DH0:catalogs/sound.sr-Cyrl.catalog"
expect "^Catalogs made: 3 ("
expect "^title: Sound"
expect "^title: Звук"
expect "^ask.profile: Profil zvuka"
# Step 625: the network. QEMU's e1000e (Intel 82574L) on its user-mode
# network: link, DHCP gives 10.0.2.15, ARP finds the gateway. Then the
# older e1000 (82540EM). Steps 333, 334, 339 on the way: GFX reads QEMU's
# EDID, GFX MODES lists its modes and the fallbacks, FSCHECK the disk.
extra="-netdev user,id=n0 -device e1000e,netdev=n0"
input='net
net ping
gfx
gfx modes
gfx profile
fscheck
endcli
'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "NET: exit status $status, expected 33"
expect "^LAN: 8086:10d3 Intel 82574L (e1000e) at "
expect "link up, 1000 Mb/s, address 10.0.2.15/24, gateway 10.0.2.2, DNS 10.0.2.3 (DHCP)."
expect "^Gateway 10.0.2.2 is at 52:55:0a:00:02:02 (ARP)."
expect "^Monitor: QEMU Monitor"
expect "^Card: 1234:1111 "
expect "^  1024 x 768 "
expect "^\*  800 x 600 "
expect "^  HDR "
expect "^FSCHECK DH0: "
extra="-netdev user,id=n0 -device e1000,netdev=n0"
input='net
endcli
'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "NET e1000: exit status $status, expected 33"
expect "^LAN: 8086:100e Intel 82540EM (e1000) at .*address 10.0.2.15/24"
# Step 625, part 2: igb (QEMU's 82576), advanced descriptors, the PHY's
# auto-negotiation started again; DHCP and a ping through it.
extra="-netdev user,id=n0 -device igb,netdev=n0"
input='net\rnet ping\rendcli\r'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "NET igb: exit status $status, expected 33"
expect "^LAN: 8086:10c9 Intel 82576 (igb) at .*link up, 1000 Mb/s, address 10.0.2.15/24"
expect "^Reply from 10.0.2.2: under 10 ms."
# Step 595: the sounds of Ја волим Србију: the frula starts on D (1175
# Hz), then the knock and the truba play.
wav=$(mktemp --suffix=.wav)
extra="-audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0"
input='sound frula\rsound kucanje\rsound truba\rendcli\r'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "SOUND FRULA: exit status $status, expected 33"
expect "^Played the frula: D, E, F#, A, F#, E, D (0.95 s)."
expect "^Played a knock on wood, twice (0.25 s)."
expect "^Played the truba: G, then D (0.38 s)."
python3 - "$wav" <<'PY' || fail "SOUND FRULA did not play the frula"
import struct, sys, wave
w = wave.open(sys.argv[1])
d = w.readframes(w.getnframes())
left = [struct.unpack_from("<h", d, 4 * i)[0] for i in range(len(d) // 4)]
loud = [i for i, x in enumerate(left) if abs(x) > 1000]
assert loud, "silence"
rate = w.getframerate()
seg = left[loud[0]:loud[0] + rate // 20]
f = sum(1 for a, b in zip(seg, seg[1:]) if a < 0 <= b) * rate / len(seg)
assert 1100 < f < 1250, ("the frula does not start on D", f)
PY
rm -f "$wav"
# The other boots have no sound card, and say so.
# Step 867: Wave plays a clip handed over by hardware call 40; step 871:
# Ritam 8 makes a beat into it. The kick's boom is low (under 200 Hz).
wav=$(mktemp --suffix=.wav)
extra="-audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0"
input='ritam tempo=120 bars=1 kick=X...X...X...X... play\rendcli\r'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "RITAM PLAY: exit status $status, expected 33"
expect "^Ritam 8: 120 BPM, 1 × 16 steps, voices: 1."
expect "^Wave played: 2000 ms."
python3 - "$wav" <<'PY' || fail "RITAM PLAY did not play the beat"
import struct, sys, wave
w = wave.open(sys.argv[1])
d = w.readframes(w.getnframes())
left = [struct.unpack_from("<h", d, 4 * i)[0] for i in range(len(d) // 4)]
loud = [i for i, x in enumerate(left) if abs(x) > 3000]
assert loud, "silence"
rate = w.getframerate()
seg = left[loud[0]:loud[0] + rate // 5]
f = sum(1 for a, b in zip(seg, seg[1:]) if a < 0 <= b) * rate / len(seg)
assert 30 < f < 200, ("the kick is not low", f)
PY
rm -f "$wav"
# Steps 867, 871, 872 without a sound card: edit, undo, save and open a
# WAV, Kiselina 3, the SAMPLES: pack written to the disk.
fresh_disk
input='ritam tempo=90
talas cut 0 500
talas undo
talas view
kiselina c2 c3 - g1 accent=x... slide=x...
talas normalize
talas save dh0:k.wav
talas open dh0:k.wav
samples make
samples rege-ritam-75
talas play
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "TALAS: exit status $status, expected 33"
expect "^Ritam 8: 90 BPM, 2 × 16 steps, voices: 3."
expect "^Wave ritam8.wav: 5.333 s, 24 kHz mono"
expect "^TALAS: cut.$"
expect "^Wave ritam8.wav: 4.833 s"
expect "^TALAS: one step undone.$"
expect "^  |.*#.*|$"
expect "^Kiselina 3: 4 steps, 125 BPM."
expect "^TALAS: normalised to -0.3 dB.$"
expect "^Saved: dh0:k.wav (23084 bytes)."
expect "^Opened dh0:k.wav: 24 kHz, 16 bits, 1 channels."
expect "^Made 12 sounds in DH0:samples/ (SAMPLES:), plus CREDITS.txt."
expect "^Opened DH0:samples/rege-ritam-75.wav"
expect "^Sound: nothing to play on (SOUND tells why)."

# Step 867, second part: markers and regions kept in the WAV, a live
# preview that changes nothing, SPLIT and BATCH.
fresh_disk
input='ritam bars=2
talas mark drop 1s
talas region verse 0 2000
talas try gain 50 at verse
talas bypass
talas apply
talas save dh0:m.wav
talas open dh0:m.wav
talas cut 0 500
talas marks
talas split dh0:r/
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "TALAS MARK: exit status $status, expected 33"
expect "^TALAS: marker drop at 1000 ms."
expect "^TALAS: region verse 0-2000 ms."
expect "^Preview, nothing changed: gain 50 (0-2000 ms):"
expect "^Bypass: 0-2000 ms"
expect "^Applying to the whole sound: gain 50"
expect "^2 markers and regions (TALAS MARKS)."
expect "^  verse  *region  *0-1500 ms (1500 ms)"
expect "^  drop  *marker  *499 ms"
expect "^  dh0:r/verse.wav (1500 ms)"
expect "^TALAS: regions saved: 1 dh0:r/."
input='samples make
talas batch dh0:samples/*.wav normalize
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "TALAS BATCH: exit status $status, expected 33"
expect "^  \[####################\] 12/12 rege-ritam-75.wav"
expect "^TALAS BATCH: 12 done, 0 skipped, [0-9]* s. The new files are in DH0:samples/talas/"

# Steps 869, 870, 876: a folder as an ISO 9660 + Joliet image, read back
# (format, label, files, SHA-256), and the Voyager homage.
fresh_disk
input='samples make
disc image dh0:samples/ to dh0:s.iso label=Semplovi
disc info dh0:s.iso
disc list dh0:s.iso
disc check dh0:s.iso
voyager
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "DISC: exit status $status, expected 33"
expect "^Image made dh0:s.iso: 13 files, 0 folders, [0-9]* bytes"
expect "^dh0:s.iso: 0.[0-9] MiB, format ISO 9660 (2048)"
expect "^  Label: SEMPLOVI, [0-9]* sectors (0.[0-9] MiB), Joliet"
expect "^  A data disc."
expect "^  rege-ritam-75.wav  *307244 bytes"
expect "^13 entries, [0-9]* bytes in files."
expect "^SHA-256 [0-9a-f]\{64\}  dh0:s.iso"
expect "^About Voyager (Putnik)"
expect "^In memory of Oliver Wagner. With thanks to David Gerber."

# Steps 776, 769, 773: commands from MorphOS, FREEZE by name, neo: links.
input='tee ram:o.txt ver
hash ram:o.txt crc32
pathpart base dh0:m/pesma.wav
newer ram:o.txt boot:README
requeststring "Ime?" var=ime
Vojin
requestchoice "Neo" "Kafa?" "da|ne"
2
quote a "b"
freeze
neo:dos/pathpart ext x.wav
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "MorphOS commands: exit status $status, expected 33"
expect "^TEE: [0-9]* bytes to ram:o.txt."
expect "^CRC32 [0-9a-f]\{8\}  ram:o.txt"
expect "^pesma$"
expect "^ram:o.txt is newer than boot:README."
expect "^ime = Vojin"
expect "^choice = 2 (ne)"
expect '^"a \*"b\*""$'
expect "^No program is frozen."
expect "^The link opens: pathpart ext x.wav"
expect "^wav$"

# Steps 245 to 247: templates, a script with ASK, IF blocks, SKIP and LAB.
fresh_disk
input='cd dh0:
echo ask Da? >sk
echo if warn >>sk
echo echo DA >>sk
echo else >>sk
echo echo NE >>sk
echo endif >>sk
echo skip k >>sk
echo echo X >>sk
echo lab k >>sk
echo type n >>sk
echo if fail >>sk
echo echo PALO >>sk
echo endif >>sk
execute sk
d
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "script blocks: exit status $status, expected 33"
expect "^Da? (y/n)"
expect "^DA$"
expect "^DH0:> skip k"
expect "^n: no such file"
expect "^PALO$"
grep -q "^X$" "$log" && fail "SKIP did not skip"
grep -q "^NE$" "$log" && fail "ELSE ran after a yes"
# Your own assigns, a [a-c] pattern, COPY ?.
input='echo hi >dh0:w/a1
copy ?
assign W: dh0:w/
assign W: ram: add
type W:a1
dir dh0:w/[a-c]#?
assign save
assign W: remove
assign load
type W:a1
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "assigns: exit status $status, expected 33"
expect "^COPY FROM/A,TO/A"
expect "^  W:         dh0:w/ + ram:"
expect "^hi$"
expect "^  w/a1 "
expect "^ASSIGN SAVE: 1 assigns to ENVARC:assigns."
expect "^ASSIGN: W: removed."
expect "^ASSIGN LOAD: 1 assigns from ENVARC:assigns."

# Steps 248, 762, 764: UTF-8 to CP1250 and back, PREFS in other words, FILENOTE.
fresh_disk
input='echo Čačak Šabac >dh0:u.txt
charsetconvert utf8 cp1250 dh0:u.txt dh0:w.txt
charsetconvert auto utf8 dh0:w.txt
filenote dh0:u.txt "moj tekst"
dir dh0:u#?
prefs wallpaper
prefs ease of access
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "CHARSETCONVERT and FILENOTE: exit status $status, expected 33"
expect "^Converted dh0:u.txt UTF-8 -> CP1250 (Windows Latin 2): 12 bytes, 0 signs"
expect "^dh0:w.txt: looks like CP1250"
expect "^Čačak Šabac$"
expect "^    : moj tekst"
expect '^  "wallpaper" (Windows) = deskpic'
expect "^  Picture on the desk: "
expect '^  "ease of access" (Windows 10) = accessibility'

# Step 821: DreamCatcher Notes (the Inbox in Markdown on DH0:), a note
# made a task and done, FIND without Serbian marks and across scripts.
fresh_disk
input='note
note Kupi čašu za Džem
note Позови Ђорђа
note casa
note task 1
note done 1
note find djordja
note list
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "NOTE: exit status $status, expected 33"
expect "^  Empty. NOTE <text> or Win+D anywhere adds a note."
expect "^Note 2 is in the Inbox"
expect "^Now a task 1: Kupi čašu za Džem"
expect "^Done 1: Kupi čašu za Džem"
expect "^  2.     Позови Ђорђа"
expect "^1 found (marks and script ignored)."
expect "^  1. \[x\] Kupi čašu za Džem"
expect "^3 notes, 0 open tasks."

# Steps 789 and 790: the eight Prefs hubs, a deep link, More… in place.
input='prefs hubs\rprefs look/goodbye\rprefs privacy\rprefs privacy more\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "PREFS hubs: exit status $status, expected 33"
expect "^Prefs: eight hubs (PREFS <hub>):"
expect "^  8. Privacy and security  (PREFS privacy; 2 easy, 1 more)"
expect "^  Goodbye screens: "
expect "^  Lock screen and PIN: default  (LOCK PIN <pin>"
expect "^  More… (1 advanced): PREFS privacy MORE"
expect "^  Secure Boot  (SECUREBOOT)"

# Step 363: RESTORE of one file (ONLY) and of one program's settings
# and files (PROGRAM) from a Time Traveller backup; only the preview.
fresh_disk
input='write dh0:a.txt jedan
write dh0:b.txt dva
setenv save talasvol 5
backup dh0:
write dh0:a.txt promenjen
write dh0:b.txt promenjen
setenv save talasvol 7
restore dh0: only a.txt
restore dh0: program talas
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "RESTORE ONLY: exit status $status, expected 33"
expect "^Only: a.txt"
expect "^  changed  a.txt "
expect "^0 new, 1 changed, 0 the same"
expect "^Nothing was written. To bring it back, type the backup's date too: RESTORE DH0:neo-[0-9-]*.timetrip ONLY a.txt DO "
expect "^Only the program: talas"
expect "^  changed  envarc/talasvol "
expect "^0 new, 1 changed, 0 the same"

# Steps 772, 765: PACK a folder into a ZIP, list it, unpack it, the VER
# release line.
fresh_disk
input='pack dh0:t.zip boot:s/
zip list dh0:t.zip
unpack dh0:t.zip to dh0:x/
type dh0:x/startup-sequence
ver
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "ZIP: exit status $status, expected 33"
expect "^PACK: dh0:t.zip 2 files"
expect "^  startup-sequence  *[0-9]* *[0-9]* deflate"
expect "^  startup-sequence  *[0-9]* CRC ok"
expect "^UNPACK: 2 unpacked, 0 not"
expect "^; S:Startup-Sequence"
expect "^Release: new features (every fourth one is a Generalka, fixes only)"

# Steps 250, 770: ROUTE, TZ and the local time, event scripts at start
# and at ENDCLI.
fresh_disk
input='route
tz Europe/Belgrade
date
echo echo Zdravo od starta >dh0:s/on-start
echo echo Laku noc >dh0:s/on-shutdown
echo echo Cuvar krenuo >dh0:s/on-blank
events
events fire blank
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ROUTE, TZ, EVENTS: exit status $status, expected 33"
expect "^default  *10.0.2.2  *lan0"
expect "^Saved tz=Europe/Belgrade to ENVARC:"
expect "^20[0-9-]* [0-9:]* CES*T (local)"
expect "^  start     DH0:s/on-start     has a script"
# Round 74 (step 770): the blank event, as the desk calls it when the saver starts.
expect "^  blank     DH0:s/on-blank     has a script"
expect "^Event blank (DH0:s/on-blank)"
expect "^Cuvar krenuo$"
expect "^Event shutdown (DH0:s/on-shutdown)"
expect "^Laku noc$"
input='endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "event at start: exit status $status, expected 33"
expect "^Event start (DH0:s/on-start)"
expect "^Zdravo od starta$"

# Round 4: step 630 PCL XL, step 364 RESCUE GPT without a GPT disk.
fresh_disk
input='print test to ram:t.pxl xl
rescue gpt check nvme
spas
profile
gfx card
print test to ram:t.pwg ipp
echo CODE=42000 >ram:s.txt
printstatus ram:s.txt
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 4: exit status $status, expected 33"
expect "^PRINT: 1 pages of the test page (A4, one side, 300 dpi, toner normal, 1 cop.) written to ram:t.pxl ([0-9]* bytes of PCL XL)."
expect "^The Installer did nothing: no such disk to install on"
expect "^RESCUE GPT CHECK <disk> | SAVE <disk> VOL:file"
expect "^x86-64 level: v[0-4]; tuned: .* (step 633)."
expect "^Neo has no profile for this card yet"
expect "^PRINT: 1 pages of the test page .* written to ram:t.pwg ([0-9]* bytes of IPP and PWG raster)."
expect "^Printer (PJL): stopped, needs you"
expect "^  Paper jam: open the back or front door"

# Round 4: step 748 KNOW reads Neo's own ZIM, steps 738 and 741 CAMERA.
fresh_disk
input='know boot:tools/neo-znanje.zim
know boot:tools/neo-znanje.zim find kalk
know boot:tools/neo-znanje.zim read Renewal
camera allow snaps
camera
camera deny snaps
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 4 (KNOW, CAMERA): exit status $status, expected 33"
expect "^boot:tools/neo-znanje.zim: ZIM 6.1, [0-9]* entries"
expect "^Main page: Neo: programi i priručnik"
expect "^  Kalkulator"
expect "^== Renewal =="
expect "^Updates the installed Neo from a flash stick"
expect "^No webcam on USB (USB Video Class)."
expect "^May use the camera: snaps"
expect "^snaps may not use the camera any more."

# Round 4: steps 879, 752, 631, 887, 626, 753.
fresh_disk
input='treasury add office
treasury
scan job to ram:j.xml color
scan caps ram:j.xml
fonts boot:README
fonts boot:fonts/Sysfont.otf
fonts boot:fonts/NotoSans-Regular.ttf
sound map ritam 1
wifi
jpeg test
copy prt: ram:test.jpg ram:test.jpg idcard
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 4 (TREASURY, SCAN, FONTS, SOUND MAP, WIFI, COPY PRT:): exit status $status, expected 33"
expect "^Office is on the shelf as Installed."
expect "^  \[Installed\] Office (450 MB)"
expect "^SCAN: an eSCL scan job (300 dpi, colour, JPEG) written to ram:j.xml."
expect "^Scanner: glass, 300-300 dpi, colour, JPEG"
expect "^FONTS: boot:README: not a TrueType or OpenType font"
expect "^boot:fonts/Sysfont.otf: Sysfont"
expect "^boot:fonts/NotoSans-Regular.ttf: Noto Sans Regular"
expect "^  Has every Serbian letter, Latin and Cyrillic."
expect "^  Ritam 8 *───> 1"
expect "^Wi-Fi adapters:"
expect "^Airplane mode: off"
expect "^COPY: ID card, front and back on one page (A4, 1 cop.) written to ram:copy.pcl ([0-9]* bytes of PCL)."

# Round 5: steps 401, 404, 390, 273, 235 (LEVEL, ZEN, TASKS GROUPS, STARTUP).
fresh_disk
input='level set gfx max
level
zen tip
tasks groups
startup add echo zdravo
startup off 1
startup list
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 5 (LEVEL, ZEN, TASKS GROUPS, STARTUP): exit status $status, expected 33"
expect "^This PC's level (docs/REQUIREMENTS):"
expect "^  Graphics *Maximum *(set)"
expect "^The whole PC: Minimum"
expect "^Neo Zen [0-9]*: "
expect "^System (keeps the desk going): [0-9]* tasks"
expect "^Yours: [0-9]* tasks"
expect "^DH0:s/user-startup line added: echo zdravo"
expect "^DH0:s/user-startup line off: echo zdravo"
expect "^    1 echo zdravo off"

# Round 5: steps 403, 255, 585, 417, 261, 840 (the boot menu's Minimum
# profile, CLEAN, the eggs, Neo BASIC's text functions, the motto).
fresh_disk
input='clean
galaksija
plan
samouprava echo odobreno
basic print instr("Djurdjevdan","dj"); val("42")+1; asc("A")
ver
endcli
'
boot "neo.shell neo.level=min"
input=""
[ "$status" -eq 33 ] || fail "round 5 (Minimum profile, CLEAN, eggs, BASIC): exit status $status, expected 33"
expect "^The Minimum profile for this start (boot menu): effects off, every part at Minimum."
expect "^Cleaning (nothing is removed before CLEAN DO):"
expect "^READY"
# The share as eggs.rs has it, so a new round does not need this line.
plan=$(sed -n 's/^const PLAN_PERMILLE: u32 = \([0-9]*\);.*/\1/p' user/neodos/src/eggs.rs)
expect "^Plan: $((plan / 10))\.$((plan % 10))% fulfilled"
expect "^Motion \"echo odobreno\": for 7, against 0. Approved!"
expect "^odobreno"
expect "^54365"
expect "^Retro but future ready."

# Steps 261 and 260: Neo BASIC's PRINT_USING, number formats, DAY$, the
# INSTR operator, and a file through channel #1 (written, read back).
fresh_disk
input='basic print_using "#,###.##", 1234: print cdec$(123456,0,2); fexp$(12345,0,2)
basic print "d:"; day$; " x"; "ana" instr "marijana"
basic open_over #1,"ram:t": print #1,"zdravo": close: open_in #1,"ram:t": input #1,a$: print a$; flen(#1)
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC PRINT_USING, DAY\$, channels: exit status $status, expected 33"
expect "^1,234.00$"
expect "^1,234.561.23E+04$"
expect "^d:[A-Z][a-z]*day x6$"
expect "^zdravo7$"

# Step 260: typed INPUT, FOP_IN, FTEST and CHANNELS.
fresh_disk
input='basic input "ime"; a$: print "zdravo "; a$
Ana
basic open_over #1,"ram:u": print #1,"a": close: c=fop_in("ram:u"): print "c"; c; ftest("ram:nema"): channels
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC INPUT, FOP_IN, CHANNELS: exit status $status, expected 33"
expect "^zdravo Ana$"
expect "^c1-10$"
expect "^#1 in   ram:u  at 0 of 2$"

# Step 258: WHILE/WEND, SELECT ON with clauses and IF ... ELSE in Neo BASIC.
input='basic i=0: while i<3: i=i+1: print i;: wend: print "w": select on 2: = 1: print "s1": = 2: print "s2": end select
basic if 0 then print 0 else print "inace"
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC WHILE, SELECT, ELSE: exit status $status, expected 33"
expect "^123w$"
expect "^s2$"
expect "^inace$"

# Step 258: procedures and a function 8 calls deep (recursion), in Neo DOS.
input='basic print f(8): end: def fn f(n): select on n: = 1: return 1: = remainder: return n*f(n-1): end select: end def
basic x=7: p 2: print "x";x: end: def proc p(x): local y: print "p";x: end def
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC procedures: exit status $status, expected 33"
expect "^40320$"
expect "^p2$"
expect "^x7$"

# Step 258 (B12): long names, Serbian letters too, capitals do not matter.
input='basic brojač=3: površina_kuće=4: alpha=5: a=1: print "n"; BROJAČ*Površina_kuće; alpha; a
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC long names: exit status $status, expected 33"
expect "^n1251$"

# Step 258 (B9, B6): slicing with TO, on both sides of =, and FOR lists.
input='basic g$="Beograd": print g$(1 TO 3); g$(5 TO): g$(1 TO 3)="Zemun-": print g$
basic for i = 1 to 3, 10, 20 to 30 step 5: print i;: next: print
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC slicing, FOR lists: exit status $status, expected 33"
expect "^Beorad$"
expect "^Zemun-grad$"
expect "^12310202530$"

# Step 258 (B3, B13): a parameter by reference, DATA and READ (no % here:
# printf would take it).
input='basic n=4: d n: print "r"; n: end: def proc d(x): x=x*3: end def
basic read a,b$: print "d"; a; b$: data 5, "ok"
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC by reference, DATA: exit status $status, expected 33"
expect "^r12$"
expect "^d5ok$"

# Step 258 (B9, B4) and 260 (B22): arrays, END FOR and EXIT of a FOR, BPUT
# and BGET.
input='basic dim a(3): for i=0 to 3: a(i)=i*i: next: print "a"; a(3); a(2)
basic for k=1 to 3: print k;: end for k: print "f"; k
basic open_over #1,"ram:b": bput #1,78,"eo": close: open_in #1,"ram:b": bget #1,a,b$: print "b"; a; b$
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC arrays, END FOR, BGET: exit status $status, expected 33"
expect "^a94$"
expect "^123f4$"
expect "^b78e$"

# Step 259: HELP right after a BASIC error marks the statement and says
# what went wrong; a WHEN ERROR block with ERNUM and CONTINUE.
input='basic print 1/0
help
basic when error: print "w"; ernum: continue: end when: print 1/0: print "dalje"
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC HELP, WHEN ERROR: exit status $status, expected 33"
expect "HELP tells more"
expect "^  print 1/0$"
expect "^  ^^^^^^^^^$"
expect "^You divide by zero"
expect "^w3$"
expect "^dalje$"

# Step 260: DATA_USE, COPY, WDIR, OPEN_DIR, FTYP, WDEL asking (answered y).
input='basic data_use "ram:d": open_new #1,"a": print #1,"x": close: copy "a" to "b": wdir
basic open_dir #2,"": input #2,a$: print "n"; a$; ftyp(#2): wdel "b"
y
basic print ftest("b"); ftest("a")
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC file care: exit status $status, expected 33"
expect "^ram:d/a$"
expect "^ram:d/b$"
expect "^na255$"
expect "Delete ram:d/b? (Yes, No, All, Quit)"
expect "^-100$"

# Step 258 (B10): short keywords work, BASIC LIST writes them out.
input='basic open_new #1,"ram:p": print #1,"def proc a: loc b: end def": close
basic list ram:p
basic x=2: d x: print "x"; x: end: def proc d(v): v=v+1: end def
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "BASIC short keywords: exit status $status, expected 33"
expect "^DEFine PROCedure a: LOCal b: END DEFine$"
expect "^x3$"

# Step 235: the start times each user-startup line; STARTUP LIST shows it.
fresh_disk
input='startup add echo hej\rendcli\r'
boot "neo.shell"
input='startup list\rendcli\r'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "STARTUP seconds: exit status $status, expected 33"
expect "^hej"
expect "^    1 echo hej (0\.[0-9][0-9] s)"

# Step 845: BENCH APPS gives the speed profile for GIMP, Inkscape and
# Kdenlive; QEMU's 512 MiB and one core make it Light, with Quick view.
fresh_disk
input='bench apps\rbench apps save\rendcli\r'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "BENCH APPS: exit status $status, expected 33"
expect "^This PC: [0-9]* MiB RAM, 1 cores, GPU class [0-9]: profile Light"
expect "^  NeoPhoto (GIMP):  tile cache [0-9]* MiB, undo [0-9]* MiB, 1 threads, OpenCL off, Quick view for large canvases"
expect "^  NeoFilm (Kdenlive): proxy on, 640 px, preview half size"
expect "^Saved: ENVARC:appspeed = light"

# Steps 526, 527, 341, 343 and 344: USB sticks. Stick 0 has an MBR with
# a FAT32 partition (long names, a folder) and an NTFS one; stick 1 is
# exFAT with no table. Neo DOS reads and writes FAT32 and exFAT, reads
# NTFS after MOUNT, and the images are checked afterwards with the
# Linux tools (fsck.fat, fsck.exfat and our own reading of exFAT).
if command -v mkfs.fat >/dev/null && command -v mkfs.exfat >/dev/null && command -v mkntfs >/dev/null \
    && command -v ntfscp >/dev/null && command -v mcopy >/dev/null; then
    sticks=$(mktemp -d)
    truncate -s 64M "$sticks/fat.img"
    mkfs.fat -F 32 -n NEOSTICK "$sticks/fat.img" >/dev/null
    printf 'hello from windows\n' >"$sticks/hello.txt"
    head -c 300000 /dev/urandom >"$sticks/big.bin"
    mcopy -i "$sticks/fat.img" "$sticks/hello.txt" ::/
    mmd -i "$sticks/fat.img" ::/Photos
    mcopy -i "$sticks/fat.img" "$sticks/big.bin" "::/Photos/A long picture name.bin"
    truncate -s 64M "$sticks/ntfs.img"
    mkntfs -F -f -q -L WINDOWS "$sticks/ntfs.img" >/dev/null 2>&1
    ntfscp -f "$sticks/ntfs.img" "$sticks/big.bin" big.bin >/dev/null 2>&1
    ntfscp -f "$sticks/ntfs.img" "$sticks/hello.txt" windows.txt >/dev/null 2>&1
    python3 - "$sticks/two.img" "$sticks/fat.img" "$sticks/ntfs.img" <<'PY'
import struct, sys
out, parts, start, table = sys.argv[1], [(0x0C, sys.argv[2]), (0x07, sys.argv[3])], 2048, b""
data = []
for t, f in parts:
    d = open(f, "rb").read()
    table += struct.pack("<B3sB3sII", 0, b"\xfe\xff\xff", t, b"\xfe\xff\xff", start, len(d) // 512)
    data.append((start, d))
    start += len(d) // 512
mbr = bytearray(512)
mbr[446:446 + len(table)] = table
mbr[510:512] = b"\x55\xaa"
with open(out, "wb") as o:
    o.write(mbr)
    o.truncate(start * 512)
    for s, d in data:
        o.seek(s * 512)
        o.write(d)
PY
    truncate -s 128M "$sticks/ex.img"
    mkfs.exfat -L EXSTICK "$sticks/ex.img" >/dev/null
    extra="-drive file=$sticks/two.img,format=raw,if=none,id=st0 -drive file=$sticks/ex.img,format=raw,if=none,id=st1 -device qemu-xhci -device usb-storage,drive=st0 -device usb-storage,drive=st1"
    # Two boots: typed input waits in a small buffer while a long copy runs.
    input='mount\rdir usb0:\rtype usb0:hello.txt\rwrite usb0:novi-fajl-sa-dugim-imenom.txt zdravo sa Nea\rcopy boot:bin/neodos usb0:programi/neodos.elf\rendcli\r'
    boot "neo.shell"
    [ "$status" -eq 33 ] || fail "USB sticks: exit status $status, expected 33"
    cp "$log" "$sticks/first.log"
    input='copy boot:bin/neodos usb1:neodos.elf\rwrite usb1:zdravo.txt Zdravo sa exFAT-a\rtype usb1:zdravo.txt\rendcli\r'
    boot "neo.shell"
    [ "$status" -eq 33 ] || fail "USB sticks (exFAT): exit status $status, expected 33"
    cat "$log" >>"$sticks/first.log"
    input='mount usb1 usb0 2\rdir usb1:\rcopy usb1:big.bin ram:big.bin\rcrc ram:big.bin\rwrite usb1:x.txt nope\ravail usb0:\rdismount usb0\rmount\rendcli\r'
    boot "neo.shell"
    input=""
    extra=""
    [ "$status" -eq 33 ] || fail "USB sticks (NTFS): exit status $status, expected 33"
    cat "$log" >>"$sticks/first.log"
    # Step 1407: a UAS disk (QEMU usb-uas, USB 3 streams): read, write, USB SPEED.
    truncate -s 64M "$sticks/uas.img"
    mkfs.vfat -n UASDISK "$sticks/uas.img" >/dev/null
    echo "zdravo preko UAS-a" >"$sticks/u.txt"
    mcopy -i "$sticks/uas.img" "$sticks/u.txt" ::U.TXT
    extra="-device qemu-xhci,id=ux -device usb-uas,id=uas,bus=ux.0 -device scsi-hd,bus=uas.0,scsi-id=0,lun=0,drive=ua -drive if=none,id=ua,file=$sticks/uas.img,format=raw"
    input='type usb0:u.txt\rwrite usb0:neo.txt upisano preko UAS-a\rusb\rusb speed\rendcli\r'
    boot "neo.shell"
    input=""
    extra=""
    [ "$status" -eq 33 ] || fail "UAS disk: exit status $status, expected 33"
    expect "over UAS (USB 3 streams)"
    expect "^zdravo preko UAS-a"
    expect "^Wrote 19 bytes to usb0:neo.txt"
    expect "^Disks set up over UAS since start: 1"
    expect "^USB0: QEMU QEMU HARDDISK, [0-9]* MB/s .*UAS with USB 3 streams"
    mtype -i "$sticks/uas.img" ::/neo.txt | grep -q "upisano preko UAS-a" || fail "UAS: the file Neo wrote is not there for Linux"
    cp "$sticks/first.log" "$log"
    expect "USB stick or disk (mass storage, Bulk-Only)"
    expect "stick \"QEMU QEMU HARDDISK\", 262144 blocks of 512 bytes"
    expect "^USB0: mounted (FAT32, partition 1)."
    expect "^USB1: mounted (exFAT, partition 0)."
    expect "^    1    64 MiB  FAT        FAT  -> USB0:"
    expect "^    2    64 MiB  NTFS       NTFS or exFAT"
    expect "^USB1: exFAT on USB stick 1 partition 0, \"EXSTICK\""
    expect "^  Photos/A long picture name.bin   300000 bytes"
    expect "^hello from windows"
    expect "^Wrote 13 bytes to usb0:novi-fajl-sa-dugim-imenom.txt"
    expect "^Copied [0-9]* bytes to usb0:programi/neodos.elf"
    expect "^Copied [0-9]* bytes to usb1:neodos.elf"
    expect "^Zdravo sa exFAT-a"
    expect "^USB1: NTFS on USB0 partition 2, read only"
    expect "^Copied 300000 bytes to ram:big.bin"
    expect "usb1:x.txt: that volume is read only"
    expect "^USB0: available: [0-9]* MiB free to write."
    expect "^USB0: dismounted. You can pull the stick out now."
    expect "^Cache: [0-9]* of [0-9]* pieces of 4 KiB"
    # NTFS: the bytes came across whole (CRC of the first 32 KiB).
    want=$(python3 -c "import zlib,sys; print('%08x' % zlib.crc32(open(sys.argv[1],'rb').read()[:32768]))" "$sticks/big.bin")
    # The files Neo wrote, as Linux sees them.
    dd if="$sticks/two.img" of="$sticks/p1.img" bs=512 skip=2048 count=131072 status=none
    fsck.fat -n "$sticks/p1.img" >"$sticks/fsck.txt" 2>&1 || { cat "$sticks/fsck.txt"; fail "FAT32 written by Neo does not pass fsck.fat"; }
    mtype -i "$sticks/p1.img" ::/novi-fajl-sa-dugim-imenom.txt | grep -q "zdravo sa Nea" || fail "FAT32: the long name file is not there for Linux"
    # BOOT: keeps Neo DOS packed (bin/neodos.z: a length, then raw LZMA).
    tar xf "$bootfs" -O bin/neodos.z | python3 -c 'import sys, lzma; sys.stdout.buffer.write(lzma.decompress(sys.stdin.buffer.read()[4:], lzma.FORMAT_RAW, filters=[{"id": lzma.FILTER_LZMA1, "dict_size": 1 << 23}]))' >"$sticks/ref.elf"
    mtype -i "$sticks/p1.img" ::/programi/neodos.elf >"$sticks/got.elf"
    cmp -s "$sticks/got.elf" "$sticks/ref.elf" || fail "FAT32: neodos.elf differs from the original"
    fsck.exfat -n "$sticks/ex.img" >"$sticks/fsck.txt" 2>&1 || { cat "$sticks/fsck.txt"; fail "exFAT written by Neo does not pass fsck.exfat"; }
    python3 - "$sticks/ex.img" "$sticks/ref.elf" <<'PY' || fail "exFAT: neodos.elf as Linux reads it differs"
import struct, sys
d = open(sys.argv[1], "rb").read()
bps, spc = 1 << d[108], 1 << d[109]
cb = bps * spc
heap, root, fat = struct.unpack_from("<I", d, 88)[0] * bps, struct.unpack_from("<I", d, 96)[0], struct.unpack_from("<I", d, 80)[0] * bps
at = lambda c: heap + (c - 2) * cb
r, c = b"", root
while c < 0xFFFFFFF0:
    r += d[at(c):at(c) + cb]
    c = struct.unpack_from("<I", d, fat + 4 * c)[0]
i, found = 0, {}
while i < len(r) and r[i]:
    if r[i] == 0x85:
        n, st = r[i + 1], r[i + 32:i + 64]
        name = b"".join(r[i + 64 + 32 * k + 2:i + 96 + 32 * k] for k in range(n - 1)).decode("utf-16le")[:st[3]]
        first, ln = struct.unpack_from("<I", st, 20)[0], struct.unpack_from("<Q", st, 24)[0]
        assert st[1] & 2, "not one run"
        found[name] = d[at(first):at(first) + ln]
        i += 32 * (n + 1)
    else:
        i += 32
assert found["neodos.elf"] == open(sys.argv[2], "rb").read(), "neodos.elf"
assert found["zdravo.txt"] == b"Zdravo sa exFAT-a", found["zdravo.txt"]
PY
    expect "^$want ram:big.bin"
    # Hot-plug: a stick plugged in after boot becomes USB0:, DISMOUNT lets
    # it go, and pulling it out gives its memory back.
    cp "$sticks/ex.img" "$sticks/hot.img"
    extra="-drive file=$sticks/hot.img,format=raw,if=none,id=hs -device qemu-xhci,id=xhci -monitor unix:$sock,server,nowait"
    python3 scripts/sendkeys.py "$sock" 3 '{device_add usb-storage,drive=hs,bus=xhci.0,id=hot}{sleep 3}dir usb0:\r{sleep 1}write usb0:vruce.txt stik\r{sleep 1}dismount usb0:\r{sleep 1}{device_del hot}{sleep 2}mount\r{sleep 1}endcli\r' &
    boot "neo.shell"
    extra=""
    [ "$status" -eq 33 ] || fail "USB stick hot-plug: exit status $status, expected 33"
    expect "Plugged in: USB port .*USB stick or disk"
    expect "^Wrote 4 bytes to usb0:vruce.txt"
    expect "^USB0: dismounted. You can pull the stick out now."
    expect "USB stick pulled out."
    # Step 298 and 344: a PC whose NVMe disk holds another system (FAT32
    # and NTFS partitions here): four processors get four I/O queues, DH0:
    # goes to memory, DH1: is the NTFS partition, read only.
    diskdev=""
    # Steps 300, 301 and 303: a second namespace (the exFAT stick's image)
    # is a disk of its own, two NUMA nodes, and IOSTAT counts it all.
    numa="-object memory-backend-ram,id=m0,size=256M -object memory-backend-ram,id=m1,size=256M -numa node,nodeid=0,cpus=0-1,memdev=m0 -numa node,nodeid=1,cpus=2-3,memdev=m1"
    extra="-smp 4 $numa -drive file=$sticks/two.img,format=raw,if=none,id=nv,readonly=on -drive file=$sticks/ex.img,format=raw,if=none,id=nv2,readonly=on -device nvme,id=nvc,serial=neo1 -device nvme-ns,drive=nv,bus=nvc,nsid=1 -device nvme-ns,drive=nv2,bus=nvc,nsid=2"
    input='mount\rcopy dh1:big.bin ram:b\rcrc ram:b\rmount usb0 nvme2 0\rtype usb0:zdravo.txt\riostat batch\riostat\rmem numa\rsyscheck\rdisks speed\rendcli\r'
    boot "neo.shell"
    input=""
    extra=""
    diskdev="-device virtio-blk-pci,drive=d0,disable-modern=on"
    [ "$status" -eq 33 ] || fail "NVMe with another system: exit status $status, expected 33"
    expect "^NVMe: 4 I/O queues (one for each processor, step 298), up to [0-9]* KiB a command."
    expect "^DH1: mounted (NTFS, partition 2 of NVMe, read only)."
    expect "^NVMe (the PC's own disk; DH0: is in memory beside it)"
    expect "^Copied 300000 bytes to ram:b"
    expect "^$want ram:b"
    expect "^NUMA: 2 memory nodes (SRAT); MEM NUMA shows them."
    expect "^NVME2 (NVMe namespace 2, 128 MiB, read only)"
    expect "^USB0: exFAT on NVME2 partition 0, read only"
    expect "^Zdravo sa exFAT-a"
    expect "^NVMe  *[0-9]* *[0-9]* [KM]iB  *[0-9.]* MB/s"
    expect "^NVMe namespace 2: 128 MiB, 512-byte sectors, a disk of its own, read only."
    expect "^IOSTAT BATCH: [0-9]* files of BOOT: ([0-9]* KiB), sizes in 1 call, first 512 bytes of each ([0-9]* bytes) in 1 call: 2 calls instead of [0-9]*."
    expect "^I/O batches (step 299): 2 calls carried [0-9]* requests"
    expect "^SYSCHECK: the system is whole: 75 files on BOOT: match their SHA-256 sums."
    expect "^2 NUMA nodes (ACPI SRAT):"
    expect "^  Node 0: 25[0-9] MiB in [0-9]* ranges*, 2 processors (APIC 0 1)"
    expect "^  Node 1: 25[0-9] MiB in [0-9]* ranges*, 2 processors (APIC 2 3)"
    # Step 1395: DISKS lists the drive, DISKS SPEED reads with one command
    # at a time and with several at once.
    expect "^NVMe 1: QEMU NVMe Ctrl, [0-9]* [MG][iB]*B*, Neo reads it"
    expect "^  One command after another: *[0-9]* MB/s$"
    expect "^  Several commands at once: *[0-9]* MB/s$"
    # Steps 229 to 232 and 673 (11 December 2026): a Windows PC's NVMe
    # disk (GPT: EFI with the Windows Boot Manager and an Ubuntu shim, MSR,
    # NTFS, then 19.8 GiB free): HWCHECK, DRIVERS, PART, INSTALL PLAN (a
    # dry run), DUALBOOT and its Windows script. Nothing is written to it.
    truncate -s 40M "$sticks/esp.img"
    mkfs.fat -F 32 -n EFI "$sticks/esp.img" >/dev/null
    mmd -i "$sticks/esp.img" ::/EFI ::/EFI/Microsoft ::/EFI/Microsoft/Boot ::/EFI/ubuntu
    mcopy -i "$sticks/esp.img" "$sticks/hello.txt" ::/EFI/Microsoft/Boot/bootmgfw.efi
    mcopy -i "$sticks/esp.img" "$sticks/hello.txt" ::/EFI/ubuntu/shimx64.efi
    python3 - "$sticks/win.img" "$sticks/esp.img" "$sticks/ntfs.img" <<'PY'
import struct, sys, uuid, zlib
out, esp, ntfs = sys.argv[1:4]
size, sec = 20 << 30, 512
g = lambda s: uuid.UUID(s).bytes_le
parts = [("C12A7328-F81F-11D2-BA4B-00A0C93EC93B", open(esp, "rb").read()),
         ("E3C9E316-0B5C-4DB8-817D-F92DF00215AE", bytes(16 << 20)),
         ("EBD0A0A2-B9E5-4433-87C0-68B6B72699C7", open(ntfs, "rb").read())]
entries, start, placed = b"", 2048, []
for t, d in parts:
    n = len(d) // sec
    entries += g(t) + uuid.uuid4().bytes_le + struct.pack("<QQQ", start, start + n - 1, 0) + bytes(72)
    placed.append((start, d))
    start += n
entries = entries.ljust(128 * 128, b"\0")
last = size // sec - 1
hdr = bytearray(struct.pack("<8sIIIIQQQQ16sQIII", b"EFI PART", 0x10000, 92, 0, 0, 1, last, 34, last - 33,
                            uuid.uuid4().bytes_le, 2, 128, 128, zlib.crc32(entries)))
struct.pack_into("<I", hdr, 16, zlib.crc32(bytes(hdr)))
mbr = bytearray(512)
mbr[446:462] = struct.pack("<B3sB3sII", 0, b"\0\2\0", 0xEE, b"\xff\xff\xff", 1, 0xFFFFFFFF)
mbr[510:512] = b"\x55\xaa"
with open(out, "wb") as o:
    o.truncate(size)
    o.write(mbr)
    o.seek(sec)
    o.write(bytes(hdr))
    o.seek(2 * sec)
    o.write(entries)
    for s, d in placed:
        o.seek(s * sec)
        o.write(d)
PY
    diskdev=""
    extra="-smp 2 -drive file=$sticks/win.img,format=raw,if=none,id=nv,readonly=on -device nvme,id=nvc,serial=neo1 -device nvme-ns,drive=nv,bus=nvc,nsid=1"
    input='hwcheck\rdrivers save\rpart\rinstall plan\rinstall plan whole\rinstall plan whole nvme\rendcli\r'
    boot "neo.shell"
    [ "$status" -eq 33 ] || fail "Installer plan: exit status $status, expected 33"
    expect "^\[OK\]  00:1f.2  8086:2922  SATA (AHCI): Fortress driver (reads; only the Installer writes)"
    expect "^\[OK\]  00:[0-9a-f.]*  1b36:0010  NVMe disk: Fortress driver"
    expect "^[0-9]* devices: [0-9]* work, 0 need something, 0 not yet."
    expect "^The list is in dh0:neo-hardware.txt"
    expect "^NVMe disk, 20.0 GiB (GPT)"
    expect "^  \[EMW\.*\]"
    expect "^    3     64 MiB  NTFS     Microsoft basic data   Windows (C:)"
    expect "^    -   19.8 GiB  free, from 121 MiB"
    expect "^  1. Make \"Neo\" 19.8 GiB in the free space of disk NVMe from 121 MiB."
    expect "^  2. Copy Neo's boot files to the EFI partition 1 into its own folder"
    expect "^  4. Add Neo to the Windows boot menu (bcdedit; with Secure Boot on"
    expect "^  6. Linux (ubuntu) stays and gets an entry in Neo's menu."
    expect "^INSTALL PLAN WHOLE <disk>: the disk's name is typed to confirm it"
    expect "^  1. Erase everything on disk NVMe (20.0 GiB)"
    expect "^  5. Make a new GPT table, EFI 512 MiB and \"Neo\" 19.4 GiB"
    input='install plan\rinstall do\rinstall do nvme\rinstall check\rdualboot list\rdualboot windows\rdualboot\rdualboot script\rtype ram:install-undo.txt\rendcli\r'
    boot "neo.shell"
    input=""
    extra=""
    diskdev="-device virtio-blk-pci,drive=d0,disable-modern=on"
    [ "$status" -eq 33 ] || fail "DUALBOOT: exit status $status, expected 33"
    # Steps 674 to 683: this disk has no backup GPT at its end, so the
    # kernel refuses to write (and there are no install files and no UEFI
    # with QEMU's -kernel anyway; the whole round trip runs from the ISO
    # under UEFI in test-usb-x86_64.sh).
    expect "^Nothing was written. To have the Installer do this, type the disk's name: INSTALL DO NVMe"
    expect "^The Installer did nothing: the backup GPT at the end of the disk differs from the first"
    expect "^Neo is not installed on this PC's disks"
    expect "^UEFI: not started by UEFI"
    expect "^Neo was not started by UEFI (BIOS, or QEMU's -kernel)"
    expect "^Cannot restart into Windows: no UEFI here"
    expect "^  NVMe partition EFI 1: Windows Boot Manager"
    expect "^  NVMe partition EFI 1: Linux ubuntu"
    expect "^  2. Neo in the Windows boot menu (bcdedit): only with Secure Boot off"
    expect "^The Windows script is in dh0:neo-dual-boot.cmd ([0-9]* bytes)"
    expect "^remove UEFI boot entry \"Neo Boing Platinum OS\""
    rm -rf "$sticks"
else
    echo "USB stick tests skipped: mkfs.fat, mkfs.exfat, mkntfs, ntfscp or mtools missing."
fi

# Steps 150 to 154 (11 December 2026): accessibility. ACCESS keeps the
# settings in ENVARC:access; sticky keys on the PS/2 keyboard: Shift
# pressed and let go alone makes the next letter a capital.
fresh_disk
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 'access sticky on\r{sleep 1}echo {sendkey shift}{sleep 1}x{sendkey shift}{sendkey shift}y\r{sleep 1}access pointer 3\raccess focus on\raccess contrast on\r{sleep 1}access\r{sleep 1}access contrast off\raccess motion off\r{sleep 1}access keys\r{sleep 1}endcli\r' &
boot "neo.shell"
extra=""
read_only_disk
[ "$status" -eq 33 ] || fail "accessibility: exit status $status, expected 33"
expect "^Sticky keys on."
expect "^Xy"
expect "^Saved access=\"pointer=3 sticky focus\" to ENVARC:"
expect "^Look: High contrast"
expect "^  High contrast  *white on black"
expect "^  Pointer size  *3x"
expect "^Look: Neo Silver"
expect "^  Win+Tab  *all windows at a glance"

# Steps 1500 to 1503 (round 98): white on black in every program, checked
# on pictures of four of them (every colour at least 7 to 1 with the page),
# the black pointer, the magnifier and its keys.
extra="-monitor unix:$sock,server,nowait"
shots=$(mktemp -d)
longest=90
python3 scripts/sendkeys.py "$sock" 4 "easier toggle\\r{sleep 1}access\\r{sleep 1}access pointer white\\raccess pointer black\\raccess text 1\\r{sleep 1}tester window\\r{sleep 3}{screendump $shots/tester.ppm}{sleep 1}{sendkey esc}{sleep 1}film\\r{sleep 3}{screendump $shots/film.ppm}{sleep 1}{sendkey esc}{sleep 1}soundbox\\r{sleep 3}{screendump $shots/soundbox.ppm}{sleep 1}{sendkey esc}{sleep 1}quill open Documents/a.md\\r{sleep 3}{screendump $shots/quill.ppm}{sleep 1}{sendkey esc}{sleep 1}zoom 1.5 full\\rzoom lens invert\\rzoom 9\\rzoom off\\r{sendkey meta_l-shift-equal}{sleep 1}{sendkey meta_l-esc}{sleep 1}access contrast light\\r{sleep 1}easier toggle\\r{sleep 1}endcli\\r" &
boot "neo.shell"
extra=""
longest=
[ "$status" -eq 33 ] || fail "contrast in programs: exit status $status, expected 33"
expect "^  High contrast  *white on black"
expect "^Pointer: [123]x, white with a black edge"
expect "^Pointer: [123]x, black with a white edge"
expect "^Zoom: 1.5x, the whole screen, following the pointer."
expect "^Zoom: the lens's colours are turned over."
expect "^Zoom: 1.5x, beside the pointer."
expect "^Not understood; try ON, OFF or 1.5 to 8."
expect "^Zoom: off."
expect "^Easier to read: 1/5"
python3 scripts/contrast-check.py "$shots"/*.ppm || fail "a program is under 7 to 1 in high contrast"
rm -r "$shots"

# Steps 1505 to 1508 (round 102): keys and the mouse for every hand, colours
# for the eye, the readable font, the on-screen keyboard.
fresh_disk
input='access slow 300\raccess bounce 200\raccess mousekeys on\raccess slow off\raccess bounce off\raccess mousekeys off\rkeyrepeat 500 20\rmouse speed 7\rmouse left on\rmouse double 700\rmouse\rmouse reset\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "keys and mouse: exit status $status, expected 33"
expect "^  A key counts after  *300 ms"
expect "^  A second press left out  *200 ms"
expect "^  Mouse from the keypad  *on"
expect "^Saved hands=\"0 0 0 500 20 7 0 1 700 3 0 0\" to ENVARC:"
expect "^Saved hands=\"0 0 0 500 20 5 0 0 500 3 0 0\" to ENVARC:"
input='access colours deutan screen\raccess colours same programs\raccess colours pink\raccess font readable\raccess large on\raccess sticky on\raccess focus on\raccess captions on\raccess reader on\raccess large off\rosk dwell 100\rosk dwell 900\rosk top\rosk\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "colours and the board: exit status $status, expected 33"
expect "^Colours: deutan (green is weaker), the whole screen"
expect "^Colours: deutan (green is weaker), programs only"
expect "^ACCESS COLOURS PROTAN|DEUTAN|TRITAN|GREY \[SCREEN|PROGRAMS\] | OFF"
expect "^Font: Atkinson Hyperlegible"
expect "^Saved access=\"pointer=1 colours=2 readable\" to ENVARC:"
expect "^Saved access=\"p=2 st fo ca s=[0-9]* re t=2 la c=2 rf\" to ENVARC:"
expect "^OSK DWELL 300..5000 | OFF"
expect "^On-screen keyboard: off, at the top, by resting on a key"

# Step 1508: a word begun and finished with the mouse alone, in Neo DOS.
fresh_disk
extra="-monitor unix:$sock,server,nowait"
home="$(printf '{mouse_move -100 -100}%.0s' 1 2 3 4 5 6 7 8 9)"
click="{sleep 1}{mouse_button 1}{sleep 0.1}{mouse_button 0}{sleep 1}"
# To (650, 300), Neo DOS in front; h (388, 458); the first word (146, 354).
python3 scripts/sendkeys.py "$sock" 4 "osk on\\r{sleep 1}$home{mouse_move 100 100}{mouse_move 100 100}{mouse_move 100 100}{mouse_move 100 0}{mouse_move 100 0}{mouse_move 100 0}{mouse_move 50 0}${click}echo {mouse_move -100 100}{mouse_move -100 58}{mouse_move -62 0}${click}{mouse_move -100 -100}{mouse_move -100 -4}{mouse_move -42 0}${click}\\r{sleep 1}endcli\\r" &
boot "neo.shell"
extra=""
[ "$status" -eq 33 ] || fail "on-screen keyboard: exit status $status, expected 33"
expect "^he$"

# Steps 1530 and 1531 (round 103): FLAC with a cue sheet, OGG and Opus in the
# Sound Box, in stereo at their own rates, on HD Audio; what the card got is
# looked at.
fresh_disk
wav=$(mktemp -u).wav
music=$(mktemp -d)
mkdir "$music/Music"
cp user/neo-wave/tests/disc.flac user/neo-wave/tests/tone.ogg user/neo-wave/tests/tone.opus "$music/Music"
tar --format=ustar --owner=0 --group=0 --numeric-owner -rf "$rwdisk" -C "$music" Music
rm -r "$music"
extra="-monitor unix:$sock,server,nowait -audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0"
python3 scripts/sendkeys.py "$sock" 4 "soundbox quality save\\r{sleep 1}soundbox quality full\\r{sleep 1}open dh0:Music/disc.flac\\r{sleep 8}{sendkey esc}{sleep 1}soundbox dh0:music/none.opus\\r{sleep 1}endcli\\r" &
boot "neo.shell"
extra=""
[ "$status" -eq 33 ] || fail "FLAC, OGG and Opus: exit status $status, expected 33"
expect "^Hi Fi Sound Box: [Dd][Hh]0:Music/ (4 tracks)."
expect "^There is no file dh0:music/none.opus"
python3 - "$wav" <<'PY' || fail "FLAC, OGG and Opus did not sound as they should"
import math, struct, sys, wave
w = wave.open(sys.argv[1])
rate, ch = w.getframerate(), w.getnchannels()
b = w.readframes(w.getnframes())
s = struct.unpack("<%dh" % (len(b) // 2), b)
step = rate // 10
def tone(at, side, hz):
    x = y = 0.0
    for i in range(0, step, 2):
        v, a = s[(at + i) * ch + side], 2 * math.pi * hz * i / rate
        x += v * math.cos(a); y += v * math.sin(a)
    return 4 * math.hypot(x, y) / step
found = {}
for at in range(0, len(s) // ch - step, step):
    if max(map(abs, s[at * ch:(at + step) * ch:7])) < 2000:
        continue
    left = max((440, 660, 880, 1320), key=lambda h: tone(at, 0, h))
    right = max((440, 660, 880, 1320), key=lambda h: tone(at, 1, h))
    found[left, right] = found.get((left, right), 0) + 1
print(rate, found)
# Mono FLAC: 440 then 660 on both sides; the other two in stereo, twice.
ok = all(found.get(k, 0) >= n for k, n in (((440, 440), 3), ((660, 660), 2), ((440, 880), 6), ((660, 1320), 10)))
sys.exit(not ok)
PY
rm -f "$wav"

# Steps 738, 740 and 742 (round 104): a pretend webcam (webcam-sim.py over
# usb-redir), looked at by CAMERA TEST and by Snaps without its window; then
# a sheet of paper that lies askew. QEMU without usb-redir skips it.
if qemu-system-x86_64 -device help 2>/dev/null | grep -q '"usb-redir"'; then
    look() { # $@ = the pictures the camera sees
        cam=$(mktemp -u).cam
        python3 scripts/webcam-sim.py "$cam" "$@" >/dev/null 2>&1 &
        simpid=$!
        for i in 1 2 3 4 5 6 7 8 9; do [ -S "$cam" ] && break; sleep 0.3; done
        extra="-device qemu-xhci,id=xhci -chardev socket,id=cam,path=$cam -device usb-redir,chardev=cam,bus=xhci.0"
        boot "neo.shell"
        extra=""
        input=""
        kill "$simpid" 2>/dev/null || true
        rm -f "$cam"
    }
    fresh_disk
    input='camera\rcamera test\rsnaps take\rcamera allow snaps\rsnaps take proba\rsnaps film 2\rsnaps lapse 1 3\rsnaps list\rjpeg dh0:Documents/Snaps/proba.jpg\rprivacy on\rsnaps take\rendcli\r'
    longest=60
    look scripts/webcam/view-1.jpg scripts/webcam/view-2.jpg
    [ "$status" -eq 33 ] || fail "Snaps: exit status $status, expected 33"
    expect "^   320 x 240   MJPEG  30 pictures a second"
    expect "^The camera works and is off again."
    expect "^Snaps may not use the camera yet: CAMERA ALLOW SNAPS."
    expect "^SNAPS: Kept: DH0:Documents/Snaps/proba.jpg"
    expect "^SNAPS: Kept: DH0:Documents/Snaps/film-01.avi ([0-9]* pictures, [12].[0-9] s)"
    expect "^SNAPS: Kept: DH0:Documents/Snaps/lapse-01.avi (3 pictures, 0.2 s)"
    expect "^JPEG dh0:Documents/Snaps/proba.jpg: 320 x 240, "
    expect "^  The whole picture reads"
    expect "^SNAPS .*PRIVACY OFF"
    snaps=$(mktemp -d)
    tar -xf "$rwdisk" -C "$snaps" Documents/Snaps
    python3 - "$snaps/Documents/Snaps" <<'PY' || fail "Snaps: the films are not as they should be"
import struct, sys
for name, least in (("film-01.avi", 10), ("lapse-01.avi", 3)):
    d = open(sys.argv[1] + "/" + name, "rb").read()
    size, frames = struct.unpack("<I", d[4:8])[0], struct.unpack("<I", d[48:52])[0]
    idx = d.index(b"idx1", len(d) - 8 - 16 * frames - 8)
    first = struct.unpack("<II", d[idx + 16:idx + 24])
    print(name, len(d), frames)
    assert d[:4] == b"RIFF" and size == len(d) - 8 and frames >= least
    assert len(d) - idx - 8 == 16 * frames and d[220 + first[0] + 8:][:2] == b"\xff\xd8"
PY
    rm -r "$snaps"
    fresh_disk
    input='camera allow snaps\rsnaps scan list\rjpeg dh0:Documents/Snaps/list.jpg\rmanual snaps\rlearn snaps\rhelp program snaps\rendcli\r'
    look scripts/webcam/sheet.jpg
    longest=30
    [ "$status" -eq 33 ] || fail "Snaps, a sheet: exit status $status, expected 33"
    expect "^The sheet is found. Enter makes it straight and keeps it."
    expect "^SNAPS: Kept: DH0:Documents/Snaps/list.jpg"
    expect "^JPEG dh0:Documents/Snaps/list.jpg: 2[34][0-9] x 1[45][0-9], "
    expect "^Snaps: the camera"
    expect "^Lesson: my first cartoon."
    expect "^Snaps · short help (F1)"
fi

# Step 1578 (round 104): old Serbian texts in YUSCII, DOS and Windows
# letters are found and become UTF-8; a name in an old ZIP.
fresh_disk
old=$(mktemp -d)
mkdir "$old/old"
python3 - "$old/old" <<'PY'
import sys, zipfile
def put(name, data): open(sys.argv[1] + "/" + name, "wb").write(data)
lat = "Dragi Đorđe, šta će žaba u čaši? Živela kuća, Šabac i šećer!\n"
yu = dict(zip("ŽŠĐĆČžšđćč", "@[\\]^`{|}~"))
put("win.txt", lat.encode("cp1250"))
put("dos.txt", lat.encode("cp852"))
put("cir.txt", "Љубав и његова кућа; Ђорђе и жаба.\n".encode("cp1251"))
put("yuscii.txt", "".join(yu.get(c, c) for c in lat).encode())
put("dvaput.txt", "šta će žaba\n".encode().decode("cp1252").encode())
put("dobar.txt", lat.encode())
z = zipfile.ZipFile(sys.argv[1] + "/stari.zip", "w")
z.writestr("xkola za Yaka.txt", b"zdravo")
z.close()
b = open(sys.argv[1] + "/stari.zip", "rb").read()
put("stari.zip", b.replace(b"xkola za Yaka", b"\xe6kola za \xd0aka"))
PY
tar --format=ustar --owner=0 --group=0 --numeric-owner -rf "$rwdisk" -C "$old" old
truncate -s 32M "$rwdisk"
input='zip list dh0:old/stari.zip\rcharset guess dh0:old/dos.txt\rcharset fix all dh0:old/\rtype dh0:old/yuscii.txt\rtype dh0:old/cir.txt\rtype dh0:old/dvaput.txt\rcharset fix dh0:old/dobar.txt\rdir dh0:old\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "CHARSET: exit status $status, expected 33"
expect "^  Škola za đaka.txt "
expect "^  9[0-9] %  CP852 (DOS Latin 2) .*Dragi Đorđe, šta će žaba"
expect "^CHARSET: mended 5, left as they were 0"
expect "^Dragi Đorđe, šta će žaba u čaši? Živela kuća, Šabac i šećer!"
expect "^Љубав и његова кућа; Ђорђе и жаба."
expect "^šta će žaba"
expect "^CHARSET: dh0:old/dobar.txt: it is right already"
rm -r "$old"

# Steps 1667 and 1668 (round 119): documents in other formats, each read by
# a program that sees only the document. The samples are made here.
fresh_disk
old=$(mktemp -d)
mkdir -p "$old/old"
python3 - "$old/old" <<'PY'
import struct, sys
def put(name, data): open(sys.argv[1] + "/" + name, "wb").write(data)
put("a.md", "# Užice\n\nOvo je **jako** pismo.\n".encode())
body = b"none\0page nnn\0\x0fNASLOV\x0f\0\0Ima \x0fjako\x0f.\0\x0e"
put("ql_doc", b"\0\x14vrm1qdf0" + struct.pack(">I", len(body) + 20) + bytes([0, 4, 0, 2, 0, 2]) + body + bytes(8))
put("star.ws", b"Ovo je \x02jako\x02 pis\x1f\x8d\nmo.\r\n.pa\r\nKra\xea \r\n\x1a")
text = b"Ima \x9b1mjako\x9b0m.\n"
put("amiga", b"FORM" + struct.pack(">I", 12 + len(text)) + b"FTXTCHRS" + struct.pack(">I", len(text)) + text)
PY
tar --format=ustar --owner=0 --group=0 --numeric-owner -rf "$rwdisk" -C "$old" old
truncate -s 32M "$rwdisk"
input='convert dh0:old/a.md to rtf\rfilters test dh0:old/a.rtf\rfilters test dh0:old/ql_doc\rfilters test dh0:old/star.ws\rfilters test dh0:old/amiga\rfilters off rtf\rfilters test dh0:old/a.rtf\rfilters on rtf\rbasic print filters$()\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "FILTERS: exit status $status, expected 33"
expect "^dh0:old/a.rtf: RTF, "
expect "^  # Užice"
expect "^  Ovo je \*\*jako\*\* pismo."
expect "^dh0:old/ql_doc: QL Quill, "
expect "^  # NASLOV"
expect "^dh0:old/star.ws: WordStar, "
expect "^dh0:old/amiga: "
expect "^  Ima \*\*jako\*\*."
expect "^FILTERS: RTF off"
expect "^docx+ odt+ .*rtf+"
rm -r "$old"

# Step 1686 (round 120): the fonts' real faces; one of the user's own.
fresh_disk
old=$(mktemp -d)
mkdir -p "$old/Fonts"
cp system/fonts/NeoPressMono-Regular.ttf "$old/Fonts/Moj Font.ttf"
cp system/fonts/NeoPressMono-Bold.ttf "$old/Fonts/MojFont-Bold.ttf"
tar --format=ustar --owner=0 --group=0 --numeric-owner -rf "$rwdisk" -C "$old" Fonts
truncate -s 32M "$rwdisk"
input='fonts list\rfonts check\rfonts system pt sans 11\rfonts system 20\rfonts system off\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "FONTS LIST: exit status $status, expected 33"
expect "^  Neo Press Serif    Regular, Bold, Italic, Bold italic"
expect "^  Noto Sans          Bold italic"
expect "^FONTS: 14 families lack a face"
expect "^  Moj Font           Regular, Bold$"
# Step 1683: the system's letters.
expect "^System: PT Sans 11 (your choice)"
expect "^FONTS SET SYSTEM LOOK .9[.][.]12.$"
expect "^System: Neo 8x16 (your choice)"
rm -r "$old"

# Steps 1684 and 1685 (round 124): the fonts of a look, of each place, the
# names under the icons; a theme file with fonts.
fresh_disk
old=$(mktemp -d)
printf '{ "name": "Proba", "font.system": "PT Sans 11", "font.dos": "Neo Bench" }' > "$old/f.json"
tar --format=ustar --owner=0 --group=0 --numeric-owner -rf "$rwdisk" -C "$old" f.json
truncate -s 32M "$rwdisk"
input='setenv save look workbench\rlook fonts\rfonts set icons pt sans 9\rfonts set dos "Fira Code"\rfonts set documents "Noto Serif"\rfonts set dos comic\rlook fonts\rtheme load dh0:f.json\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "LOOK FONTS: exit status $status, expected 33"
expect "^System: Neo Bench (as the look)"
expect "^Documents: PT Serif (the same in every look)"
expect "^Icons. names: PT Sans 9 (your choice)"
expect "^Neo DOS: Fira Code (your choice)"
expect "^Documents: Noto Serif (your choice)"
expect "^FONTS SET DOS LOOK"
expect "^Theme .Proba.: 3 "
input='icons label\ricons label box lines 3\ricons label lines 7\rfonts text 4\rfonts text 9\rlearn slides\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "ICONS LABEL: exit status $status, expected 33"
expect "^Icons. names: halo, strength 2, lines up to 2"
expect "^Icons. names: box, strength 2, lines up to 3"
expect "^ICONS LABEL HALO|BOX|PLAIN, STRENGTH"
expect "^Saved sysfont=.look 12. to ENVARC:"
expect "^Lesson: first slides"
expect "^  3. Esc goes back"
expect "^FONTS TEXT 1[.][.]8: 1 to 4"
rm -r "$old"

# Round 124 (steps 1679 to 1682, 1690): Quill's slides, navigation, brush
# and "tell Quill" from Neo DOS.
fresh_disk
old=$(mktemp -d)
printf '# Jedan\n\nprvi **red**\n\nNote: tiho\n\n# Dva\n\ndrugi red\n\n# Tri\n\ntreci red\n' > "$old/s.md"
tar --format=ustar --owner=0 --group=0 --numeric-owner -rf "$rwdisk" -C "$old" s.md
truncate -s 32M "$rwdisk"
input='quill show dh0:s.md list\rquill show dh0:s.md pdf to dh0:s.pdf\rquill nav dh0:s.md\rquill nav dh0:s.md move 3 before 1\rquill nav dh0:s.md\rquill nav pages wide 220\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "QUILL SHOW: exit status $status, expected 33"
expect "^  1  Jedan  (100 %, notes: 1)"
expect "^PDF: dh0:s.pdf (pages 3, "
expect "^dh0:s.md: the chapter is in its new place[.]"
expect "^  1  Tri"
expect "^Quill.s navigation: Pages, 220"
input='quill start off\rquill preview off\rquill brush dh0:s.md 1 2\rquill brush dh0:s.md 99 1\rquill do "font 14"\rquill do "margins"\rquill do "two columns"\rquill do "qqqqqq"\rtype dh0:s.md\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "QUILL DO: exit status $status, expected 33"
expect "^Quill.s start screen: off"
expect "^dh0:s.md: paragraphs with the new look: 1"
expect "^dh0:s.md: there is no paragraph 99"
expect "^  size  *Size of the letters"
expect "^  page  *Page: paper, margins"
expect "^  -  *Two columns of text (comes in Neo 1.1)"
expect "^qqqqqq: no command of Quill"
expect "^# treci red"
rm -r "$old"

# Steps 1560 and 1563 (round 104): the suitcase. A stick with a small
# Windows of a pretend person gets the packing script; the habits come from
# the suitcase on DH0: and from the registry file on the stick.
if command -v mkfs.fat >/dev/null && command -v mcopy >/dev/null; then
    fresh_disk
    old=$(mktemp -d)
    mkdir -p "$old/NEO-SUITCASE" "$old/win/Users/Jovan/AppData/Roaming/Microsoft/Windows/Themes" "$old/win/Users/Public"
    cat > "$old/NEO-SUITCASE/suitcase.json" <<'J'
{ "suitcase": "1", "computer": "PROBA", "wheel_flip": "1", "wheel_lines": "4", "double_click": "420",
  "time_format": "h:mm tt", "date_format": "d.M.yyyy.", "keyboards": ["0000081a", "00000409"],
  "accent": "B22222", "pinned": ["Word", "VLC media player", "\u010cita\u010d"], "programs": ["7-Zip"] }
J
    tar --format=ustar --owner=0 --group=0 --numeric-owner -rf "$rwdisk" -C "$old" NEO-SUITCASE
    truncate -s 32M "$rwdisk"
    cp user/neo-suitcase/test/ntuser.dat "$old/win/Users/Jovan/NTUSER.DAT"
    cp scripts/webcam/view-1.jpg "$old/win/Users/Jovan/AppData/Roaming/Microsoft/Windows/Themes/TranscodedWallpaper"
    stick="$old/stick.img"
    truncate -s 40M "$stick"
    mkfs.fat -F 32 -n WINPROBA "$stick" >/dev/null
    mcopy -s -i "$stick" "$old/win/Users" ::/
    input='suitcase unpack pretend\rsuitcase unpack all\rsetenv\rsuitcase undo\rsuitcase unpack only double,picture,letters from usb0\rsuitcase packer\rsetenv kbd\rdeskpic\r\320\264\320\270\321\200 dh0:deskpic/\rendcli\r'
    extra="-drive file=$stick,format=raw,if=none,id=st0 -device qemu-xhci -device usb-storage,drive=st0"
    boot "neo.shell"
    extra=""
    input=""
    [ "$status" -eq 33 ] || fail "SUITCASE: exit status $status, expected 33"
    expect "^\[x\] The wheel's way  *the page follows -> the page follows"
    expect "^\[x\] Pinned programs  *Word, VLC media player, Čitač -> Quill, SoundBox"
    expect "^\[ \] Colour  *#B22222 -> the look "
    expect "^Only a try: nothing was changed."
    expect "^Unpacked: 6. SUITCASE UNDO"
    expect "^Back as it was."
    expect "^\[x\] Double click  *380 ms -> 380 ms"
    expect "^\[x\] Desk picture  *Đerdap.jpg -> the same picture"
    expect "^\[x\] Keyboard  *SR ћир, US -> Serbian Cyrillic"
    expect "^On the stick: USB0:NEO-SUITCASE/"
    expect "^The picture on the desk: fills the desk"
    expect "^= dir dh0:deskpic/"
    expect "^  deskpic/picture.jpg "
    mcopy -i "$stick" ::/NEO-SUITCASE/pack.ps1 "$old/pack.ps1"
    cmp "$old/pack.ps1" system/tools/suitcase/pack.ps1 || fail "the packing script on the stick differs"
    rm -r "$old"
fi

# Round 6 (steps 274, 218, 215, 689, 691, 898, 899, 900, 578, 579, 263,
# 260, 264, 265, 759, 761, 577).

# Steps 274, 218, 215 (round 6): an image mounted as CD0:; >, >>, NIL:
# and | for every command; Clips, the clipboard's history.
fresh_disk
input='samples make
disc image dh0:samples/ to dh0:s.iso label=Semplovi
disc mount dh0:s.iso
dir cd0:
copy cd0:rege-ritam-75.wav to ram:
eject
echo prvi red > ram:a.txt
ver >> ram:a.txt
type ram:a.txt
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "CD0: exit status $status, expected 33"
expect '^CD0: is "SEMPLOVI" (dh0:s.iso)'
expect "^  rege-ritam-75.wav  *307244 bytes"
expect "^cd0:rege-ritam-75.wav copied to ram:rege-ritam-75.wav (307244 bytes)"
expect "^CD0: ejected (dh0:s.iso)."
expect "^prvi red$"
expect "^Neo DOS 0"
input='ver > nil:
dir dh0:samples/ | grep rege
dir dh0:samples/ | sort | head 2
clip prvi
clip drugi
clips
clips 2
clips pin 1
clip
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "pipes and Clips: exit status $status, expected 33"
expect "^  samples/rege-ritam-75.wav"
expect "^   1  drugi "
expect "^   2  prvi "
expect "^Clip 2 is in the clipboard again"
expect "^Clipboard (4 bytes):"


# Step 689: USB sound. QEMU's usb-audio (UAC 1, full speed, 48 kHz
# stereo) on the xHCI controller, written to a WAV file: SOUND names it,
# SOUND TEST and SOUND TEST LEFT play through it.
wav=$(mktemp -u).wav
# Only where this QEMU has the usb-audio device.
if qemu-system-x86_64 -device help 2>/dev/null | grep -q '"usb-audio"'; then
extra="-device qemu-xhci,id=xhci -device usb-audio,audiodev=snd0,bus=xhci.0 -audiodev wav,id=snd0,path=$wav"
input='usb
sound
sound test
sound test left
endcli
'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "USB sound: exit status $status, expected 33"
expect "USB sound ready: UAC 1, 2 channels, 16 bits, 48000 Hz, every 1000 us"
expect "^Sound: USB card on port [0-9.]* (46f4:0002), UAC 1, 2 channels, 16 bits, 48000 Hz"
expect "^Played Neo's chime: A, then E (0.6 s). (USB sound)"
size=$(stat -c %s "$wav" 2>/dev/null || echo 0)
echo "USB sound WAV: $size bytes"
python3 - "$wav" <<'PY' || fail "USB sound: the WAV file holds no chime"
import sys, wave, struct
w = wave.open(sys.argv[1])
data = w.readframes(w.getnframes())
s = struct.unpack("<%dh" % (len(data) // 2), data)
loud = sum(1 for v in s if abs(v) > 1000)
print("frames", w.getnframes(), "loud samples", loud)
sys.exit(0 if loud > 10000 else 1)
PY
rm -f "$wav"
fi


# Step 691, second part: TESTER GO (task by task, a key and a comment),
# notes, and the results as TXT and MD.
fresh_disk
input='tester go
p
radi lepo
n

k
tester note 3 nisam stigao
endcli
'
boot "neo.shell"
input=""
# The results file is read from the disk: the whole Word list makes it
# 100 KB, longer to type than the boot's time.
tar -xOf "$diskfile" tester-results.txt > "$log.txt" 2>/dev/null
cat "$log.txt" >> "$log"
read_only_disk
[ "$status" -eq 33 ] || fail "TESTER GO: exit status $status, expected 33"
expect "^Task 1/[0-9]*  \[-\]"
expect "^Note for 1: radi lepo"
expect "^Task 2: Failed"
expect "^Written to DH0:tester-results.txt"
expect "^Written to DH0:tester-results.md"
expect "^Note for 3: nisam stigao"
expect "^1. \[Passed\] "
expect "^   Note: radi lepo"
expect "^Total: 1 passed, 1 failed, 0 skipped"


# Step 898: Win+Shift+P takes a picture of the screen as BMP where GRAB TO
# says (the first of USB0:, DH0:, TEMP: by itself); GRAB TO keeps it.
fresh_disk
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 4 '{sleep 3}{sendkey meta_l-shift-p}{sleep 3}grab to temp\r{sleep 1}grab bmp\r{sleep 2}dir dh0:t/\r{sleep 1}endcli\r' &
boot "neo.shell"
extra=""
read_only_disk
[ "$status" -eq 33 ] || fail "grab key: exit status $status, expected 33"
expect "Screen grab key: picture (DH0:t/, number 1)."
expect "^Screen pictures go to TEMP:."
expect "^The screen is in TEMP:grab-002.bmp"
expect "t/grab-001.bmp  *[0-9]* bytes"

# Steps 899 and 900: Dijana's welcome (GOODBYE TEST WELCOME, and at the
# start), the log off screen and LOGOFF (the lock comes after it).
fresh_disk
input='goodbye test welcome
goodbye test logoff
logoff

lock state
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "LOGOFF: exit status $status, expected 33"
expect "^Dijana's welcome on the desk for two seconds."
expect "^The log off screen on the desk for two seconds."
expect "^Logged off. Programs and files stay"

# Step 578: CALENDAR (Serbian holidays, the Orthodox Easter, the zoom),
# step 579: ENERGY (no counter in QEMU), step 263: DIM and MAT in Neo BASIC.
fresh_disk
input='calendar 2026-04
praznici 2029
kalendar year 2027
energy
energija cena 9,5
basic DIM A(3) : A(2) = 5 : MAT PRINT A
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "CALENDAR: exit status $status, expected 33"
expect "^April 2026"
expect "^  \* 10. Good Friday (Orthodox)"
expect "^  \* 12. Easter (Orthodox)"
expect "^  \* 13. Easter Monday (Orthodox)"
expect "^Working days: 20"
expect "^  2029-11-12 Monday      Armistice Day (World War I) (day off: the holiday fell on a Sunday)"
expect "^  May        19 working  1\*  2\*  3\*  4\*$"
expect "^ENERGY: no energy counter: "
expect "^Saved energyprice=9,5 to ENVARC:"
expect "^0 0 5 0"

# Steps 260, 264, 265: Neo BASIC channels (OPEN_NEW, PRINT #, CLOSE), BEEP
# with no sound card, RENUM with the jumps changed.
fresh_disk
input='basic OPEN_NEW #1, "DH0:p.bas" : PRINT #1; "20 GOTO 40" : PRINT #1; "40 PRINT 7" : CLOSE #1
basic renum dh0:p.bas 100 5
type dh0:p.bas
basic dh0:p.bas
basic BEEP 50, 440 : PRINT "bip"
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "BASIC RENUM: exit status $status, expected 33"
expect "^Renumbered: dh0:p.bas (2 lines, 100 5; the old one is dh0:p.bas.old)"
expect "^100 GOTO 105"
expect "^105 PRINT 7"
expect "^7$"
expect "^bip"

# Steps 759 (SPELL), 761 (SHEET, CSV with formulas), 577 (OFFLINE).
fresh_disk
input='basic OPEN_NEW #1, "DH0:t.txt" : PRINT #1; "Neznam zasto, ali" : PRINT #1; "teh podpis je tu." : CLOSE #1
spell dh0:t.txt fix
type dh0:t.txt
endcli
'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "SPELL: exit status $status, expected 33"
expect "^  line 1: Neznam → ne znam"
expect "^  line 2: podpis → potpis"
expect "^Spelling: mistakes 4"
expect "^Fixed: dh0:t.txt"
expect "^Ne znam zašto, ali"
expect "^the potpis je tu."
input='basic OPEN_NEW #1, "DH0:r.csv" : PRINT #1; "Stavka;Cena;Kom" : PRINT #1; "Hleb;65,50;2" : PRINT #1; "Mleko;139;1" : CLOSE #1
basic OPEN #1, "DH0:r.csv" FOR APPEND : PRINT #1; "Ukupno;=B2*C2+B3*C3;=SUM(C2:C3)" : CLOSE #1
sheet dh0:r.csv
endcli
'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "SHEET: exit status $status, expected 33"
expect "^     A      B     C"
expect "^  2  Hleb   65,50   2"
expect "^  4  Ukupno   270   3"
input='offline 0-0
offline on
ntp
ping
offline off
offline
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "OFFLINE: exit status $status, expected 33"
expect "^Saved offline=on to ENVARC:"
expect "^Offline day: the network rests"
expect "^Saved offline=off to ENVARC:"
expect "^Offline day: off now"

# Steps 919 to 923 and 991 to 998, the TZ clock fix: the speed budget,
# undo and redo, one search, what now, the Quick panel, settings in
# place, three pages, the Clock and Meter faces, fewer animations, Starke.
fresh_disk
input='speed budget
write dh0:u1.txt hello
rename dh0:u1.txt dh0:u2.txt
undo
type dh0:u1.txt
redo
delete dh0:u2.txt
undo
type dh0:u2.txt
undo list
endcli
'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "SPEED/UNDO: exit status $status, expected 33"
expect "^Start speed (step 919):"
expect "^  the desk and Neo DOS *[0-9]* ms  within 5000 ms"
expect "^  Quill opens 300 pages *[0-9]* ms  within 1000 ms"
expect "^Speed budget: all within the limits."
expect "^UNDO renaming back: dh0:u1.txt dh0:u2.txt"
expect "^Renamed dh0:u2.txt to dh0:u1.txt"
expect "^REDO renaming again: dh0:u1.txt dh0:u2.txt"
expect "^UNDO back from the Bin: u2.txt"
expect "^Restored DH0:u2.txt"
expect "^   1. renamed dh0:u1.txt dh0:u2.txt"
input='setenv save fx one
setenv save fx two
undo
getenv fx
find all sound
find all pristupacnost
type dh0:nema.txt
whatnow
whatnow list
endcli
'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "UNDO SETENV/FIND ALL/WHATNOW: exit status $status, expected 33"
expect "^UNDO the setting as it was: fx one"
expect "^one$"
expect "^Do it:"
expect "^  sound"
expect "found for \"sound\" (on this computer only"
expect "found for \"pristupacnost\""
expect "^What now? That file is not there."
expect "^  \[ Look for it \]  WHATNOW DO"
expect "^  full      The disk is full."
input='quick
quick dnd on
notify hello
quick dnd off
prefs here Gramophone
desk pages 3
deskpage 3
clock digital
meter gauges on
effects
effects more
tz Europe/Belgrade
setenv save look starke
endcli
'
boot "neo.shell"
input=""
read_only_disk
[ "$status" -eq 33 ] || fail "QUICK/PAGES/FACES/STARKE: exit status $status, expected 33"
expect "^Quick panel (Win+A):"
expect "^  Do not disturb    off"
expect "^Do not disturb: the notification keeps quiet."
expect "^Settings for Gramophone:"
expect "^The desk, page: Play (3/3)."
expect "^The Clock tile: a flip counter"
expect "^Meter, the processor as a dial: on"
expect "^Effects: Calm, animations: fewer (up to 150 ms)"
expect "^Effects: Calm, animations: more"
expect "^Look: Starke"

# Round 15: steps 1230, 1338, 1314, 1211, 1201 (the short help, Convert
# to..., the privacy switch, three looks, the next step after an error).
fresh_disk
input='help short
convert notes.txt
privacy on
grab
privacy off
look pick
type nothere.txt
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 15 (HELP SHORT, CONVERT, PRIVACY, LOOK PICK): exit status $status, expected 33"
expect "^To start with (HELP FULL: all):"
expect "^  CONVERT notes.txt TO CYR  Cyrillic"
expect "^grab is off by the privacy switch: PRIVACY OFF brings it back."
expect "^  2. Classic      Workbench"
expect "^What now? WHATNOW says the next step."

# Round 16: steps 1173, 1176, 1204, 1338, 1319 (the Enforcer's line,
# FINDHIT on the known hit, the five cards, Markdown to HTML, the
# strings in both languages).
fresh_disk
input='enforcer on small
lawbreaker
findhit
tour cards
cd dh0:
echo Tekst sa *kurzivom* > u.md
convert u.md to html
type u.html
localecheck
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 16 (ENFORCER, FINDHIT, TOUR CARDS, CONVERT HTML, LOCALECHECK): exit status $status, expected 33"
expect "^Enforcer hit: [0-9:]* crash #0000000E"
expect "^  where 0x[0-9a-f]*: code +0x"
expect "^5/5  Your look"
expect "^<p>Tekst sa <em>kurzivom</em></p>"
expect "^  Nothing is missing."

# Round 17: View › Screen picture › Take a picture now (the owner, 24
# December 2026): one click as Win+Shift+P, taken after the menu closes.
fresh_disk
extra="-monitor unix:$sock,server,nowait"
click='{sleep 0.2}{mouse_button 1}{sleep 0.2}{mouse_button 0}{sleep 0.5}'
# (Step 1375: View › Screen opens to the side, the picture its first row.)
python3 scripts/sendkeys.py "$sock" 7 "{mouse_move -250 -292}$click{sleep 0.5}{mouse_move 0 189}$click{sleep 0.5}{mouse_move 450 0}$click{sleep 2}{mouse_move 167 343}$click{sleep 1}endcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "round 17 (menu picture): exit status $status, expected 33"
expect "Screen grab key: picture (DH0:t/, number 1)."
# Step 992: the gear tab of Neo DOS's window, its settings in place.
expect "^Settings for Neo DOS:"
# Steps 1303 and 1310: each program's drawer, the glance screen.
fresh_disk
input='echo a > dh0:progdata/quill/recent.txt
echo bb > dh0:progdata/talas/marks
progdata
progdata export quill
progdata remove quill
undo
progdata remove quill
progdata
saver glance
questions
do check the network
uradi napisi pismo
do find nothing-here
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 17 (PROGDATA, SAVER GLANCE): exit status $status, expected 33"
expect "^  quill              1 files       1 KB"
expect "^Exported 1 files to DH0:progdata-quill/"
# Step 1417: no question; to the Bin at once, UNDO brings it back.
expect "^Moved 1 files (1 KB) from PROGDATA:quill/ to the Bin."
expect "^UNDO back from the Bin: progdata/quill/recent.txt"
expect "^  PROGDATA REMOVE      replaced"
# Step 1416: DO opens the program for the words.
expect "^Opening Network (NET)"
expect "^> QUILL LETTER letter.md"
expect "^> FIND ALL nothing-here"
expect "^Screen saver: glance"
# Step 1418: a document left open by a crash comes up at the next start.
fresh_disk
input='echo QUILL DH0:pismo.md 3 > DH0:system/session.list\rendcli\r'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "step 1418 (session list): exit status $status, expected 33"
input='session\rsession forget\rsession\rmenus learn off\rmenus\rmenus reset\rwindow snap left\rwindow snap back\rwindow layout four\rwindow\rwindows all\rwindows all off\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "step 1418 (SESSION): exit status $status, expected 33"
expect "^Left open last time: 1 documents."
expect "^  DH0:pismo.md (cursor at byte 3)"
expect "^The session list is cleared, entries: 1"
expect "^The session is empty"
# Step 1414: menus that learn, off and back to the usual order.
expect "^The menus learn: no (usual order)."
expect "^The menus forgot what you used"
# Step 1420: Snap and layouts from Neo DOS (Win+arrows do the same).
expect "^Window: the left half"
expect "^Window: back where it was"
expect "^Window: four quarters"
expect "^WINDOW LAYOUT TWO|THREE|BIG|FOUR"
# Step 1421: every window at a glance (Win+Tab), from Neo DOS.
expect "^Window: all windows at a glance"
expect "^Window: the view is closed"
# Round 18: Quill without saving (1232), the front row (1203), FX TEST
# (1261).
fresh_disk
input='quill write Šoping lista
quill write - hleb
quill title Kupovina
quill last
pin desk keyboard
lux desk
unpin desk all
fx test
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 18 (QUILL WRITE, PIN, FX TEST): exit status $status, expected 33"
expect "^Kept in DH0:Documents/soping-lista.md (2 lines)"
expect "^New title, the file is now DH0:Documents/kupovina.md"
expect "^  - hleb"
expect "^keyboard is now in front for desk"
expect "^The first three actions in front again for desk"
expect "FX TEST [0-9]*x[0-9]*: off [0-9]* ms calm [0-9]* ms full [0-9]* ms per frame"
# Round 19: one switch for simple (1118), Serbian titles (1096), trying a
# driver (1270), SATA NCQ and MOUNT RESCAN (1265), with a SATA disk.
fresh_disk
satafile=$(mktemp)
truncate -s 64M "$satafile"
extra="-drive file=$satafile,if=none,id=s0,format=raw -device ide-hd,drive=s0,bus=ide.0"
input='simple on
help
simple off
simple quill on
video title slava Srećna slava
type DH0:Videos/titles/slava-srecna-slava.ass
drivers try 8086:2922 native
drivers back 8086:2922
mount rescan
endcli
'
boot "neo.shell"
input=""
extra=""
rm -f "$satafile"
[ "$status" -eq 33 ] || fail "round 19 (SIMPLE, VIDEO TITLE, DRIVERS TRY, MOUNT RESCAN): exit status $status, expected 33"
expect "^Simple: on"
expect "^  FIXIT            fix my computer"
expect "^Simple: off"
expect "^Simple for quill: on"
expect "^Title: DH0:Videos/titles/slava-srecna-slava.ass"
expect "^Dialogue: 0,0:00:00.00,0:00:05.00,Neo,{.fad(400,400)}Srećna slava"
expect "^8086:2922: chosen: native"
expect "^SATA0 \"QEMU HARDDISK\" on port 0, 64 MiB, NCQ, 32 deep, read only"
expect "^8086:2922: back to native"
expect "^SATA ports looked at again: 0 new disk(s), 0 pulled out."
# Round 20: the small month (1348), timer and stopwatch (996), the
# Windows layout (1357).
fresh_disk
input='cal slava 19.12 Sveti Nikola
cal 2026-12
cal 2027
timer 0:02
stopwatch
stopwatch stop
layout windows
layout classic
waitfor RAM:nothing TIMEOUT=4
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 20 (CAL, TIMER, STOPWATCH, LAYOUT): exit status $status, expected 33"
expect "^Slava: 19.12. Sveti Nikola"
expect "^51  14 15 16 17 18 19S20"
expect "^January 2027                 February 2027                March 2027"
expect "^Timer: 0:02."
expect "^The stopwatch runs."
expect "^Stopwatch: 0:0"
expect "^Layout: Windows"
expect "^Layout: Classic Neo"
expect "TIMER 2 s: Tajmer / Timer"
# Round 21: coming over from Windows (1353) from a stick with a Windows
# Users/ folder (FAT32 here, NTFS on a real PC), the guides "windows" and
# "title" (1353, 1094), the Bright Pane look (1358).
if command -v mkfs.fat >/dev/null && command -v mmd >/dev/null && command -v mcopy >/dev/null; then
    win=$(mktemp -d)
    truncate -s 64M "$win/w.img"
    mkfs.fat -F 32 -n WINFAT "$win/w.img" >/dev/null
    printf 'Pera \350ita\n' >"$win/old.txt"
    printf 'zdravo\n' >"$win/note.txt"
    printf '{"roots":{"bookmark_bar":{"children":[{"name":"RTS","type":"url","url":"https://www.rts.rs/"}]}}}' >"$win/bm.json"
    c="::/Users/Vojin/AppData/Local/Google/Chrome/User Data/Default"
    mmd -i "$win/w.img" ::/Users ::/Users/Vojin ::/Users/Public ::/Users/Vojin/Documents ::/Users/Vojin/Documents/Posao \
        ::/Users/Vojin/Pictures ::/Users/Vojin/AppData ::/Users/Vojin/AppData/Local ::/Users/Vojin/AppData/Local/Google \
        ::/Users/Vojin/AppData/Local/Google/Chrome "::/Users/Vojin/AppData/Local/Google/Chrome/User Data" "$c" \
        "::/Program Files" "::/Program Files/Mozilla Firefox" "::/Program Files (x86)" "::/Program Files (x86)/7-Zip"
    mcopy -i "$win/w.img" "$win/note.txt" ::/Users/Vojin/Documents/beleska.txt
    mcopy -i "$win/w.img" "$win/old.txt" ::/Users/Vojin/Documents/Posao/stari.txt
    mcopy -i "$win/w.img" "$win/note.txt" ::/Users/Vojin/Pictures/slika.jpg
    mcopy -i "$win/w.img" "$win/bm.json" "$c/Bookmarks"
    python3 -c "import sys; sys.stdout.buffer.write(bytes(40000) + '0000081a'.encode('utf-16-le') + bytes(20000) + '00000C1A'.encode('utf-16-le') + bytes(9000))" >"$win/NTUSER.DAT"
    mcopy -i "$win/w.img" "$win/NTUSER.DAT" ::/Users/Vojin/NTUSER.DAT
    fresh_disk
    extra="-drive file=$win/w.img,format=raw,if=none,id=st0 -device qemu-xhci -device usb-storage,drive=st0"
    input='mount
comeover windows pretend
comeover windows
type DH0:work/windows/Documents/Posao/stari.txt
comeover windows
wizard
write dh0:t.answers kind=slava
wizard title answers=dh0:t.answers
setenv save look bright
keymap from windows
bright dark on
endcli
'
    boot "neo.shell"
    input=""
    extra=""
    rm -rf "$win"
    [ "$status" -eq 33 ] || fail "rounds 21 and 22 (COMEOVER WINDOWS, guides, Bright Pane, KEYMAP FROM WINDOWS): exit status $status, expected 33"
    expect "^Coming over from Windows: USB0:Users/Vojin/ -> DH0:work/windows/ (PRETEND, nothing changes)"
    expect "^In all 3 files. To bring them: COMEOVER WINDOWS"
    expect "^  Documents        2 copied, 0 already there, 0 failed"
    expect "^Bookmarks imported: 1 (0 already there)."
    expect "^Done: 3 copied, 0 already there, 1 turned into UTF-8. Report: DH0:work/windows/comeover.txt"
    expect "^Pera čita"
    expect "^Done: 0 copied, 3 already there, 0 turned into UTF-8."
    expect "^  windows    prelazak     Coming over from Windows"
    expect "^Doing: VIDEO TITLE slava"
    expect "^Look: Bright Pane"
    expect "^  0000081a Serbian Latin -> Neo sr"
    expect "^  00000c1a Serbian Cyrillic -> Neo cyr"
    expect "^Alt+Shift switches the layout as in Windows; Win+Space stays the search."
    expect "^Programs on this Windows and the Neo program for each:"
    expect "^  Mozilla Firefox    -> Voyager (Putnik) (try: VOYAGER)"
    expect "^  7-Zip              -> Cabinet › Pack into ZIP, ZIP (try: ZIP)"
    expect "^Bright Pane, dark panels."
fi

# Round 24: Neo BOOPSI (1327) and OPENLIBRARY (1328), first parts: the
# bus timetable from docs/NEO-BOOPSI.md section 6.
input='ui new group
ui new group in 0
ui set 1 horiz 1
ui new text in 1 Sat
ui new slider in 1
ui set 3 max 23
ui new text in 0
ui notify 3 value 4 value
ui new button in 0 Sada
ui notify 5 pressed =1 3 value 12
ui set 3 value 99
ui get 4 value
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 24 (UI): exit status $status, expected 33"
expect "^Object 5: button"
expect "^#4 value = 23"
input='classes
openlibrary intuition.library 0.1
openlibrary neo-zip 2.0
libstat
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 24 (CLASSES, OPENLIBRARY): exit status $status, expected 33"
expect "^  slider       propgclass"
expect "^neo-ui.library 0.1.0 opened (also as: intuition.library)"
expect "^OPENLIBRARY: neo-zip.library 0.1.0 is older than the asked 2.0"
expect "^  Opened: neo-ui.library 0.1.0"
input='ui new group
ui new slider in 0
ui new button in 0 Sada
ui key tab
ui key right
basic PRINT GETATTR(1, "value")
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 25 (UI KEY, Neo BASIC GETATTR): exit status $status, expected 33"
expect "^Focus: #1 slider value=1"
input='ui new list
ui text 0 Zemun|Čukarica|Banovo brdo|Ćirilica
ui sort 0
ui new colorpicker
ui colour 1 kilim 1
version intuition.library
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 26 (UI SORT, UI COLOUR, VERSION of a library): exit status $status, expected 33"
expect "^#0 (4 rows): Banovo brdo|Čukarica|Ćirilica|Zemun"
expect "^#1 colour #A3201C (H 2 S 82 V 63)"
expect "^neo-ui.library 0.1.0 (also as: intuition.library)"
input='about neodos
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 27 (ABOUT): exit status $status, expected 33"
expect "^|Neo DOS · About"
expect "^|Licence: GNU GPL v3 or later."
input='sound out front
sound out hdmi
gramophone skin hifi
soundbox skin look
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 28 (SOUND OUT): exit status $status, expected 33"
expect "^Sound output: Headphones (the front jack)"
# HDMI sound is off for now (owner, 2026-12-27): line out is the default.
expect "^HDMI sound is off for now, until the graphics driver is done"
expect "^Hi Fi Sound Box: Hi-Fi line"
expect "^Hi Fi Sound Box: Follows the look (Roots the turntable, the rest Hi-Fi)"
# Round 29 (617 to 619, the base for windows): UI WINDOW with no objects
# says so (a real window waits for clicks, so the window itself is checked
# on screenshots); "U redu" stays a button's text.
input='ui clear
ui window
ui new button U redu
ui list
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 29 (UI WINDOW): exit status $status, expected 33"
expect "^No objects: UI NEW <class> first."
expect '^#0 button "U redu"'
# Round 30 (Quill's window, help, manual, lesson): the window is checked on
# screenshots; the lesson checks the practice file, the manual and help pages.
input='learn quill
learn quill check
echo # Moj dan > RAM:vezba.md
learn quill check
manual quill
help quill
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 30 (Quill): exit status $status, expected 33"
expect "^Lesson: Quill in five minutes"
expect "^Not yet; here it is again:"
expect "^Well done, that's it."
expect "^Quill · manual"
expect "Ctrl+U, Ctrl+R, Ctrl+F, Ctrl+G  undo, redo, find, next"
expect "^Quill · short help (F1)"
# Round 31 (the Room 798, BENCH 25D 1394 stage 1): the Room's window is
# checked on screenshots; BENCH 25D, its saved result and the Room's pages.
input='bench 25d save
bench 25d
manual room
help room
room draw
film level guided
film engine
video title vhs cir Ljubav
film level full
film look simple off
film look simple on
manual film
help film
manual gramophone
gramophone help
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 31 (Room): exit status $status, expected 33"
expect "^BENCH 25D, stage 1 (software): the Room 640x400, 24 objects: "
expect "^Before: stage1-soft-"
expect "^SSE registers kept over a task switch: yes"
expect "^AVX registers kept over a task switch: \\(yes\\|this processor has no AVX\\)"
expect "^Fast picture same as the full one: yes"
expect "^The Room draws: "
expect "^NeoFilm level: Guided (a guide step by step, G chooses)"
expect "^NeoFilm video engine: CPU"
expect "^Processor: [0-9]* cores, the export gets [0-9]* (one stays for the desk); AVX2 "
expect "^Title: DH0:Videos/titles/vhs-cir-ljubav.ass (Yugo VHS)"
expect "^Export: on CPU, AV1"
expect "^NeoFilm level: Full (video, titles, music)"
expect "^NeoFilm look: plain, the desk's colours"
expect "^NeoFilm look: simple, dark (the Editing Room)"
expect "^NeoFilm · manual"
# Round 43 (Gramophone Disc mode 310, 311): the window is checked on
# screenshots; its manual and the command's help here.
expect "^Hi Fi Sound Box · manual"
expect "^SOUNDBOX .<folder> | <song>.: Hi Fi Sound Box in a window, Disc mode"
expect "^NeoFilm · short help (F1)"
expect "^The Room (2.5D) · manual"
expect "^The Room (2.5D) · short help (F1)"
# Round 44 (eye candy without the 3D driver): night light, zoom, CRT,
# in a boot of their own (long typed input can pass the time limit).
input='night 2
zoom 3
crt on
night off
zoom off
crt off
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 44 (eye effects): exit status $status, expected 33"
expect "^Night light: warm."
expect "^Zoom: 3.0x, beside the pointer."
expect "^CRT: Neo DOS as a Galaksija screen"
expect "^Night light: off."
expect "^Zoom: off."
expect "^CRT: Neo DOS is a plain window again."
# Round 45 (GEOS ideas 1066, 1067, 1070, coded early): scrap albums kept
# on DH0:, the desk accessories, the user level.
fresh_disk
input='clips album add Recipes Sarma with cabbage
clips album add Recipes Gibanica
clips album recipes 2
clips album pick recipes 1
accessory
accessory calculator 2+3
level user beginner
level user intermediate
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "round 45 (GEOS ideas): exit status $status, expected 33"
expect "^Album Recipes now has pages: 1."
expect "^Album Recipes now has pages: 2."
expect "^recipes · page 2/2"
expect "^Gibanica"
expect "^Page 1 is in the clipboard"
expect "^Desk accessories (the same from every program):"
expect "^5[[:space:]]*$"
expect "^Your level: Beginner"
expect "^Your level: Intermediate"
# Round 46 (773): LINK COPY puts the link in the clipboard.
input='link copy prefs sound\rclips\rendcli\r'
boot "neo.shell"
input=""
expect "^neo:prefs/sound"
expect "^The link is in the clipboard"

# Steps 1378 and 1379: Neo awards (TROPHY) and Arena 22: Day One. The
# list before anything is earned, the switch, the game without a screen
# (SIM) and its speed test in a window (BENCH), a built-in award cannot be
# typed.
fresh_disk
input='trophy\rtrophy mode tiho\rarena22 sim 30\rarena22 bench\rtrophy unlock a22.usce\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "awards and Arena 22: exit status $status, expected 33"
expect "^Neo awards (TROPHY MODE): 0 bronze, 0 silver, 0 gold, 0 platinum  (switch: Quiet)"
expect "^  \[ . \] Welcome to Ušće (Bronze)  Finish round 1."
expect "^  \[ ? \] A secret, keep exploring."
expect "^Awards: quiet, a card at most once an hour, no sound."
expect "^Arena 22 SIM: 30 s of game without a screen in [0-9]* ms. drones down [1-9][0-9]*, objects broken [0-9]*"
expect "^Arena 22 BENCH: 300 frames in [0-9]* ms ([0-9]* frames a second), first frame [0-9]* ms, most objects [0-9]*."
expect "^This award is earned in its game, not typed."
# Your own award, written by Neo BASIC, earned once and not twice, kept on
# the disk, and the move (EXPORT); then in Serbian, Dijana and the menu.
fresh_disk
input='basic OPEN_NEW #1,"DH0:trophies/own.txt":PRINT #1,"award moja.prva gold robot|Prva|First|Bravo!|Well done!":CLOSE #1\rtrophy check dh0:trophies/own.txt\rbasic TROPHY UNLOCK "moja.prva"\rtrophy unlock moja.prva\rtrophy export to dh0:odlicja.txt\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "own awards: exit status $status, expected 33"
expect "^Good: 1, bad: 0"
expect "^Award: First (Gold): Well done!"
expect "^You already have it: nothing is earned twice."
expect "^Awards 1 written to dh0:odlicja.txt"
input='setenv lang sr\rtrophy list\rtype dh0:odlicja.txt\rtrophy say a22.bre\rtrophy mode full\rmenu\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "awards kept: exit status $status, expected 33"
expect "^  \[Z\] Prva ([0-9.]*, moja.prva)  Bravo!"
expect "^NEO-TROPHIES 1"
expect "^moja.prva [0-9]* here"
expect "^Dijana: Bre! Prvi dan je iza tebe."
expect "^Odličja: puno, kartica za svako odličje, sa zvukom."
expect "^  22. Programi › Igre i odličja"

# The game itself in its window, played with the keyboard: Enter starts
# round 1, Space fires, Esc pauses, Esc again leaves the day; Neo DOS
# carries on.
extra="-monitor unix:$sock,server,nowait"
input=''
python3 scripts/sendkeys.py "$sock" 5 "arena22\r{sleep 3}{sendkey ret}{sleep 2}{sendkey spc}{sendkey spc}{sleep 1}{sendkey esc}{sleep 1}{sendkey esc}{sleep 2}ver arena22\rendcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "Arena 22 in its window: exit status $status, expected 33"
expect "^Arena 22: Day One. W A S D drives, the mouse or the arrows turn"
expect "arena22 0.5 (31.12.2026)"

# Steps 1630 to 1633: Arena 22 from the cockpit. The options are kept, and
# in a round the window holds the mouse and the keys: W held drives, the
# mouse turns, Esc gives the pointer back and pauses; K, changed while
# playing, is kept too.
fresh_disk
input='arena22 options\rarena22 controls keys\rarena22 mouse fast\rarena22 mouse invert on\rarena22 physics simple\rgetenv arena22\rarena22 controls tank\rarena22 sim 20\rarena22 controls both\rarena22 mis obrnuto ne\rarena22 fizika puna\rlibstat neo-3dgui\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Arena 22 options: exit status $status, expected 33"
expect "^Arena 22: controls mouse and keys, mouse normal, physics full, upgrades one of three. The same in Prefs"
expect "^Arena 22: controls keys only, mouse fast, inverted, physics simple."
expect "^Arena 22: controls mouse and keys, mouse fast, physics full."
expect "keys fast invert simple"
expect "CONTROLS BOTH|MOUSE|KEYS | MOUSE SLOW|NORMAL|FAST|INVERT ON|OFF"
expect "^Arena 22 SIM: 20 s of game"
expect "^neo-3dgui.library 0.1.0 (also as: 3dgui.library)"
extra="-monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 5 "arena22\r{sleep 3}{sendkey ret}{sleep 2}{sendkey w-d 2500}{mouse_move 60 0}{mouse_button 1}{sleep 3}{mouse_button 0}{sendkey k}{sleep 1}{sendkey esc}{sleep 1}{sendkey esc}{sleep 5}\rarena22 options\rendcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "Arena 22 from the cockpit: exit status $status, expected 33"
expect "^Saved arena22=.mouse fast straight full one usual. to ENVARC:"
expect "^The day: [0-9]* points, [0-9]* droids down, [1-9][0-9]* m driven, [1-9][0-9]* shots."
expect "^Arena 22: controls mouse only, mouse fast, physics full."

# Step 1644: the twelve upgrades and how they are offered.
fresh_disk
input='arena22 nadogradnja sve\rarena22 upgrade\rarena22 upgrade five\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Arena 22 upgrades: exit status $status, expected 33"
expect "physics full, upgrades pick from all. The same in Prefs"
expect "^  Cooling  *The gun cools faster. (100 -> 120 %)"
expect "^  Loader  *The gun fires faster, shells and rockets load faster. (5.0 -> 6.2 shots a s)"
expect "^Now: pick from all. ARENA22 UPGRADE ONE | SAME | ALL"
expect "PHYSICS SIMPLE|FULL | UPGRADE ONE|SAME|ALL"

# Steps 1639 and 1640: which droids come, and the five weapons.
fresh_disk
input='arena22 droids few\rarena22 droids mole off\rarena22 oruzje change wheel\rarena22 weapon right beam\rarena22 weapon right hammer\rgetenv arena22\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Arena 22 droids and weapons: exit status $status, expected 33"
expect "^The droids of Arena 22, how many: few."
expect "^  .x. Tortoise   Its shield is in front. Hit it from behind."
expect "^  . . Mole       Where the floor cracks, it comes up. Move."
expect "^  4 Homing rockets   Hold, then let go: up to three marks."
expect "^Changed by: wheel only, order by number. Right button: Beam. An empty one gives way by itself: yes"
expect "DROIDS .FEW|USUAL|MANY|name ON|OFF"
expect "one few wheel right:beam droids:bhiwts"

# Steps 1641 and 1642: what breaks, and what the full physics does.
fresh_disk
input='arena22 breaks some\rarena22 rusenje popravka ne\rarena22 physics wrecks off\rarena22 fizika klizanje ne\rarena22 breaks nothing\rgetenv arena22\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "Arena 22 walls and wrecks: exit status $status, expected 33"
expect "^What breaks in Arena 22: pillars and windows too. Mended between the rounds: no"
expect "^Physics: full, wrecks stay: no, fast turns slide: no"
expect "BREAKS .OBJECTS|SOME|ALL|REPAIR ON|OFF"
expect "^x011400101010"
expect "^Physics: full, wrecks stay: no, fast turns slide: no"

# Steps 796 and 797: the 2.5D library under Arena 22 and its sound.
# GAMESOUND keeps where the games' sound goes and how loud; its TEST
# plays a zap on the left, in front and on the right through the kernel's
# stereo call that does not wait (49); the WAV shows the left side first
# and the right side last. BENCH also times the mixer.
wav=$(mktemp --suffix=.wav)
fresh_disk
extra="-audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0"
input='gamesound headphones\rgamesound volume 90\rgamesound\rgamesound test\rarena22 bench\rbasic GAMESOUND SPEAKERS\rendcli\r'
boot "neo.shell"
input=""
extra=""
[ "$status" -eq 33 ] || fail "GAMESOUND: exit status $status, expected 33"
expect "^Game sound: headphones, volume 90 %."
expect "^The game comes first: while it plays"
expect "^Game sound test: a zap on the left, in front, then on the right. (Playing a stereo mix: 21600 frames, 900 ms.)"
expect "^  Sound: 10 mixes of 24 sounds at once in [0-9]* ms ([0-9]* frames a mix, neo-3dsound)."
expect "^Game sound: speakers, volume 90 %."
python3 - "$wav" <<'PY' || fail "GAMESOUND TEST did not go from left to right"
import struct, sys, wave
w = wave.open(sys.argv[1])
d = w.readframes(w.getnframes())
n = len(d) // 4
lr = [struct.unpack_from("<hh", d, 4 * i) for i in range(n)]
loud = [i for i, (l, r) in enumerate(lr) if max(abs(l), abs(r)) > 800]
assert loud, "silence"
rate = w.getframerate()
a = loud[0]
def e(ch, s, t):
    return sum(abs(lr[i][ch]) for i in range(a + int(s * rate), min(n, a + int(t * rate))))
assert e(0, 0, 0.12) > 2 * e(1, 0, 0.12), ("the first zap is not on the left", e(0, 0, 0.12), e(1, 0, 0.12))
assert e(1, 0.5, 0.62) > 2 * e(0, 0.5, 0.62), ("the last zap is not on the right", e(0, 0.5, 0.62), e(1, 0.5, 0.62))
assert loud[-1] - a < 1.0 * rate, ("the test is longer than its 0.9 s", loud[-1] - a)
PY
rm -f "$wav"
# Step 1645: the groups, the Retro sound, sound on screen, the list. In a
# round the nearest droids are heard: the WAV is not silent while nobody
# fires, and C shows their names.
wav=$(mktemp --suffix=.wav)
fresh_disk
input='gamesound droids 80\rgamesound retro\rgamesound naekranu da\rgamesound list\rgamesound play lock\rgamesound modern\rgetenv gamemix\rendcli\r'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "GAMESOUND groups: exit status $status, expected 33"
expect "^  droids 80 %, weapons 100 %, world 100 %, signs 100 %, made Retro, shown on the screen too"
expect "^  lock  *Hornet aims (340 ms)"
expect "^lock: Hornet aims"
expect "80 100 100 100 modern on"
extra="-audiodev wav,id=snd0,path=$wav -device intel-hda -device hda-output,audiodev=snd0 -monitor unix:$sock,server,nowait"
python3 scripts/sendkeys.py "$sock" 5 "arena22\r{sleep 3}{sendkey ret}{sleep 6}{sendkey c}{sleep 1}{sendkey esc}{sleep 1}{sendkey esc}{sleep 2}\rgetenv gamemix\rendcli\r" &
keys=$!
boot "neo.shell"
wait $keys || true
extra=""
[ "$status" -eq 33 ] || fail "Arena 22 heard: exit status $status, expected 33"
expect "80 100 100 100 modern off"
python3 - "$wav" <<'PY' || fail "Arena 22: the droids are not heard"
import array, sys, wave
w = wave.open(sys.argv[1])
d = array.array("h", w.readframes(w.getnframes()))[::2]
rate = w.getframerate()
# Tenths of a second in which something sounds.
loud = [k for k in range(len(d) * 10 // rate) if max(map(abs, d[k * rate // 10 : (k + 1) * rate // 10]), default=0) > 60]
assert len(loud) >= 15, loud
PY
cp "$wav" "${KEEP_WAV:-/dev/null}"
rm -f "$wav"

# Step 766 (Quill half): Quill's own DOCX and ODT. Markdown to DOCX and
# ODT, back to Markdown, DOCX to ODT, QUILL NEW and EXPORT, OPEN's choice.
fresh_disk
input='cd dh0:
echo # Pismo > p.md
echo Ovo je **debelo** i *kurziv*. >> p.md
echo - jabuke >> p.md
echo - kruške >> p.md
convert p.md to docx
convert p.docx
convert p.docx to md
type p.md
convert p.docx to odt
convert p.odt to txt
type p.txt
endcli
'
boot "neo.shell"
[ "$status" -eq 33 ] || fail "step 766 (CONVERT DOCX, ODT): exit status $status, expected 33"
expect "^Converted: p.docx"
expect "^  CONVERT p.docx TO MD   Markdown for Quill"
expect "^Converted: p.md"
expect "^Ovo je \*\*debelo\*\* i \*kurziv\*\."
expect "^- kruške"
expect "^Converted: p.odt"
expect "^Ovo je debelo i kurziv\."
input='cd dh0:
echo # Pismo > p.md
quill export p.md docx to q.docx
quill view q.docx
quill new n.odt
quill view n.odt
openwith list
endcli
'
boot "neo.shell"
input=""
[ "$status" -eq 33 ] || fail "step 766 (QUILL DOCX, ODT): exit status $status, expected 33"
expect "^Quill, export: p.md → q.docx (docx)"
expect "^New document: n.odt (Markdown)"
expect "^  .docx      quill open"

# 9. Switching off through ACPI when Neo DOS ends.
# BOOTLOG shows the kernel's messages first (as a word search and as
# pages), as a tester would read them on a real PC's screen.
exitdev=""
input="bootlog fortress\rbootlog\rbootlog 1\rbootlog 99\rusb\rpci\rendcli\r"
boot "neo.shell"
input=""
exitdev="-device isa-debug-exit,iobase=0xf4,iosize=0x04"
[ "$status" -eq 0 ] || fail "power off: exit status $status, expected 0 (QEMU switched off)"
expect "^2 lines with \"fortress\"."
expect "^[0-9]* lines. BOOTLOG <n> shows page n of 20"
expect "^Lines 1-20 of [0-9]*. BOOTLOG 2 for more."
expect "^The log has [0-9]* lines ([0-9]* pages)."
# USB and PCI: what the machine has, for reports from real PCs.
expect "^No USB devices set up."
expect "^00:00.0  8086:29c0  060000  host bridge"
expect "^00:[0-9a-f.]*  1af4:1001  010000  SCSI storage"
expect "^[0-9]* PCI devices."
expect "Neo DOS ended (code 0)"
expect "Switching off."

# Step 627 (round 105): a pretend Bluetooth adapter with a mouse and a
# keyboard near it (bluetooth-sim.py: the radio and both devices are Google's
# Bumble). Neo looks for them, pairs both, the number is typed on the
# keyboard; it types a line, goes away, comes back by itself and types again.
if qemu-system-x86_64 -device help 2>/dev/null | grep -q '"usb-redir"' && ${BUMBLE:-python3} -c 'import bumble' 2>/dev/null; then
    fresh_disk
    blue=$(mktemp -u).bt
    TYPE='echo typed by radio
' LATE=1 DROP=1 CLICK=0 ${BUMBLE:-python3} scripts/bluetooth-sim.py --usb "$blue" "$blue.n" mouse keyboard >"$blue.log" 2>&1 &
    simpid=$!
    for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do [ -S "$blue" ] && break; sleep 0.3; done
    # The person who reads the number on the screen: all six digits, for
    # the log can be read while the line is still being written.
    (for i in $(seq 1 120); do
        n=$(sed -n 's/^Type the number on the device, then Enter: \([0-9][0-9][0-9][0-9][0-9][0-9]\).*/\1/p' "$log" 2>/dev/null | tail -1)
        [ -n "$n" ] && { echo "$n" >"$blue.n"; break; }
        sleep 0.5
    done) &
    extra="-device qemu-xhci,id=xhci -chardev socket,id=bt,path=$blue -device usb-redir,chardev=bt,bus=xhci.0"
    extra="$extra -monitor unix:$sock,server,nowait"
    python3 scripts/sendkeys.py "$sock" 4 "bluetooth scan\\r{sleep 9}bluetooth pair F0:00:00:00:00:02\\r{sleep 6}bluetooth pair F0:00:00:00:00:03\\r{sleep 22}bluetooth list\\rquick bluetooth off\\r{sleep 1}bluetooth list\\rendcli\\r" &
    longest=90
    boot "neo.shell"
    extra=""
    input=""
    kill "$simpid" 2>/dev/null || true
    [ "$status" -eq 33 ] || { cat "$blue.log"; fail "Bluetooth: exit status $status, expected 33"; }
    expect "Bluetooth adapter (BLUETOOTH shows what is near"
    expect "^  *[12]  Neo test mouse  *mouse  *near "
    expect "^Connected. From now on it comes back by itself."
    expect "^  *[12]  Neo test mouse  *mouse  *connected, 87 %"
    expect "^  *[12]  Neo test keyboard  *keyboard  *connected, 87 %"
    [ "$(grep -c '^typed by radio' "$log")" -eq 2 ] || { cat "$blue.log"; fail "Bluetooth: the keyboard did not type before and after it came back"; }
    expect "^Pointer: [0-9]* moves, at (640, 444)."
    expect "^Bluetooth is off."
    # The keys are kept on DH0:, the keyboard's as checked by a number.
    paired=$(tar -xOf "$rwdisk" bluetooth/paired.txt)
    echo "$paired" | grep -q "^# off" || fail "Bluetooth: OFF is not kept"
    echo "$paired" | grep -q "^F0:00:00:00:00:03 le keyboard checked " || fail "Bluetooth: the keyboard's key is not kept"
    rm -f "$blue" "$blue.n" "$blue.log"
fi

# Step 628 (round 106): a telephone and headphones, pretend ones. The
# telephone is paired, sends a file with a Serbian name, Neo asks first and
# keeps it, and sends one back; then the sound goes to the headphones.
if qemu-system-x86_64 -device help 2>/dev/null | grep -q '"usb-redir"' && ${BUMBLE:-python3} -c 'import bumble' 2>/dev/null; then
    fresh_disk
    blue=$(mktemp -u).bt
    mkdir -p "$blue.d/got"
    SR=$(printf 'spisak \304\215.bin')
    head -c 60000 /dev/urandom >"$blue.d/$SR"
    LATE=1 GOT="$blue.d/got" GIFT="$blue.d/$SR" HEARD="$blue.d/heard" ${BUMBLE:-python3} scripts/bluetooth-sim.py --usb "$blue" "$blue.n" phone headphones >"$blue.log" 2>&1 &
    simpid=$!
    for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do [ -S "$blue" ] && break; sleep 0.3; done
    extra="-device qemu-xhci,id=xhci -chardev socket,id=bt,path=$blue -device usb-redir,chardev=bt,bus=xhci.0"
    extra="$extra -monitor unix:$sock,server,nowait"
    python3 scripts/sendkeys.py "$sock" 4 "bluetooth scan\\r{sleep 12}bluetooth pair 00:11:22:33:44:77\\r{sleep 5}bluetooth yes\\r{sleep 10}bluetooth yes\\r{sleep 10}bluetooth send BOOT:README\\r{sleep 8}bluetooth pair 00:11:22:33:44:66\\r{sleep 8}sound out bluetooth\\r{sleep 4}sound test\\r{sleep 5}\\rendcli\\r" &
    longest=110
    boot "neo.shell"
    extra=""
    input=""
    kill "$simpid" 2>/dev/null || true
    [ "$status" -eq 33 ] || { cat "$blue.log"; fail "Bluetooth phone: exit status $status, expected 33"; }
    expect "^The file is here: DH0:Documents/Received/"
    tar -xOf "$rwdisk" "Documents/Received/$SR" | cmp - "$blue.d/$SR" || fail "Bluetooth: the file from the phone is not the same"
    tar xf "$bootfs" -O README | cmp - "$blue.d/got/README" || { cat "$blue.log"; fail "Bluetooth: the file to the phone is not the same"; }
    [ "$(wc -c <"$blue.d/heard")" -gt 5000 ] || { cat "$blue.log"; fail "Bluetooth: the headphones heard nothing"; }
    rm -rf "$blue" "$blue.n" "$blue.log" "$blue.d"
fi

# Round 107: a Word document with spaces in its name on a stick opens from
# OPEN and in the file requester (F3, Tab to the stick); one that cannot be
# read says why and the window waits.
if command -v mkfs.fat >/dev/null && command -v mcopy >/dev/null; then
    fresh_disk
    wd=$(mktemp -d)
    python3 - "$wd/Moj rad.docx" <<'PY'
import sys, zipfile
z = zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED)
z.writestr("word/document.xml", '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>Jedan dva tri</w:t></w:r></w:p></w:body></w:document>')
z.close()
PY
    head -c 900 /dev/zero >"$wd/Los rad.docx"
    truncate -s 40M "$wd/s.img"
    mkfs.fat -F 32 -n FLES "$wd/s.img" >/dev/null
    mcopy -i "$wd/s.img" "$wd/Moj rad.docx" "$wd/Los rad.docx" ::/
    extra="-drive file=$wd/s.img,format=raw,if=none,id=st0 -device qemu-xhci -device usb-storage,drive=st0 -monitor unix:$sock,server,nowait"
    python3 scripts/sendkeys.py "$sock" 4 "setenv lang en\\rsetenv quillstart off\\r{sleep 1}open usb0:Moj rad.docx\\r{sleep 3}{sendkey esc}{sleep 2}open usb0:Los rad.docx\\r{sleep 2}{sendkey esc}{sleep 1}quill open\\r{sleep 2}{sendkey tab}{sendkey tab}{sendkey tab}{sleep 1}{sendkey down}{sleep 1}{sendkey ret}{sleep 3}{sendkey esc}{sleep 2}endcli\\r" &
    longest=70
    boot "neo.shell"
    extra=""
    [ "$status" -eq 33 ] || fail "Quill from a stick: exit status $status, expected 33"
    expect '^> quill open "usb0:Moj rad.docx"'
    expect "^Quill: usb0:Moj rad.docx (Markdown"
    expect "^usb0:Los rad.docx: neither DOCX nor ODT"
    expect "^Quill: USB0:Moj rad.docx (Markdown"
    rm -rf "$wd"
fi

echo "BOOT TEST PASSED"
