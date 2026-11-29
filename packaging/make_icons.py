"""Generates packaging/icon.png and packaging/icon.ico (stdlib only).

The shape mirrors `app/src/fmt.rs::icon` so the runtime tray icon and the
packaged icons look the same.
"""
import os
import struct
import zlib

ACCENT = (0x2F, 0x6B, 0xFF)
HERE = os.path.dirname(os.path.abspath(__file__))


def tri(px, py, a, b, c):
    def s(p, q, r):
        return (p[0] - r[0]) * (q[1] - r[1]) - (q[0] - r[0]) * (p[1] - r[1])

    p = (px, py)
    d1, d2, d3 = s(p, a, b), s(p, b, c), s(p, c, a)
    neg = d1 < 0 or d2 < 0 or d3 < 0
    pos = d1 > 0 or d2 > 0 or d3 > 0
    return not (neg and pos)


def sample(x, y):
    """Returns 0 = transparent, 1 = accent, 2 = white for unit coords."""
    r = 0.22
    cx = min(max(x, r), 1 - r)
    cy = min(max(y, r), 1 - r)
    if (x - cx) ** 2 + (y - cy) ** 2 > r * r:
        return 0
    if abs(x - 0.35) < 0.04 and 0.20 <= y <= 0.56:
        return 2
    if tri(x, y, (0.22, 0.52), (0.48, 0.52), (0.35, 0.78)):
        return 2
    if abs(x - 0.65) < 0.04 and 0.44 <= y <= 0.80:
        return 2
    if tri(x, y, (0.52, 0.48), (0.78, 0.48), (0.65, 0.22)):
        return 2
    return 1


def render(size, ss=4):
    rows = []
    for j in range(size):
        row = bytearray()
        for i in range(size):
            acc = [0, 0, 0, 0]
            for sj in range(ss):
                for si in range(ss):
                    v = sample((i + (si + 0.5) / ss) / size, (j + (sj + 0.5) / ss) / size)
                    if v:
                        c = (255, 255, 255) if v == 2 else ACCENT
                        acc[0] += c[0]
                        acc[1] += c[1]
                        acc[2] += c[2]
                        acc[3] += 255
            n = ss * ss
            a = acc[3] // n
            if a:
                row += bytes((acc[0] * 255 // acc[3], acc[1] * 255 // acc[3], acc[2] * 255 // acc[3], a))
            else:
                row += b"\0\0\0\0"
        rows.append(bytes(row))
    return rows


def png(size):
    rows = render(size)
    raw = b"".join(b"\0" + r for r in rows)

    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def ico(sizes):
    images = [png(s) for s in sizes]
    out = struct.pack("<HHH", 0, 1, len(sizes))
    offset = 6 + 16 * len(sizes)
    for s, data in zip(sizes, images):
        out += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    return out + b"".join(images)


if __name__ == "__main__":
    with open(os.path.join(HERE, "icon.png"), "wb") as f:
        f.write(png(256))
    with open(os.path.join(HERE, "icon.ico"), "wb") as f:
        f.write(ico([16, 24, 32, 48, 64, 256]))
    print("icons written")
