#!/usr/bin/env python3
"""A pretend USB webcam for QEMU (step 738): the USB Video Class over the
usbredir protocol, so the boot test can look through a camera.

    scripts/webcam-sim.py <socket> <picture.jpg> [<picture.jpg> ...]

QEMU connects to the unix socket:
    -chardev socket,id=cam,path=<socket> -device usb-redir,chardev=cam

The camera offers MJPEG in the size of the pictures (their first frame
header says it) and sends them in turn, 30 a second, one microframe's
packet at a time. It says on its output when it starts and stops looking.

Written from the usbredir protocol's own description (Hans de Goede,
2010) and the USB Video Class 1.1 specification (2005)."""
import os, select, socket, struct, sys, time

path, files = sys.argv[1], sys.argv[2:]
pictures = [open(f, "rb").read() for f in files]


def size(j):
    at = 2
    while at < len(j):
        kind, n = j[at + 1], struct.unpack(">H", j[at + 2:at + 4])[0]
        if 0xC0 <= kind <= 0xC2:
            return struct.unpack(">HH", j[at + 5:at + 9])[::-1]
        at += 2 + n
    raise SystemExit("no size in the picture")


W, H = size(pictures[0])
PACKET = 1024


def desc(*b):
    b = bytes(b)
    return bytes([len(b) + 1]) + b


def le(v, n):
    return list(v.to_bytes(n, "little"))


STEP = 333333
control = desc(4, 0, 0, 0, 0x0E, 1, 0, 0) + desc(0x24, 1, 0x10, 1, *le(13 + 18 + 9, 2), *le(48000000, 4), 1, 1)
control += desc(0x24, 2, 1, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0)
control += desc(0x24, 3, 2, 1, 1, 0, 1, 0)
frame = desc(0x24, 7, 1, 0, *le(W, 2), *le(H, 2), *le(1000000, 4), *le(50000000, 4), *le(W * H, 4), *le(STEP, 4), 1, *le(STEP, 4))
form = desc(0x24, 6, 1, 1, 1, 1, 0, 0, 0, 0)
total = 14 + len(form) + len(frame)
stream = desc(4, 1, 0, 0, 0x0E, 2, 0, 0) + desc(0x24, 1, 1, *le(total, 2), 0x81, 0, 2, 0, 0, 0, 1, 0) + form + frame
stream += desc(4, 1, 1, 1, 0x0E, 2, 0, 0) + desc(5, 0x81, 5, *le(PACKET, 2), 1)
body = desc(0x0B, 0, 2, 0x0E, 3, 0, 0) + control + stream
config = bytes([9, 2]) + bytes(le(9 + len(body), 2)) + bytes([2, 1, 0, 0x80, 250]) + body
device = desc(1, 0, 2, 0xEF, 2, 1, 64, *le(0x1D6C, 2), *le(0x0103, 2), 0, 1, 1, 2, 0, 1)
strings = ["Neo test", "Pretend camera"]

if os.path.exists(path):
    os.unlink(path)
server = socket.socket(socket.AF_UNIX)
server.bind(path)
server.listen(1)
server.settimeout(60)
link, _ = server.accept()
out = bytearray()


HEAD = "<IIQ"


def send(kind, ident, payload):
    out.extend(struct.pack(HEAD, kind, len(payload), ident) + payload)


# The greeting itself has the short header. Can do: the device's version,
# packet sizes, 64-bit numbers, long bulk (QEMU's xHCI wants these).
out.extend(struct.pack("<III", 0, 68, 0) + b"neo webcam-sim".ljust(64, b"\0"))
out.extend(struct.pack("<I", 1 << 1 | 1 << 4 | 1 << 5 | 1 << 6))


def describe():
    """Interfaces and endpoints, as the protocol wants them."""
    def row(v, n, size=1):
        return b"".join(x.to_bytes(size, "little") for x in v + [0] * (n - len(v)))
    send(4, 0, struct.pack("<I", 2) + row([0, 1], 32) + row([0x0E, 0x0E], 32) + row([1, 2], 32) + row([0, 0], 32))
    kinds, steps, faces, sizes = [255] * 32, [0] * 32, [0] * 32, [0] * 32
    kinds[0] = kinds[16] = 0
    sizes[0] = sizes[16] = 64
    if alt:
        kinds[17], steps[17], faces[17], sizes[17] = 1, 1, 1, PACKET
    send(5, 0, bytes(kinds) + bytes(steps) + bytes(faces) + row(sizes, 32, 2))


alt = 0
probe = bytearray(34)
probe[2:4] = b"\1\1"
probe[4:8] = STEP.to_bytes(4, "little")
probe[18:22] = (W * H).to_bytes(4, "little")
probe[22:26] = PACKET.to_bytes(4, "little")


def answer(kind, request, value, index, length, data):
    """The control requests: (status, data)."""
    if (kind, request) == (0x80, 6):
        what = value >> 8
        if what == 1:
            return 0, device[:length]
        if what == 2:
            return 0, config[:length]
        if what == 3:
            n = value & 255
            s = b"\x09\x04" if n == 0 else strings[min(n, 2) - 1].encode("utf-16-le")
            return 0, (bytes([len(s) + 2, 3]) + s)[:length]
        return 2, b""
    if (kind, value >> 8) in ((0xA1, 1), (0xA1, 2)):
        return 0, bytes(probe)[:length]
    if (kind, value >> 8) in ((0x21, 1), (0x21, 2)):
        if len(data) >= 8 and data[2:4] != b"\1\1":
            return 2, b""
        return 0, b""
    return (0, b"") if kind & 0x80 == 0 else (2, b"")


have = bytearray()
sending, seq, started, picture, at, flip = False, 0, 0.0, 0, 0, 0
sent = 0
greeted = False


def packets():
    """What is due by now: pictures at 30 a second, in packets."""
    global seq, picture, at, flip, sent
    due = int((time.monotonic() - started) * 8000)
    if due - sent > 4000:
        sent = due - 4000
    while sent < due and len(out) < 1 << 20:
        whole = pictures[picture % len(pictures)]
        begins = (picture + 1) * 8000 // 30
        body = b""
        flags = 0x80 | flip
        if at < len(whole):
            body = whole[at:at + PACKET - 2]
            at += len(body)
            if at >= len(whole):
                flags |= 2
        elif sent >= begins:
            picture, at, flip = picture + 1, 0, flip ^ 1
            flags = 0x80 | flip
        p = bytes([2, flags]) + body
        send(102, seq, struct.pack("<BBH", 0x81, 0, len(p)) + p)
        seq = (seq + 1) & 0xFFFFFFFF
        sent += 1


while True:
    if sending:
        packets()
    r, w, _ = select.select([link], [link] if out else [], [], 0.004 if sending else 1)
    if w:
        out = out[link.send(out):]
    if not r:
        continue
    more = link.recv(65536)
    if not more:
        break
    have += more
    while len(have) >= 12:
        head = HEAD if greeted else "<III"
        size = struct.calcsize(head)
        if len(have) < size:
            break
        kind, n, ident = struct.unpack(head, have[:size])
        if len(have) < size + n:
            break
        b = bytes(have[size:size + n])
        del have[:size + n]
        greeted = True
        if kind == 0:
            describe()
            # High speed, class ef.02.01 (interfaces belong together).
            send(1, 0, struct.pack("<BBBBHHH", 2, 0xEF, 2, 1, 0x1D6C, 0x0103, 0x0100))
        elif kind == 6:
            send(8, ident, bytes([0, 1]))
        elif kind == 7:
            send(8, ident, bytes([0, 1]))
        elif kind == 9:
            if b[0] == 1:
                alt = b[1]
                describe()
                print("camera: setting", alt, flush=True)
            send(11, ident, bytes([0, b[0], b[1]]))
        elif kind == 10:
            send(11, ident, bytes([0, b[0], alt if b[0] == 1 else 0]))
        elif kind == 12:
            sending, started, sent, at, picture = True, time.monotonic(), 0, 0, 0
            send(14, ident, bytes([0, b[0]]))
            print("camera: looking", flush=True)
        elif kind == 13:
            sending = False
            send(14, ident, bytes([0, b[0]]))
            print("camera: stopped", flush=True)
        elif kind == 100:
            ep, request, rtype, _, value, index, length = struct.unpack("<BBBBHHH", b[:10])
            status, data = answer(rtype, request, value, index, length, b[10:])
            if rtype & 0x80 == 0:
                length = length if status == 0 else 0
            else:
                length = len(data)
            send(100, ident, struct.pack("<BBBBHHH", ep, request, rtype, status, value, index, length) + data)
