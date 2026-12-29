"""Rebuild the three Prehistoric Plaza areas from assets/plaza.

Run python3 tools/pack_plaza.py to update assets/mike/maps.bin in place.
The existing tile metadata and all other worlds are copied byte for byte.
"""

import math
import struct
import sys
from pathlib import Path


ASSETS = Path(__file__).resolve().parents[1] / "assets"
MAPS = ASSETS / "mike/maps.bin"
AREAS = ("basin", "river", "delta")
BRUSHES = {".": 985, "~": 649, "T": 825, "s": 22, "H": 943, "F": 1136}
OBJECTS = {
    "caveman": 0, "ambush": 1, "bunny": 3, "triceratops": 4,
    "turtle": 5, "plant": 6, "egg": 7, "hatchling": 8, "rex": 9,
    "food": 15, "key": 19, "spawn": 29, "gate": 31, "weapon": 33,
    "power": 34, "lock": 55,
}


def records(path):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        fields = line.partition("#")[0].split()
        if fields:
            yield f"{path}:{number}", fields


def floor(path, tile_count):
    lines = records(path)
    _, dimensions = next(lines, (path, []))
    if len(dimensions) != 2:
        raise ValueError(f"{path}: expected width and height")
    width, height = map(int, dimensions)
    if not (2 <= width <= 65535 and 2 <= height <= 65535):
        raise ValueError(f"{path}: invalid dimensions")
    tiles = []
    for y in range(height):
        where, fields = next(lines, (path, []))
        if not fields or fields[0] != str(y):
            raise ValueError(f"{where}: expected floor row {y}")
        for token in fields[1:]:
            run, star, brush = token.rpartition("*")
            count = int(run) if star else 1
            tile = BRUSHES[brush] if brush in BRUSHES else int(brush)
            if not (1 <= count <= width and 0 <= tile < tile_count):
                raise ValueError(f"{where}: invalid brush {token}")
            tiles.extend([tile] * count)
        if len(tiles) != (y + 1) * width:
            raise ValueError(f"{where}: expected {width} tiles")

    directions = bytearray(width * height)
    tunnels = []
    for where, fields in lines:
        if fields[0] == "track":
            x, y, direction = map(int, fields[1:])
            if not (0 <= x < width and 0 <= y < height and 0 <= direction <= 10):
                raise ValueError(f"{where}: invalid track")
            directions[y * width + x] = direction
        elif fields[0] == "tunnel":
            x, y, rows, skull = map(int, fields[1:])
            if not (0 <= x <= width - 2 and 0 <= y < y + rows <= height and skull in (0, 1)):
                raise ValueError(f"{where}: invalid tunnel")
            tunnels.append(struct.pack(">HHHB", x, y, rows, skull))
        else:
            raise ValueError(f"{where}: unknown directive {fields[0]}")
    return width, height, struct.pack(f">{len(tiles)}H", *tiles), directions, tunnels


def objects(path, width, height):
    items = []
    spawns = 0
    for where, fields in records(path):
        if len(fields) < 3:
            raise ValueError(f"{where}: expected kind, east, south")
        kind, east, south, *params = fields
        x, y = round(float(east) * 32), round(float(south) * 32)
        if kind not in OBJECTS or not (0 <= x < width * 32 and 0 <= y < height * 32):
            raise ValueError(f"{where}: unknown object or position outside map")
        args = list(map(int, params))
        if len(args) > 4 or any(not 0 <= arg <= 255 for arg in args):
            raise ValueError(f"{where}: expected up to four byte parameters")
        items.append(struct.pack(">iiH4s", x, y, OBJECTS[kind], bytes(args)))
        spawns += kind == "spawn"
    if spawns != 1:
        raise ValueError(f"{path}: expected one player spawn")
    return items


def cross(a, b, p):
    return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])


def simple_polygon(points):
    """Check a single closed ring. Separate rings can share edges."""
    if len(points) < 3 or len(set(points)) != len(points):
        return False
    edges = list(zip(points, points[1:] + points[:1]))
    if not sum(cross(points[0], a, b) for a, b in edges):
        return False
    for i, (a, b) in enumerate(edges):
        for c, d in edges[i + 2:]:
            if a == d:  # First and last edges are adjacent.
                continue
            # Reject disjoint bounding boxes before testing for a crossing.
            if any(max(u, v) < min(w, z) or max(w, z) < min(u, v) for u, v, w, z in zip(a, b, c, d)):
                continue
            if cross(a, b, c) * cross(a, b, d) <= 0 and cross(c, d, a) * cross(c, d, b) <= 0:
                return False
    return True


def terrain(path, width, height):
    contours, props = [], []
    names = set()
    for where, fields in records(path):
        if len(fields) < 3:
            raise ValueError(f"{where}: incomplete terrain record")
        kind, name, *args = fields
        if kind == "prop":
            if name not in ("rock", "palm", "bush", "spikes", "arch", "fossil", "fern", "spire", "bloom"):
                raise ValueError(f"{where}: unknown model {name}")
            label = name.encode("ascii")
            values = list(map(float, args))
            if len(values) != 5 or not all(map(math.isfinite, values)) or values[3] <= 0:
                raise ValueError(f"{where}: invalid prop {name}")
            if not (0 <= values[0] < width and 0 <= values[1] < height):
                raise ValueError(f"{where}: prop outside map")
            props.append(bytes([len(label)]) + label + struct.pack(">5f", *values))
            continue
        if kind not in ("mesa", "ledge") or name in names:
            raise ValueError(f"{where}: unknown contour type or duplicate name {name}")
        names.add(name)
        z = float(args[0])
        points = [tuple(map(float, token.split(","))) for token in args[1:]]
        if not math.isfinite(z) or any(len(p) != 2 or not all(map(math.isfinite, p)) for p in points):
            raise ValueError(f"{where}: invalid coordinates for {name}")
        if z <= 0 or any(not (0 <= x <= width and 0 <= y <= height) for x, y in points):
            raise ValueError(f"{where}: invalid height or outline outside map")
        if not simple_polygon(points):
            raise ValueError(f"{where}: degenerate or self-intersecting outline {name}")
        header = struct.pack(">BfH", kind == "mesa", z, len(points))
        contours.append(header + b"".join(struct.pack(">ff", *p) for p in points))
    return contours, props


def pack_area(base, tile_count):
    w, h, tiles, directions, tunnels = floor(base.with_suffix(".floor"), tile_count)
    items = objects(base.with_suffix(".objects"), w, h)
    contours, props = terrain(base.with_suffix(".terrain"), w, h)
    header = struct.pack(">HHH", w, h, len(items))
    extra = struct.pack(">4sHHH", b"PLZ1", len(contours), len(props), len(tunnels))
    return header + tiles + directions + b"".join(items) + extra + b"".join(contours + props + tunnels)


def areas(table):
    tile_count = (len(table) - 2) // 8
    return [pack_area(ASSETS / "plaza" / name, tile_count) for name in AREAS]


def pack(sections):
    # THM1 stores big-endian offsets to four sections per world (metadata
    # and three areas), then one end offset.
    offsets = [4 + 4 * (len(sections) + 1)]
    for section in sections:
        offsets.append(offsets[-1] + len(section))
    return b"THM1" + struct.pack(f">{len(offsets)}I", *offsets) + b"".join(sections)


def repack(data):
    directory = struct.Struct(">4s21I")
    magic, *offsets = directory.unpack_from(data)
    if magic != b"THM1" or offsets[0] != directory.size or offsets[-1] != len(data) or any(
        a >= b for a, b in zip(offsets, offsets[1:])
    ):
        raise ValueError("Invalid THM1 map directory")
    sections = [data[a:b] for a, b in zip(offsets, offsets[1:])]
    sections[1:4] = areas(sections[0])
    return pack(sections)


if __name__ == "__main__":
    try:
        MAPS.write_bytes(repack(MAPS.read_bytes()))
    except (OSError, ValueError, struct.error) as error:
        sys.exit(str(error))
