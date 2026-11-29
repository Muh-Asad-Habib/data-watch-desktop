"""Generates packaging/icon.png and packaging/icon.ico (stdlib only).

The Android launcher icon (gauge arc + down/up arrows on #3478F6), mirrored
from `app/src/fmt.rs::icon` so the tray icon and packaged icons match.
"""
import math
import os
import struct
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
BG = (52.0, 120.0, 246.0)
CROP = (14.0, 80.0)
ARC_C = (54.0, 55.43)
ARC_R = 21.6
ARC_W = 2.7
ARROWS = [
    ((49.68, 48.24), (49.68, 62.64)),
    ((45.0, 57.96), (49.68, 62.64)),
    ((49.68, 62.64), (54.36, 57.96)),
    ((58.32, 62.64), (58.32, 48.24)),
    ((53.64, 52.92), (58.32, 48.24)),
    ((58.32, 48.24), (63.0, 52.92)),
]


def seg_dist(p, a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)
    t = min(max(t, 0.0), 1.0)
    return math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy)


def on_arc(p, frm, to):
    dx, dy = p[0] - ARC_C[0], p[1] - ARC_C[1]
    ang = math.degrees(math.atan2(dy, dx)) % 360.0
    within = frm <= ang <= to if frm <= to else (ang >= frm or ang <= to)

    def cap(deg):
        r = math.radians(deg)
        e = (ARC_C[0] + ARC_R * math.cos(r), ARC_C[1] + ARC_R * math.sin(r))
        return (p[0] - e[0]) ** 2 + (p[1] - e[1]) ** 2 <= ARC_W * ARC_W

    return (within and abs(math.hypot(dx, dy) - ARC_R) <= ARC_W) or cap(frm) or cap(to)


def sample(x, y):
    """Colour at unit coords, or None outside the rounded square."""
    r = 0.22
    cx = min(max(x, r), 1 - r)
    cy = min(max(y, r), 1 - r)
    if (x - cx) ** 2 + (y - cy) ** 2 > r * r:
        return None
    p = (CROP[0] + x * CROP[1], CROP[0] + y * CROP[1])
    if (p[0] - 75.52) ** 2 + (p[1] - 53.56) ** 2 <= 1.62 * 1.62:
        return BG
    if on_arc(p, 135.0, 355.0) or any(seg_dist(p, a, b) <= 1.44 for a, b in ARROWS):
        return (255.0, 255.0, 255.0)
    if on_arc(p, 355.0, 45.0):
        k = 0x52 / 255.0
        return tuple(c * (1 - k) + 255.0 * k for c in BG)
    return BG


def render(size, ss=4):
    rows = []
    for j in range(size):
        row = bytearray()
        for i in range(size):
            acc = [0.0, 0.0, 0.0]
            n = 0
            for sj in range(ss):
                for si in range(ss):
                    c = sample((i + (si + 0.5) / ss) / size, (j + (sj + 0.5) / ss) / size)
                    if c:
                        acc = [acc[k] + c[k] for k in range(3)]
                        n += 1
            if n:
                row += bytes([round(acc[k] / n) for k in range(3)] + [n * 255 // (ss * ss)])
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
