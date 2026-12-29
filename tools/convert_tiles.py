"""Pack Mighty Mike's indexed terrain art, color masks and animation sequences.

Usage: python3 tools/convert_tiles.py path/to/MightyMike/Data
See assets/mike/CREDITS.md and LICENSE.md for attribution and licensing.
"""

import struct
import sys
import zlib
from pathlib import Path

from convert_maps import WORLDS
from convert_sprites import palette, png_chunk, unpack_shapes


# 64x64 cells of 32px. Each world occupies 12 rows (768 image slots).
# The bottom of the texture holds one animation table per world. These
# tables let the vertex shader animate static mesh batches without uploads.
SIZE = 2048
TILE = 32
SLOTS = 768
DIRECTORY = 1920


def pack_world(rows, world, data, colors):
    def numbers(offset):
        length, = struct.unpack_from(">H", data, offset)
        return struct.unpack_from(f">{length}H", data, offset + 2)

    graphics, translation, _, _, animations, mask = struct.unpack_from(">6I", data, 6)
    count, = struct.unpack_from(">H", data, graphics)
    images = numbers(translation)
    if count > SLOTS or max(images) >= count or graphics + 2 + count * TILE**2 != translation:
        raise ValueError(f"{WORLDS[world]}: invalid terrain image table")

    # Retain even transparent colors. Only tiles with pixel priority need
    # a mask, so the same image can also serve as an opaque floor texture.
    pixels = colors.copy()
    for index in numbers(mask):
        pixels[index] = pixels[index][:3] + b"\0"
    start = graphics + 2
    for image in range(count):
        y, x = divmod(image + world * SLOTS, SIZE // TILE)
        x *= TILE * 4
        for line in range(TILE):
            rows[y * TILE + line][x:x + TILE * 4] = b"".join(pixels[i] for i in data[start:start + TILE])
            start += TILE

    # One RGBA record per physical tile: speed divisor, frame count and
    # little-endian first frame offset. Each animation frame indexes an
    # image in this world, using two bytes to support all 768 possible IDs.
    directory = rows[DIRECTORY + world * 2]
    frames = rows[DIRECTORY + world * 2 + 1]
    total, = struct.unpack_from(">H", data, animations)
    pos = animations + 2
    cursor = 0
    for _ in range(total):
        speed, base, size = struct.unpack_from(">3H", data, pos + 16)
        sequence = struct.unpack_from(f">{size}H", data, pos + 22)
        pos += 22 + size * 2
        if images[base] == 0:  # unused source clips point at an empty tile
            continue
        if not speed or not 1 <= size <= 255 or cursor + size > SIZE:
            raise ValueError(f"{WORLDS[world]}: invalid animation")
        struct.pack_into("<BBH", directory, images[base] * 4, 1 + 256 // speed, size, cursor)
        for tile in sequence:
            struct.pack_into("<H", frames, cursor * 4, images[tile])
            cursor += 1


def convert(source):
    colors = palette(source)
    rows = [bytearray(SIZE * 4) for _ in range(SIZE)]
    for world, name in enumerate(WORLDS):
        data = unpack_shapes(source / f"Maps/{name}.tileset")
        pack_world(rows, world, data, colors)
    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    scanlines = b"".join(b"\0" + row for row in rows)
    target = Path(__file__).resolve().parents[1] / "assets/mike/tiles.png"
    target.write_bytes(b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", header)
                       + png_chunk(b"IDAT", zlib.compress(scanlines, 9)) + png_chunk(b"IEND", b""))


if __name__ == "__main__":
    convert(Path(sys.argv[1]))
