# Prehistoric Plaza

These three areas are editable sources for Tiny Hero. Basin is area 1, River is area 2 and Delta is area 3. Their route landmarks, ground paint and object placements were traced from the supplied maps. The cliffs, terraces and summit decorations were laid out by hand. Rebuilding the Plaza only requires Python 3 and the existing media pack.

From the project root, edit an area and run

```sh
python3 -B tools/pack_plaza.py
cargo test --locked --workspace
cargo run --locked -- --world 1 --area 1
```

The packer replaces just these three area records in `assets/mike/maps.bin`. It keeps the tile library and other worlds intact. The browser build copies this file into `html/dist`, so rerun `./html/build.sh` after edits.

## Sculpting

Units are tiles. X increases east, Y increases south and Z points up. All text files accept blank lines and comments starting with `#`.

```text
mesa Bluff 2.4 10,10 16,10 20,14 20,20 10,20
ledge Crest 3.8 12,12 15,12 17,14 17,16 12,16
prop palm 14 14 3.8 1.15 -0.3
```

* A `mesa` has a unique name, a top elevation and an ordered outline. Either winding works. The last point connects back to the first. Keep each outline simple, with enough room for a 0.16 tile shoulder. A long diagonal needs only its two endpoints. The same edge blocks movement and guides sliding.
* A `ledge` adds a higher terrace inside the base footprint. Its elevation is absolute. It leaves the base collision unchanged. Split complex peaks into several overlapping terraces of different heights. Keep walkable stairs on the floor layer.
* A `prop` takes a model, X, Y, absolute Z at its foot, scale and rotation in radians. Models include `palm`, `fern`, `bush`, `bloom`, `rock`, `spikes`, `spire`, `arch` and `fossil`. These are decorative. Keep the base on the flat part of its supporting terrace or on the ground. The mesh test checks each anchor against the rendered caps.

In `basin.terrain`, try changing the corners of Prow over the Wishbone bend. To change the playable edge below, edit Wishbone itself. Preserve the two-unit gap at the tunnel from (104,91) to (106,95).

## Floor and encounters

Each `.floor` starts with width and height, followed by numbered rows. A token paints one brush and `5*.` paints five soil cells. The shorthand brushes are `.` for soil, `s` for sand, `~` for river and `T` for tar. Integers reference the Plaza tile library, including vegetation, stepping stones and stair runs.

Paint sand paths with `s` all the way to their edges. The renderer blends each brush with its eight neighbors at the same elevation, including across chunk boundaries. It shapes corners automatically and adds a softer dust edge at the foot of mesas.

Use `H` for the tall green hedge and `F` for the lower flowering bed. Both block movement on the painted cell. A brush joins matching neighbors to the north, east, south and west. For example, `4*H 2*. 3*H` leaves a two-tile opening between two runs. Corners, end caps and junctions are automatic, including across chunk boundaries. Paint only the footprint. The 3D leaves and their shadows extend beyond it.

Paint the full liquid footprint with `~` or `T`. The engine builds sloping banks automatically and checks swimming and tar contact against their wet edges. The stepping stone cluster uses 748 and 749 above 768 and 769. All four cells let Pete walk and shoot over the river.

After the rows, `track X Y direction` marks a path cell. A `tunnel X Y rows skull` covers a two-tile-wide passage starting at its northwest corner and extending south. Use 1 for a skull above the entrance or 0 for a plain arch.

Keep the floor clear and draw each side of the passage as a single straight mesa edge at X and X + 2. Both edges must end at the southern entrance at Y + rows. The roof joins the inset shoulders of those edges at their respective summit heights. For a dead end, connect the sides across the back at Y. For a through passage, leave the north end open. To flare that exit, turn both sides outward at Y + 1 and draw one diagonal on each bank toward the north.

Each `.objects` row has a kind, X, Y and up to four optional byte parameters. Positions are snapped to 1/32 tile. Keep exactly one spawn, retain matching gate and lock parameters, and check the rescue routes after moving keys or bunnies.

The area data adapts Mighty Mike under [CC BY-NC-SA 4.0](../mike/LICENSE.md). See the [credits and change notes](../mike/CREDITS.md).
