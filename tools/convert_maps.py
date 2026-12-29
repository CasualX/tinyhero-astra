"""Repack the supplied Mighty Mike map layers, object records and tile metadata.

Usage: python3 tools/convert_maps.py path/to/MightyMike/Data
See assets/mike/CREDITS.md and LICENSE.md for attribution and licensing.
"""

import struct
import sys
from pathlib import Path

import pack_plaza
from convert_sprites import unpack_shapes


WORLDS = ("jurassic", "candy", "fairy", "clown", "bargain")


def unpack_map(path):
    raw = path.read_bytes()
    size, mode = struct.unpack_from(">II", raw)
    if mode != 6:
        raise ValueError(f"{path}: unsupported compression {mode}")
    # High bit selects a run of one repeated two-byte word.
    data = bytearray()
    pos = 8
    while pos < len(raw):
        tag = raw[pos]
        pos += 1
        count = (tag & 127) + 1
        if tag & 128:
            data.extend(raw[pos:pos+2] * count)
            pos += 2
        else:
            data.extend(raw[pos:pos+count*2])
            pos += count * 2
    # Odd-sized layers (clown area 3) have one padding byte.
    if len(data) != size + size % 2 or pos != len(raw):
        raise ValueError(f"{path}: invalid map length {len(data)} / {size}")
    return data


def layers(path):
    data = unpack_map(path)
    grid, objects, alt = struct.unpack_from(">III", data, 2)
    width, height = struct.unpack_from(">HH", data, grid)
    cells = width * height
    count, = struct.unpack_from(">H", data, objects)
    tiles = data[grid+4:grid+4+cells*2]
    items = data[objects+2:objects+2+count*14]
    directions = data[alt:alt+cells] if alt else bytes(cells)
    if (len(tiles), len(items), len(directions)) != (cells*2, count*14, cells):
        raise ValueError(f"{path}: incomplete layers")
    return width, height, tiles, directions, items


def metadata(path):
    data = unpack_shapes(path)
    graphics, translation, attributes = struct.unpack_from(">III", data, 6)
    images, = struct.unpack_from(">H", data, graphics)
    count, = struct.unpack_from(">H", data, translation)
    if count != struct.unpack_from(">H", data, attributes)[0]:
        raise ValueError(f"{path}: inconsistent tileset tables")
    result = bytearray(struct.pack(">H", images))
    for index in range(count):
        ref = translation + 2 + 2 * index
        attr = attributes + 2 + 8 * index
        # Physical image index, collision flags, signed parameter and two bytes.
        result.extend(data[ref:ref+2])
        result.extend(data[attr:attr+6])
    return result


def convert(source):
    sections = []
    for world in WORLDS:
        table = metadata(source / f"Maps/{world}.tileset")
        sections.append(table)
        if world == "jurassic":
            sections.extend(pack_plaza.areas(table))
            continue
        for area in range(1, 4):
            path = source / f"Maps/{world}.map-{area}"
            width, height, tiles, directions, items = layers(path)
            header = struct.pack(">HHH", width, height, len(items) // 14)
            sections.append(header + tiles + directions + items)
    pack_plaza.MAPS.write_bytes(pack_plaza.pack(sections))


if __name__ == "__main__":
    convert(Path(sys.argv[1]))
