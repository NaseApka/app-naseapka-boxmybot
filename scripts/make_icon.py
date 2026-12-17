#!/usr/bin/env python3
"""Makes the Windows and macOS icons from assets/media/app.png (template-rust-desktop SPEC.md
§Ikona appky).

Called by scripts/build.rs (icon of the binary) and Makefile (icon of the
installer, macOS bundle):
`python3 scripts/make_icon.py assets/media/app.png <out.ico|out.icns>`
"""

from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path

SIZES = (256, 128, 64, 48, 32, 24, 16)
# Entry type in the .icns file -> size in pixels.
ICNS_TYPES = ((b"ic11", 32), (b"ic12", 64), (b"ic07", 128), (b"ic13", 256), (b"ic08", 256), (b"ic14", 512), (b"ic09", 512))
PNG_MAGIC = b"\x89PNG\r\n\x1a\n"


class IconError(Exception):
    pass


def read_png(data: bytes) -> tuple[int, bytes]:
    """Side and RGBA pixels of a square 8-bit RGBA PNG."""
    if not data.startswith(PNG_MAGIC):
        raise IconError("není to PNG")
    pos, header, packed = len(PNG_MAGIC), b"", b""
    while pos + 8 <= len(data):
        length, kind = struct.unpack(">I4s", data[pos : pos + 8])
        body = data[pos + 8 : pos + 8 + length]
        if kind == b"IHDR":
            header = body
        elif kind == b"IDAT":
            packed += body
        pos += length + 12
    width, height, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", header)
    if (depth, color, interlace) != (8, 6, 0):
        raise IconError("musí být RGBA, 8 bitů na kanál, bez prokládání")
    if width != height or width < SIZES[0]:
        raise IconError(f"musí být čtverec aspoň {SIZES[0]} × {SIZES[0]} px, je {width} × {height}")
    raw, stride = zlib.decompress(packed), width * 4
    if len(raw) != (stride + 1) * height:
        raise IconError("poškozená obrazová data")
    out, above = bytearray(), bytearray(stride)
    for y in range(height):
        start = y * (stride + 1)
        row = bytearray(raw[start + 1 : start + 1 + stride])
        unfilter(raw[start], row, above)
        out += row
        above = row
    return width, bytes(out)


def unfilter(kind: int, row: bytearray, above: bytearray) -> None:
    for i in range(len(row)):
        left = row[i - 4] if i >= 4 else 0
        up = above[i]
        if kind == 0:
            return
        if kind == 1:
            guess = left
        elif kind == 2:
            guess = up
        elif kind == 3:
            guess = (left + up) // 2
        elif kind == 4:
            corner = above[i - 4] if i >= 4 else 0
            base = left + up - corner
            guess = min((left, up, corner), key=lambda value: abs(base - value))
        else:
            raise IconError("neznámý filtr řádku")
        row[i] = (row[i] + guess) & 255


def shares(side: int, size: int) -> list[list[tuple[int, float]]]:
    """Which source pixels, and how much of each, make up one target pixel."""
    step = side / size
    result = []
    for target in range(size):
        start, end = target * step, (target + 1) * step
        result.append(
            [
                (source, min(end, source + 1) - max(start, source))
                for source in range(int(start), min(side, int(end) + 1))
                if min(end, source + 1) > max(start, source)
            ]
        )
    return result


def resize(side: int, pixels: bytes, size: int) -> bytes:
    """Average over the covered area, colours weighted by opacity."""
    if side == size:
        return pixels
    parts, out = shares(side, size), bytearray()
    for rows in parts:
        for columns in parts:
            red = green = blue = alpha = area = 0.0
            for y, height in rows:
                for x, width in columns:
                    at = (y * side + x) * 4
                    weight = height * width
                    opacity = weight * pixels[at + 3]
                    red += pixels[at] * opacity
                    green += pixels[at + 1] * opacity
                    blue += pixels[at + 2] * opacity
                    alpha += opacity
                    area += weight
            if alpha:
                out += bytes(round(value / alpha) for value in (red, green, blue))
                out.append(round(alpha / area))
            else:
                out += b"\0\0\0\0"
    return bytes(out)


def png_image(size: int, pixels: bytes) -> bytes:
    def chunk(kind: bytes, body: bytes) -> bytes:
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    rows = b"".join(b"\0" + pixels[y * size * 4 : (y + 1) * size * 4] for y in range(size))
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return PNG_MAGIC + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")


def bmp_image(size: int, pixels: bytes) -> bytes:
    """Bottom-up BGRA plus the (unused, all zero) 1-bit mask."""
    mask = b"\0" * ((size + 31) // 32 * 4 * size)
    body = bytearray()
    for y in reversed(range(size)):
        for x in range(size):
            red, green, blue, alpha = pixels[(y * size + x) * 4 : (y * size + x) * 4 + 4]
            body += bytes((blue, green, red, alpha))
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, len(body) + len(mask), 0, 0, 0, 0)
    return header + bytes(body) + mask


def make_icon(data: bytes) -> bytes:
    side, pixels = read_png(data)
    # The largest one as PNG, smaller ones as BMP: every Windows tool reads that.
    images = []
    for size in SIZES:
        scaled = resize(side, pixels, size)
        images.append((size, png_image(size, scaled) if size == 256 else bmp_image(size, scaled)))
    directory, offset = struct.pack("<HHH", 0, 1, len(images)), 6 + 16 * len(images)
    for size, image in images:
        directory += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(image), offset)
        offset += len(image)
    return directory + b"".join(image for _, image in images)


def make_icns(data: bytes) -> bytes:
    side, pixels = read_png(data)
    # Never enlarged: macOS scales the largest image itself.
    images = {size: png_image(size, resize(side, pixels, size)) for _, size in ICNS_TYPES if size <= side}
    body = b"".join(
        kind + struct.pack(">I", 8 + len(images[size])) + images[size] for kind, size in ICNS_TYPES if size in images
    )
    return b"icns" + struct.pack(">I", 8 + len(body)) + body


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    source, target = Path(sys.argv[1]), Path(sys.argv[2])
    make = make_icns if target.suffix == ".icns" else make_icon
    try:
        target.write_bytes(make(source.read_bytes()))
    except (IconError, OSError, struct.error, zlib.error) as error:
        print(f"CHYBA: ikona {source}: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
