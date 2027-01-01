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
:
kernel=target/x86_64-unknown-none/release/fortress
bootfs=/tmp/bt/boot.tar
# The disk (DH0:) holds the same programs with its own README.
disk=/tmp/bt/disk.tar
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
fail() { echo "FAILED: $1" | tee -a /tmp/fails3.log; }
expect() { grep -q "$1" "$log" || fail "missing \"$1\""; }
read_only_disk
click='{sleep 0.2}{mouse_button 1}{sleep 0.2}{mouse_button 0}{sleep 0.3}'
sock=$(mktemp -u)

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
echo PART OK wa
