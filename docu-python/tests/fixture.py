"""Construct a small CFB v3 VBA project with one inert source module and one compiled line."""
import struct


def _compressed(data: bytes) -> bytes:
    literals = b"".join(b"\0" + data[i : i + 8] for i in range(0, len(data), 8))
    return b"\x01" + struct.pack("<H", 0xB000 | (len(literals) - 1)) + literals


def vba_project() -> bytes:
    free, end, fat = 0xFFFFFFFF, 0xFFFFFFFE, 0xFFFFFFFD
    compiled = bytearray(138)
    struct.pack_into("<I", compiled, 0x19, 0x30)
    struct.pack_into("<H", compiled, 108, 0xCAFE)
    struct.pack_into("<H", compiled, 112, 1)
    struct.pack_into("<H", compiled, 118, 2)
    compiled[-2:] = b"\x6f\0"
    records = [(1, struct.pack("<I", 1)), (3, struct.pack("<H", 1252)), (0x19, b"Example"),
               (0x1A, b"Example"), (0x31, struct.pack("<I", len(compiled))), (0x21, b""), (0x2B, b"")]
    source = b'Attribute VB_Name = "Example"\r\nSub AutoOpen()\r\nMsgBox "fixture"\r\nEnd Sub\r\n'
    streams = [
        _compressed(b"".join(struct.pack("<HI", tag, len(v)) + v for tag, v in records)),
        bytes(compiled) + _compressed(source),
        bytes.fromhex("cc619700000000"),
    ]
    mini_stream = bytearray()
    mini_fat = []
    starts = []
    for data in streams:
        start = len(mini_fat)
        count = (len(data) + 63) // 64
        starts.append(start)
        mini_fat.extend([*range(start + 1, start + count), end])
        mini_stream.extend(data.ljust(count * 64, b"\0"))
    assert len(mini_stream) <= 512

    def entry(name, kind, *, child=free, left=free, right=free, start=end, size=0, color=1):
        e = bytearray(128)
        n = (name + "\0").encode("utf-16-le")
        e[:len(n)] = n
        struct.pack_into("<HBBIII", e, 64, len(n), kind, color, left, right, child)
        struct.pack_into("<IQ", e, 116, start, size)
        return e

    directory = b"".join([
        entry("Root Entry", 5, child=1, start=3, size=len(mini_stream)),
        entry("VBA", 1, child=3),
        entry("dir", 2, start=starts[0], size=len(streams[0]), color=0),
        entry("Example", 2, left=2, right=4, start=starts[1], size=len(streams[1])),
        entry("_VBA_PROJECT", 2, start=starts[2], size=len(streams[2]), color=0),
    ]).ljust(1024, b"\0")
    header = bytearray(512)
    header[:8] = bytes.fromhex("d0cf11e0a1b11ae1")
    struct.pack_into("<5H", header, 24, 0x3E, 3, 0xFFFE, 9, 6)
    struct.pack_into("<9I", header, 40, 0, 1, 0, 0, 4096, 4, 1, end, 0)
    struct.pack_into("<109I", header, 76, 2, *([free] * 108))
    def table(values):
        return struct.pack("<128I", *values, *([free] * (128 - len(values))))
    return bytes(header) + directory + table([1, end, fat, end, end]) + mini_stream.ljust(512, b"\0") + table(mini_fat)
