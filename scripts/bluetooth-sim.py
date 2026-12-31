#!/usr/bin/env python3
"""Pretend Bluetooth for the tests of step 627: an adapter with wireless
keyboards and a mouse around it.

    scripts/bluetooth-sim.py --usb <socket> <number file> [<device> ...]
    scripts/bluetooth-sim.py --h4 <socket> <number file> [<device> ...]

--usb: a USB adapter for QEMU over the usbredir protocol:
    -chardev socket,id=bt,path=<socket> -device usb-redir,chardev=bt
--h4: the same adapter as plain H4 packets, for `--example room`.

The devices (the first four when none is named):
    mouse      Low Energy, Secure Connections, nothing to type
    keyboard   Low Energy, the number shown by Neo is typed on it
    old        Low Energy, the first way of pairing (4.0), with a number
    classic    classic Bluetooth, Secure Simple Pairing, with a number
    headphones classic Bluetooth, SBC sound (kept in the file $HEARD), buttons
    phone      classic Bluetooth, takes files (into $GOT) and sends $GIFT

A keyboard takes the number from <number file>, which the test writes when
Neo shows it. Once connected, a keyboard types the words in $TYPE (default
"ver" and Enter) and the mouse moves, clicks and turns its wheel. With
$DROP=1 each goes away once after that and comes back by itself.

The radio, the pairing and the devices are Google's Bumble (Apache 2.0,
pip install bumble), written by others from the same specification: it
does not share our mistakes."""
import asyncio, logging, os, struct, sys

if os.environ.get("SIM_LOG"):
    logging.basicConfig(level=logging.DEBUG)

try:
    import bumble
except ImportError:
    raise SystemExit("bluetooth-sim: needs Python's bumble (pip install bumble)")
from bumble import hci, hid
from bumble.controller import Controller
from bumble.core import UUID, AdvertisingData, PhysicalTransport
from bumble.device import Device, DeviceConfiguration
from bumble.gatt import Characteristic, Descriptor, Service
from bumble.host import Host
from bumble.link import LocalLink
from bumble.pairing import PairingConfig, PairingDelegate
from bumble.sdp import DataElement, ServiceAttribute

how, path, number_file = sys.argv[1:4]
wanted = sys.argv[4:] or ["mouse", "keyboard", "old", "classic"]
# On real USB data may overtake an event.
late = bool(os.environ.get("LATE"))
drop = bool(os.environ.get("DROP"))
words = os.environ.get("TYPE", "ver\n")


def say(*what):
    print("bluetooth-sim:", *what, flush=True)


KEYBOARD = bytes.fromhex(
    "05010906a1018501050719e029e71500250175019508810295017508810195067508150025650507190029658100c0"
)
MOUSE = bytes.fromhex(
    "05010902a10185020901a1000509190129031500250175019503810275059501810105010930093109381581257f750895038106c0c0"
)


def keys(text):
    """Reports that type `text`: each key down, then up."""
    for c in text:
        shift = 2 if c.isupper() else 0
        u = 0x28 if c == "\n" else 0x2C if c == " " else 0x27 if c == "0" else 0x1E + ord(c) - 49 if c.isdigit() else 4 + ord(c.lower()) - 97
        yield bytes([shift, 0, u, 0, 0, 0, 0, 0])
        yield bytes(8)


class Typist(PairingDelegate):
    """Someone at the device, who reads the number off Neo's screen."""

    def __init__(self, typing, same=False):
        io = PairingDelegate.KEYBOARD_INPUT_ONLY if typing else PairingDelegate.NO_OUTPUT_NO_INPUT
        if same:
            io = PairingDelegate.DISPLAY_OUTPUT_AND_YES_NO_INPUT
        super().__init__(io)

    async def get_number(self):
        for _ in range(600):
            try:
                n = int(open(number_file).read().strip())
                os.unlink(number_file)
                say("typed", n)
                return n
            except (OSError, ValueError):
                await asyncio.sleep(0.05)
        return None


class Adapter(Controller):
    """Neo's adapter: Bumble's controller, which cannot look for classic
    devices, plus that."""

    def on_hci_inquiry_command(self, command):
        self._send_hci_command_status(hci.HCI_COMMAND_STATUS_PENDING, command.op_code)
        asyncio.get_running_loop().create_task(self.found())

    def on_hci_inquiry_cancel_command(self, _):
        return hci.HCI_StatusReturnParameters(hci.HCI_ErrorCode.SUCCESS)

    def on_hci_set_connection_encryption_command(self, command):
        # Bumble's radio has no classic encryption: both sides are told that
        # it is on.
        self._send_hci_command_status(hci.HCI_COMMAND_STATUS_PENDING, command.op_code)
        c = self.find_classic_connection_by_handle(command.connection_handle)
        other = self.link.find_classic_controller(c.peer_address)
        for side, link in ((self, c), (other, other.classic_connections[self.public_address])):
            side.host.on_packet(bytes([4, 8, 4, 0]) + struct.pack("<H", link.handle) + b"\1")

    def on_hci_authentication_requested_command(self, command):
        # A device paired before: ask for the key instead of pairing anew.
        c = self.find_classic_connection_by_handle(command.connection_handle)
        if c is not None and c.peer_address in self.known:
            self._send_hci_command_status(hci.HCI_COMMAND_STATUS_PENDING, command.op_code)
            self.host.on_packet(bytes([4, 0x17, 6]) + bytes(c.peer_address))
            return
        super().on_hci_authentication_requested_command(command)
        if c is not None:
            self.known.add(c.peer_address)

    async def found(self):
        await asyncio.sleep(0.3)
        for c in self.link.controllers:
            if c is not self and getattr(c, "classic", False):
                a = bytes(c.public_address)
                self.host.on_packet(bytes([4, 0x22, 15, 1]) + a + b"\1\0" + c.kind.to_bytes(3, "little") + bytes([0x34, 0x12, 0xC4]))
        await asyncio.sleep(0.5)
        self.host.on_packet(bytes([4, 1, 1, 0]))


def device(link, name, address, classic=0):
    """`classic`: its class, or 0 for Low Energy."""
    controller = Controller(name, link=link, public_address=address)
    controller.classic, controller.kind = bool(classic), classic
    classic = bool(classic)
    config = DeviceConfiguration(name=name, address=hci.Address(address), classic_enabled=classic, le_enabled=not classic)
    config.keystore = None
    host = Host()
    host.set_packet_sink(controller)
    controller.host = host
    d = Device(config=config, host=host)
    return d


async def low_energy(link, name, address, typing, secure=True):
    d = device(link, name, address)
    d.pairing_config_factory = lambda _: PairingConfig(sc=secure, mitm=typing, bonding=True, delegate=Typist(typing))
    if not secure:
        # The first way of pairing gives the key from the device to Neo;
        # Bumble keeps it as the other one and does not find it again.
        first = d.host.long_term_key_provider

        async def find(handle, rand, ediv):
            found = await d.keystore.get(str(d.lookup_connection(handle).peer_address))
            k = found and found.ltk_central
            return k.value if k and k.ediv == ediv and k.rand == rand else await first(handle, rand, ediv)

        d.host.long_term_key_provider = find
    # `ready`: Neo switched the reports on.
    ready = asyncio.Event()
    read = Characteristic.Properties.READ
    secret = Characteristic.READABLE | Characteristic.READ_REQUIRES_ENCRYPTION
    report = Characteristic(
        "2A4D",
        read | Characteristic.Properties.NOTIFY,
        secret,
        bytes(8 if typing else 4),
        [Descriptor("2908", Descriptor.READABLE, bytes([1 if typing else 2, 1]))],
    )
    report.on("subscription", lambda _c, on, _i: ready.set() if on else None)
    battery = Characteristic("2A19", read | Characteristic.Properties.NOTIFY, Characteristic.READABLE, bytes([87]))
    d.add_services(
        [
            Service(
                "1812",
                [
                    Characteristic("2A4A", read, secret, bytes([0x11, 1, 0, 2])),
                    Characteristic("2A4B", read, secret, KEYBOARD if typing else MOUSE),
                    report,
                ],
            ),
            Service("180F", [battery]),
        ]
    )
    data = [
        (AdvertisingData.COMPLETE_LOCAL_NAME, name.encode()),
        (AdvertisingData.INCOMPLETE_LIST_OF_16_BIT_SERVICE_CLASS_UUIDS, bytes([0x12, 0x18])),
        (AdvertisingData.APPEARANCE, struct.pack("<H", 0x03C1 if typing else 0x03C2)),
        (AdvertisingData.FLAGS, bytes([5])),
    ]
    d.advertising_data = bytes(AdvertisingData(data))
    # Reports only over an encrypted link, as a real one does.
    d.on("connection", lambda c: (say(name, "connected"), c.on("disconnection", lambda r: say(name, "let go", r))))
    await d.power_on()
    await d.start_advertising(auto_restart=True)

    async def work():
        while True:
            await ready.wait()
            ready.clear()
            say(name, "ready")
            await asyncio.sleep(1)
            for r in keys(words) if typing else MOVES:
                report.value = r
                await d.notify_subscribers(report, r)
                await asyncio.sleep(0.03)
            if drop and not dropped:
                dropped.append(True)
                await asyncio.sleep(0.5)
                for c in list(d.connections.values()):
                    await c.disconnect()

    dropped = []
    return asyncio.create_task(work())


# Right and down, a click (not with $CLICK=0), the wheel up.
CLICK = os.environ.get("CLICK") != "0"
MOVES = [bytes([0, 40, 24, 0])] * 3 + [bytes([CLICK, 0, 0, 0]), bytes(4), bytes([0, 0, 0, 1])]


async def classic(link, name, address):
    d = device(link, name, address, 0x002540)
    d.pairing_config_factory = lambda _: PairingConfig(sc=True, mitm=True, bonding=True, delegate=Typist(True))
    k = hid.Device(d)
    uuid, seq, u8, text = DataElement.uuid, DataElement.sequence, DataElement.unsigned_integer_8, DataElement.text_string
    d.sdp_service_records = {
        0x00010002: [
            ServiceAttribute(0x0000, DataElement.unsigned_integer_32(0x00010002)),
            ServiceAttribute(0x0001, seq([uuid(UUID("1124"))])),
            ServiceAttribute(0x0005, seq([uuid(UUID("1002"))])),
            ServiceAttribute(0x0206, seq([seq([u8(0x22), text(KEYBOARD)])])),
        ]
    }
    d.on("connection", lambda c: (say(name, "connected"), c.on("disconnection", lambda r: say(name, "let go", r))))
    await d.power_on()
    await d.set_discoverable(True)
    await d.set_connectable(True)

    dropped = []

    async def work():
        while True:
            await asyncio.sleep(0.2)
            if k.l2cap_intr_channel is None:
                continue
            say(name, "ready")
            await asyncio.sleep(1)
            for r in keys(words):
                k.send_data(b"\1" + r)
                await asyncio.sleep(0.03)
            if drop and not dropped:
                dropped.append(True)
                await asyncio.sleep(0.5)
                for c in list(d.connections.values()):
                    await c.disconnect()
                k.l2cap_ctrl_channel = k.l2cap_intr_channel = None
                await asyncio.sleep(0.5)
                await d.connect(hci.Address("C0:1D:6C:00:00:01", hci.Address.PUBLIC_DEVICE_ADDRESS), transport=PhysicalTransport.BR_EDR)
            while k.l2cap_intr_channel is not None:
                await asyncio.sleep(0.2)

    return asyncio.create_task(work())


async def headphones(link, name, address):
    """Headphones: what they hear goes to the file $HEARD (plain SBC); a
    second after the sound begins, their Pause button is pressed."""
    from bumble import a2dp, avc, avdtp, avrcp

    d = device(link, name, address, 0x240418)
    d.pairing_config_factory = lambda _: PairingConfig(sc=True, mitm=False, bonding=True, delegate=Typist(False))
    d.sdp_service_records = {
        0x00010001: a2dp.make_audio_sink_service_sdp_records(0x00010001),
        0x00010002: avrcp.ControllerServiceSdpRecord(0x00010002).to_service_attributes(),
    }
    heard = open(os.environ.get("HEARD", "/dev/null"), "wb")
    sbc = a2dp.SbcMediaCodecInformation
    can = avdtp.MediaCodecCapabilities(
        media_type=avdtp.AVDTP_AUDIO_MEDIA_TYPE,
        media_codec_type=a2dp.A2DP_SBC_CODEC_TYPE,
        media_codec_information=sbc(
            sampling_frequency=sbc.SamplingFrequency.SF_44100 | sbc.SamplingFrequency.SF_48000,
            channel_mode=sbc.ChannelMode(15),
            block_length=sbc.BlockLength(15),
            subbands=sbc.Subbands(3),
            allocation_method=sbc.AllocationMethod(3),
            minimum_bitpool_value=2,
            maximum_bitpool_value=int(os.environ.get("POOL", "53")),
        ),
    )
    buttons = avrcp.Protocol()
    pressed = []

    async def press():
        await asyncio.sleep(1)
        for key in (avc.PassThroughFrame.OperationId.PAUSE, avc.PassThroughFrame.OperationId.PLAY):
            try:
                await buttons.send_key_event(key, True)
                await buttons.send_key_event(key, False)
                say(name, "pressed", key.name)
            except Exception as e:
                say(name, "button:", repr(e))
            await asyncio.sleep(0.3)

    def packet(p):
        if not pressed:
            pressed.append(asyncio.create_task(press()))
        heard.write(p.payload[1:])
        heard.flush()

    def server(s):
        say(name, "stream")
        seat = s.add_sink(can)
        seat.on("rtp_packet", packet)
        for word in ("configuration", "open", "start", "suspend", "stop", "close"):
            seat.on(word, lambda *_, w=word: say(name, w))

    ears = avdtp.Listener.for_device(d)
    ears.on("connection", server)
    buttons.listen(d)
    d.on("connection", lambda c: (say(name, "connected"), c.on("disconnection", lambda r: say(name, "let go", r))))
    await d.power_on()
    await d.set_discoverable(True)
    await d.set_connectable(True)

    async def work():
        while True:
            await asyncio.sleep(1)

    return asyncio.create_task(work())


async def phone(link, name, address):
    """A telephone: takes files (into the folder $GOT; with $REFUSE=1 it
    says no) and sends the file $GIFT three seconds after it is paired."""
    from bumble import rfcomm

    d = device(link, name, address, 0x5A020C)
    d.pairing_config_factory = lambda _: PairingConfig(sc=True, mitm=True, bonding=True, delegate=Typist(False, same=True))
    uuid = UUID("1105")
    got, gift = os.environ.get("GOT"), os.environ.get("GIFT")
    server = rfcomm.Server(d)
    header = lambda h, b: bytes([h]) + struct.pack(">H", len(b) + 3) + b
    packet = lambda what, b=b"": bytes([what]) + struct.pack(">H", len(b) + 3) + b

    def parts(b):
        while b:
            n = {0: 0, 1: 0, 2: 2, 3: 5}[b[0] >> 6] or struct.unpack(">H", b[1:3])[0]
            yield b[0], b[1 if b[0] >> 7 else 3 : n]
            b = b[n:]

    def take(dlc):
        say(name, "talk")
        rx, file = bytearray(), {"name": "", "body": b"", "size": 0}

        def sink(data):
            rx.extend(data)
            while len(rx) >= 3 and len(rx) >= (n := struct.unpack(">H", rx[1:3])[0]):
                p = bytes(rx[:n])
                del rx[:n]
                if p[0] == 0x80:
                    dlc.write(bytes([0xA0, 0, 12, 0x10, 0, 0x20, 0, 0xCB, 0, 0, 0, 7]))
                elif p[0] in (2, 0x82):
                    for h, v in parts(p[3:]):
                        if h == 1:
                            file["name"] = v.decode("utf-16-be").rstrip("\0")
                        elif h == 0xC3:
                            file["size"] = struct.unpack(">I", v)[0]
                        elif h in (0x48, 0x49):
                            file["body"] += v
                    if os.environ.get("REFUSE"):
                        dlc.write(packet(0xC3))
                        continue
                    if p[0] == 0x82:
                        whole = len(file["body"]) == file["size"]
                        say(name, "got", file["name"], len(file["body"]), "whole" if whole else "NOT WHOLE")
                        if got:
                            with open(os.path.join(got, file["name"]), "wb") as f:
                                f.write(file["body"])
                    dlc.write(packet(0xA0 if p[0] == 0x82 else 0x90))
                else:
                    dlc.write(packet(0xA0))

        dlc.sink = sink

    channel = server.listen(take)
    d.sdp_service_records = {0x00010005: rfcomm.make_service_sdp_records(0x00010005, channel, uuid)}

    async def give(c):
        await asyncio.sleep(3)
        there = await rfcomm.find_rfcomm_channel_with_uuid(c, uuid)
        say(name, "gives to channel", there)
        mux = await rfcomm.Client(c).start()
        dlc = await mux.open_dlc(there)
        answers = asyncio.Queue()
        dlc.sink = answers.put_nowait
        dlc.write(bytes([0x80, 0, 7, 0x10, 0, 0x10, 0]))
        a = await answers.get()
        most = struct.unpack(">H", a[5:7])[0]
        with open(gift, "rb") as f:
            body = f.read()
        words = header(1, os.path.basename(gift).encode("utf-16-be") + b"\0\0") + b"\xc3" + struct.pack(">I", len(body))
        began = asyncio.get_running_loop().time()
        while True:
            n = most - len(words) - 6
            piece, body = body[:n], body[n:]
            dlc.write(packet(2 if body else 0x82, words + header(0x48 if body else 0x49, piece)))
            words = b""
            a = await answers.get()
            if a[0] != 0x90:
                break
        took = asyncio.get_running_loop().time() - began
        say(name, "gave: %02x in %.1f s" % (a[0], took))
        dlc.write(packet(0x81))
        await answers.get()
        await dlc.disconnect()
        await mux.disconnect()

    given = []

    def connected(c):
        say(name, "connected")
        c.on("disconnection", lambda r: say(name, "let go", r))
        if gift and not given:
            c.on("connection_encryption_change", lambda: given or given.append(asyncio.create_task(give(c))))

    d.on("connection", connected)
    await d.power_on()
    await d.set_discoverable(True)
    await d.set_connectable(True)

    async def work():
        while True:
            await asyncio.sleep(1)

    return asyncio.create_task(work())


async def room(adapter_to):
    """The radio and everything in reach; returns the adapter."""
    link = LocalLink()
    adapter = Adapter("adapter", host_sink=adapter_to, link=link, public_address="C0:1D:6C:00:00:01")
    adapter.classic = False
    # Classic packets as long as a real adapter's (Bumble: 27).
    adapter.acl_data_packet_length = int(os.environ.get("ACL", "1021"))
    adapter.total_num_acl_data_packets = 8
    adapter.known = set()
    adapter.lmp_features |= hci.LmpFeatureMask.LE_SUPPORTED_CONTROLLER
    adapter.lmp_features &= ~hci.LmpFeatureMask.BR_EDR_NOT_SUPPORTED
    # Neo calls from its public address; Bumble's link sends from this one.
    adapter.random_address = adapter.public_address
    # Bumble answers the older search with the newer reports otherwise.
    adapter.le_features &= ~hci.LeFeatureMask.LE_EXTENDED_ADVERTISING
    tasks = []
    if "mouse" in wanted:
        tasks.append(await low_energy(link, "Neo test mouse", "F0:00:00:00:00:02", False))
    if "keyboard" in wanted:
        tasks.append(await low_energy(link, "Neo test keyboard", "F0:00:00:00:00:03", True))
    if "old" in wanted:
        tasks.append(await low_energy(link, "Neo test old", "F0:00:00:00:00:04", True, False))
    if "classic" in wanted:
        tasks.append(await classic(link, "Neo test classic", "00:11:22:33:44:55"))
    if "headphones" in wanted:
        tasks.append(await headphones(link, "Neo test headphones", "00:11:22:33:44:66"))
    if "phone" in wanted:
        tasks.append(await phone(link, "Neo test phone", "00:11:22:33:44:77"))
    adapter.tasks = tasks
    for t in tasks:
        t.add_done_callback(failed)
    return adapter


class Sink:
    """The adapter's packets on their way to Neo."""

    def __init__(self, send):
        self.on_packet = send


def failed(task):
    if not task.cancelled() and task.exception():
        say("a device failed:", repr(task.exception()))


async def h4(reader, writer):
    adapter = await room(Sink(writer.write))
    try:
        while True:
            kind = (await reader.readexactly(1))[0]
            head = await reader.readexactly(3 if kind == 1 else 4)
            n = head[2] if kind == 1 else struct.unpack("<H", head[2:])[0]
            packet = bytes([kind]) + head + await reader.readexactly(n)
            adapter.on_packet(packet)
    except (asyncio.IncompleteReadError, ConnectionError):
        say("Neo is gone")
        os._exit(0)


# ---- The adapter as a USB device ----

PACKET = 64


def desc(*b):
    return bytes([len(b) + 1]) + bytes(b)


body = desc(4, 0, 0, 3, 0xE0, 1, 1, 0) + desc(5, 0x81, 3, 16, 0, 1) + desc(5, 0x02, 2, 64, 0, 0) + desc(5, 0x82, 2, 64, 0, 0)
# The sound's interface, quiet: it is there on every adapter.
body += desc(4, 1, 0, 2, 0xE0, 1, 1, 0) + desc(5, 0x03, 1, 0, 0, 1) + desc(5, 0x83, 1, 0, 0, 1)
config = bytes([9, 2]) + struct.pack("<H", 9 + len(body)) + bytes([2, 1, 0, 0xE0, 50]) + body
# (Vendor and product: made up, as the camera's.)
usb_device = desc(1, 0, 2, 0xE0, 1, 1, 64, 0x6C, 0x1D, 0x04, 0x01, 0, 1, 1, 2, 0, 1)
strings = ["Neo test", "Pretend Bluetooth"]


async def usb(reader, writer):
    """usbredir 0.7 (Hans de Goede), as in webcam-sim.py: each packet has type,
    length, id (64 bits after the greeting)."""
    head_now = "<III"

    def send(kind, n, head=b"", data=b""):
        writer.write(struct.pack(head_now, kind, len(head) + len(data), n) + head + data)

    events, waiting_events = [], []
    datas, waiting_datas = [], []
    listening = False

    def flow():
        while listening and events:
            interrupt(events.pop(0))
        while waiting_datas and datas:
            n, room_for = waiting_datas.pop(0)
            piece = datas.pop(0)
            send(101, n, struct.pack("<BBHIH", 0x82, 0, len(piece) & 0xFFFF, 0, len(piece) >> 16), piece)

    count = [0]

    def interrupt(piece):
        count[0] += 1
        send(103, count[0], struct.pack("<BBH", 0x81, 0, len(piece)), piece)

    def from_adapter(p):
        kind, p = p[0], bytes(p[1:])
        to, size = (events, 16) if kind == 4 else (datas, PACKET)
        pieces = [p[i : i + size] for i in range(0, len(p), size)]
        if kind == 4 and late:
            # Events a little after the data they belong before.
            asyncio.get_running_loop().call_later(0.03, lambda: (to.extend(pieces), flow()))
            return
        to.extend(pieces)
        flow()

    adapter = await room(Sink(from_adapter))
    out = bytearray()
    send(0, 0, b"neo-bluetooth-sim".ljust(64, b"\0"), struct.pack("<I", 1 << 1 | 1 << 4 | 1 << 5 | 1 << 6))
    hello = False
    while True:
        try:
            kind, length, n = struct.unpack(head_now, await reader.readexactly(struct.calcsize(head_now)))
            m = await reader.readexactly(length)
        except (asyncio.IncompleteReadError, ConnectionError):
            say("Neo is gone")
            os._exit(0)
        if kind == 0 and not hello:
            hello, head_now = True, "<IIQ"
            # Interfaces, then endpoints (32: out 0-15, in 0-15), then the device.
            send(4, 0, struct.pack("<I", 2) + bytes([0, 1] + [0] * 30) + bytes([0xE0] * 2 + [0] * 30) + bytes([1] * 2 + [0] * 30) + bytes([1] * 2 + [0] * 30))
            types, gaps, ifaces = [255] * 32, [0] * 32, [0] * 32
            for at, t in ((0, 0), (16, 0), (17, 3), (2, 2), (18, 2)):
                types[at] = t
            gaps[17] = 1
            sizes = [0] * 32
            for at, size in ((0, 64), (16, 64), (17, 16), (2, 64), (18, 64)):
                sizes[at] = size
            send(5, 0, bytes(types) + bytes(gaps) + bytes(ifaces) + struct.pack("<32H", *sizes))
            # Full speed (1), class in the device.
            send(1, 0, struct.pack("<BBBBHHH", 1, 0xE0, 1, 1, 0x1D6C, 0x0104, 0x0100))
        elif kind == 3:
            say("reset")
        elif kind == 6:
            send(8, n, bytes([0, 1]))
        elif kind == 9:
            send(11, n, bytes([0, m[0], m[1]]))
        elif kind == 15:
            listening = True
            send(17, n, bytes([0, m[0]]))
            flow()
        elif kind == 16:
            listening = False
            send(17, n, bytes([0, m[0]]))
        elif kind == 100:
            endpoint, request, rtype, _status, value, index, size = struct.unpack("<BBBBHHH", m[:10])
            data, status = b"", 0
            if rtype == 0x80 and request == 6:
                what, which = value >> 8, value & 255
                if what == 1:
                    data = usb_device
                elif what == 2:
                    data = config
                elif what == 3 and which == 0:
                    data = bytes([4, 3, 9, 4])
                elif what == 3 and which <= len(strings):
                    t = strings[which - 1].encode("utf-16le")
                    data = bytes([len(t) + 2, 3]) + t
                else:
                    status = 4
            elif rtype == 0x20 and request == 0:
                adapter.on_packet(b"\1" + m[10:])
            data = data[:size]
            size = len(data) if rtype & 0x80 else size
            send(100, n, struct.pack("<BBBBHHH", endpoint, request, rtype, status, value, index, size), data)
        elif kind == 101:
            endpoint, _status, low, _stream, high = struct.unpack("<BBHIH", m[:10]) if len(m) >= 10 else (*struct.unpack("<BBHI", m[:8]), 0)
            head = 10 if len(m) >= 10 else 8
            if endpoint & 0x80:
                waiting_datas.append((n, low))
                flow()
            else:
                out += m[head:]
                send(101, n, struct.pack("<BBHIH", endpoint, 0, low, 0, high))
                while len(out) >= 4 and len(out) >= 4 + struct.unpack("<H", out[2:4])[0]:
                    size = 4 + struct.unpack("<H", out[2:4])[0]
                    adapter.on_packet(b"\2" + bytes(out[:size]))
                    del out[:size]


async def main():
    if os.path.exists(path):
        os.unlink(path)
    server = await asyncio.start_unix_server(h4 if how == "--h4" else usb, path)
    say("waits at", path)
    async with server:
        await server.serve_forever()


asyncio.run(main())
