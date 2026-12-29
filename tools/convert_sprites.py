"""Convert the supplied Mighty Mike Data directory to a Tiny Hero RGBA sprite atlas.

Usage: python3 tools/convert_sprites.py path/to/MightyMike/Data
Only the game art is used. See the accompanying license and attribution.
"""

from functools import cache
import struct
import sys
import zlib
from pathlib import Path


def unpack_shapes(path):
    raw = path.read_bytes()
    size, mode = struct.unpack_from(">II", raw)
    if mode != 0:
        raise ValueError(f"{path}: unsupported compression {mode}")
    # PackBits variant where -128 encodes a run of 129.
    data = bytearray()
    pos = 8
    while len(data) < size:
        count = struct.unpack_from("b", raw, pos)[0]
        pos += 1
        if count < 0:
            data.extend([raw[pos]] * (1 - count))
            pos += 1
        else:
            data.extend(raw[pos:pos + count + 1])
            pos += count + 1
    if len(data) != size:
        raise ValueError(f"{path}: invalid decompressed size")
    return data


def offsets(data, base, field):
    """Read an offset table whose entries are relative to the enclosing record."""
    pos = base + struct.unpack_from(">i", data, base + field)[0]
    count = struct.unpack_from(">H", data, pos)[0]
    return [base + n for n in struct.unpack_from(f">{count}i", data, pos + 2)]


def animations(data, base):
    # Extract the frame references. Simulation ticks supply the actual timing.
    for pos in offsets(data, base, 6):
        commands = data[pos + 1:pos + 1 + 4 * data[pos]]
        yield [n for op, n in struct.iter_unpack(">HH", commands) if op == 1]


def frames(data, base):
    for pos in offsets(data, base, 2):
        width, height, x, y, image, mask = struct.unpack_from(">HHhhii", data, pos)
        size = width * height
        yield (width, height, x, y, data[base + image:base + image + size],
               data[base + mask:base + mask + size])


def palette(source):
    # The shape files omit the colors. The game's border uses the gameplay CLUT.
    tga = (source / "Images/border.tga").read_bytes()
    if tga[:8] != bytes([0, 1, 9, 0, 0, 0, 1, 24]):
        raise ValueError("Expected an indexed border image with 256 24-bit entries")
    return [bytes((r, g, b, 255)) for b, g, r in struct.iter_unpack("BBB", tga[18:786])]


def png_chunk(tag, chunk):
    return struct.pack(">I", len(chunk)) + tag + chunk + struct.pack(">I", zlib.crc32(tag + chunk))


SIZE = 2048


def write_png(path, rows):
    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    scanlines = b"".join(b"\0" + row for row in rows)
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", header)
                     + png_chunk(b"IDAT", zlib.compress(scanlines, 9)) + png_chunk(b"IEND", b""))


def convert(source):
    colors = palette(source)
    strips = []
    offsets_y = {}

    @cache
    def load(file):
        return unpack_shapes(source / f"Shapes/{file}.shapes")

    def add(name, file, shape, clips=(), *, idle=(), fixed=(), full_clip=None, shadow=False, centered=False, grounded=False, keep_offset=False):
        """One strip holds equally long cycles for all facings, clockwise from east."""
        data = load(file)
        base = offsets(data, 0, 4)[shape]
        anim = list(animations(data, base))
        images = list(frames(data, base))
        sequence = anim[full_clip] if full_clip is not None else list(fixed)
        if clips:
            # Keep full walk cycles for two-sided actors. More facings
            # share a row, so those clips are sampled at most four times.
            count = min(8 if len(clips) <= 2 else 4, *(len(anim[index]) for index in clips))
            for i, index in enumerate(clips):
                cycle = anim[index]
                # Sample the entire cycle, including the return swing of ping-pong clips.
                sequence.extend(cycle[n * len(cycle) // count] for n in range(count))
                if idle:
                    sequence.append(anim[idle[i]][0])
        else:
            count = len(sequence)
        if not sequence:
            raise ValueError(f"{name}: missing animation")

        # Use the shape's own origin so walking and recoil stay aligned.
        # The masks also remove the word-alignment padding in the source files.
        cells = []
        for n in sequence:
            w, _, dx, dy, pixels, mask = images[n]
            points = [(j % w, j // w, pixels[j]) for j, v in enumerate(mask) if not v]
            if name == "HAT":
                # The wand and projected shadow below the hat are floor props.
                points = [p for p in points if p[1] + dy < 0]
            if name in ("HAT_BUNNY", "HAT_BUNNY_LEFT"):
                # The airborne rabbit must leave its dithered shadow on the floor.
                points = [p for p in points if p[1] + dy < -14 or p[2] != 255]
            if shadow or grounded:
                # The lower section of these records stores a black shadow.
                # The 3D scene needs only the upper sprite, aligned to its
                # own center instead of its projected position on the floor.
                last = max(y for _, y, color in points if color != 255)
                if max(y for _, y, _ in points) - last > 2:
                    points = [p for p in points if p[1] <= last]
            if grounded:
                # The spring stays planted at its authored X pivot. The original
                # dithered shadow changes height as it bobs, so align the base
                # of the visible spring with the engine's ground shadow.
                dy = -max(y for _, y, _ in points)
            elif shadow or centered:
                dx = -(max(x for x, _, _ in points) + 1) // 2
                dy = -(max(y for _, y, _ in points) + 1) // 2
            cells.append([(x + dx, y + dy, color) for x, y, color in points])

        # Treat gates and other off-center records uniformly. Extents are
        # shared across all frames of a strip, preserving the original pivot.
        xs, ys, _ = zip(*(point for cell in cells for point in cell))
        left, right, low, high = min(xs), max(xs) + 1, min(ys), max(ys) + 1
        if name in ("HAT_BUNNY", "HAT_BUNNY_LEFT"):
            # Separate rows share the pivot even on the widest carrot swing.
            left, right, low, high = -55, 55, -89, 2
        if idle and file == "main":
            left, right, low, high = -25, 25, -73, 3
        if keep_offset:
            # Preserve the pivot for effects that extend below the ground or waterline.
            offsets_y[name] = high
        strips.append((name, cells, left, low, right-left, high-low,
                       count + bool(idle), len(clips) or 1))

    add("WALK", "main", 0, (1, 2, 3, 0), idle=(5, 6, 7, 4))
    add("LIFTOFF", "main", 0, (13,))
    add("EXHAUST", "main", 0, (14,))
    aim = (2, 3, 4, 5, 6, 7, 0, 1)
    add("AIM", "main", 0, [15+i for i in aim], idle=[23+i for i in aim])
    add("THROW", "main", 0, (33, 35, 37, 31))
    add("THROW_STILL", "main", 0, (41, 43, 45, 39))
    add("SWIM", "main", 0, (48, 49, 50, 47), keep_offset=True)
    # All four water hit clips play the same four frames three times.
    add("WATER_HURT", "main", 0, fixed=range(91, 95), keep_offset=True)
    add("WATER_DEATH", "main", 0, (51,), keep_offset=True)
    add("SPLASH", "main", 8, (0,), keep_offset=True)
    add("FROG", "fairy2", 2, (5, 6, 7, 4), idle=(1, 2, 3, 0), shadow=True)
    add("BUNNY", "main", 4, (0,))
    add("COIN", "main", 1, fixed=range(12))
    add("HEART", "infobar", 2, fixed=(2,))
    add("KEY_MARK", "main", 9, fixed=range(6))

    add("SPEECH", "main", 5, fixed=range(9))

    # Jurassic
    add("CAVEMAN", "jurassic1", 0, (0, 1))
    add("TRICERATOPS", "jurassic1", 1, (2, 3))
    add("TURTLE", "jurassic1", 4, (1, 2, 3, 0))
    add("PLANT", "jurassic2", 0, (1,))
    add("EGG", "jurassic2", 1, fixed=(0, 1, 0, 2))
    add("HATCHLING", "jurassic2", 1, (3, 2))
    add("BABY_DINO", "jurassic2", 2, fixed=(2, 3, 4, 1))
    add("REX", "jurassic2", 3, (0, 1))

    # Candy
    add("PLATFORM", "candy1", 0, (0,))
    add("CHOCOLATE", "candy1", 2, (1,))
    add("GINGERBREAD", "candy1", 3, (0, 2))
    add("GUMMY", "candy2", 0, (0, 1))
    add("TINY_GUMMY", "candy2", 0, (2, 3))
    add("CARAMEL", "candy2", 2, (4, 5))
    add("GUMBALL", "candy2", 3, (0,))
    add("LEMON", "candy2", 4, (0,))
    add("MINT", "candy2", 6, (0,))

    # Fairy
    add("WITCH", "fairy1", 0, (0, 1))
    add("DRAGON", "fairy1", 1, (0, 1))
    add("GIANT", "fairy1", 2, (1,))
    add("WOLF", "fairy1", 3, (0, 1))
    add("MUFFET", "fairy1", 4, (0,))
    add("MUFFET_SCARE", "fairy1", 4, (1,))
    add("SPIDER", "fairy2", 0, (1, 0, 3, 2))
    add("APPLE", "fairy2", 1, fixed=(0, 0, 0, 6), centered=True)
    add("SOLDIER", "fairy2", 3, (0, 3, 1, 2))

    # Clown
    add("CLOWN", "clown1", 0, (0, 1))
    # The last command of the launch clip references the first rabbit
    # drawing. Only the spawned actor should display it.
    add("HAT", "clown1", 1, fixed=range(8))
    add("HAT_BUNNY", "clown1", 1, fixed=range(8, 22))
    add("HAT_BUNNY_LEFT", "clown1", 1, fixed=range(22, 36))
    add("JACK", "clown2", 0, fixed=range(7), grounded=True)
    add("FLOWER", "clown2", 1, (0, 1))
    add("STAR", "clown2", 3, fixed=range(5))
    add("CAR", "clown2", 6, (1, 2, 3, 0))
    add("MINI_CLOWN", "clown2", 6, (9, 11))

    # Games Gallery
    add("BATTERY", "bargain1", 0, (7, 2, 4, 0, 6, 3, 5, 1))
    add("SLINKY", "bargain1", 2, (1, 2, 3, 0))
    add("EIGHT_BALL", "bargain1", 3, (0,))
    add("SHIP", "bargain1", 4, aim)
    add("SHIP_POWER", "bargain1", 4, (8,))
    add("ROBOT", "bargain2", 0, (2, 0, 3, 1))
    add("DOG", "bargain2", 1, (0, 1))
    add("TOP", "bargain2", 4, (0,))
    add("HYDRANT", "bargain2", 5, (1,))
    add("RACE_CAR", "bargain2", 6, [i * 2 for i in aim], centered=True)

    # The different worlds each supply their own keys, food and gate art.
    for world, food, key, gate in [
        ("jurassic", 4, 5, (2, 6, 5)),
        ("candy", 5, 1, (1, 1, 5)),
        ("fairy", 1, 5, (2, 4, 4)),
        ("clown", 4, 5, (2, 2, 7)),
        ("bargain", 1, 3, (2, 2, 2)),
    ]:
        label = world.upper()
        bank, index, length = gate
        add(label + "_KEY", world + "2", key, fixed=range(6))
        add(label + "_FOOD", world + ("1" if world == "bargain" else "2"),
            food, (0, 1))
        add(label + "_GATE", world + str(bank), index, fixed=range(length))

    # Weapon slots differ from the source shape numbers.
    add("WEAPONS", "weapon", 10, range(15))
    add("POWERS", "weapon", 14, range(6))
    add("SHIELD", "weapon", 15, (0,))
    add("BLAST", "weapon", 17, fixed=range(6), keep_offset=True)
    add("DART", "weapon", 0, aim, shadow=True)
    add("CAKE", "weapon", 1, (0,), shadow=True)
    add("OOZIE", "weapon", 2, (0,), shadow=True)
    add("BAND", "weapon", 3, (0,), shadow=True)
    add("PASTE", "weapon", 4, (0, 4, 1, 2), shadow=True)
    add("TRACER", "weapon", 6, fixed=range(3), shadow=True)
    add("DUST", "weapon", 18, (0,), shadow=True)
    add("ROCK", "weapon", 5, (0,), shadow=True)
    add("SEEKER", "weapon", 7, fixed=(5, 6, 7, 6), shadow=True)
    add("ELEPHANT", "weapon", 8, (0,), shadow=True)
    add("PIE", "weapon", 9, aim, shadow=True)
    add("DOUBLE", "weapon", 11, (2, 3, 0, 1), shadow=True)
    add("TRIPLE", "weapon", 12, (2, 3, 0, 1), shadow=True)
    add("FLAME", "weapon", 13, (0,), shadow=True)
    add("ROCKET", "weapon", 16, aim, shadow=True)

    # Enemy missiles, including the rolling wheel and water jet used by traps.
    add("BONE", "jurassic1", 3, fixed=range(12), centered=True)
    add("WHEEL", "jurassic1", 2, (0, 1), shadow=True)
    add("POD", "jurassic2", 0, (2,), centered=True)
    add("CLOWN_PIE", "clown1", 0, (4, 5), centered=True)
    add("SQUIRT", "clown2", 1, (4, 5), centered=True)
    add("BUTTON", "candy1", 3, (1,), centered=True)
    add("CARAMEL_DROP", "candy2", 2, (3,), centered=True)
    add("LEMON_DROP", "candy2", 4, [i + 1 for i in aim], shadow=True)
    add("SMOKE", "weapon", 16, (8,), shadow=True)
    add("WATER_JET", "bargain2", 5, (0,), centered=True)
    # Keep the existing shelves (including the launcher's CSS sprites) stable.
    # The death clip needs its repeated poses in order, without cycle sampling.
    strips.sort(key=lambda s: -s[5])
    add("DEATH", "main", 0, full_clip=12, keep_offset=True)
    pack(strips, colors, offsets_y)


def pack(strips, colors, offsets_y):
    """First-fit shelves. Each clip stays on one row."""
    rows = [bytearray(SIZE * 4) for _ in range(SIZE)]
    layout = ["// Generated by tools/convert_sprites.py", "use super::Strip;", "",
              f"pub const ATLAS_SIZE: i32 = {SIZE};"]
    shelves = []
    floor = 0
    for name, cells, left, low, w, h, count, facings in strips:
        span = w * len(cells)
        if span > SIZE:
            raise ValueError(f"{name}: strip too wide ({span}px)")
        for shelf in shelves:
            if h <= shelf[2] and shelf[0] + span <= SIZE:
                break
        else:
            shelf = [0, floor, h]
            shelves.append(shelf)
            floor += h + 1
            if floor > SIZE:
                raise ValueError(f"{name}: atlas overflow at row {floor}")
        x, y, _ = shelf
        shelf[0] += span + 1
        for i, cell in enumerate(cells):
            for dx, dy, index in cell:
                if not (0 <= dx-left < w and 0 <= dy-low < h):
                    raise ValueError(f"{name}: frame exceeds cell")
                col = 4 * (x + i*w + dx-left)
                rows[y + dy-low][col:col+4] = colors[index]
        layout.append(f"pub(super) const {name}: Strip = Strip::new({x}, {y}, {w}, {h}, {count}, {facings});")

    root = Path(__file__).resolve().parents[1]
    for name, pixels in offsets_y.items():
        layout.append(f"pub(super) const {name}_OFFSET: f32 = {pixels}.0;")
    total = sum(len(strip[1]) for strip in strips)
    layout.extend(["#[cfg(test)]", f"pub(super) const CELL_COUNT: usize = {total};"])
    write_png(root / "assets/mike/atlas.png", rows)
    (root / "crates/play/src/sprites/layout.rs").write_text("\n".join(layout) + "\n")


if __name__ == "__main__":
    convert(Path(sys.argv[1]))
