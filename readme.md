# Tiny Hero

A twin-stick rescue game built in Rust. Rescue 100 bunnies across five
worlds and 15 areas inspired by Mighty Mike. Prehistoric Plaza has its own
[editable area files](assets/plaza/README.md) for terrain, ground and encounters.

| World | Name | Bunnies in areas 1 / 2 / 3 | Watch for |
| --- | --- | --- | --- |
| 1 | Prehistoric Plaza | 5 / 5 / 6 | Hatching eggs, rolling stone wheels and charging triceratops |
| 2 | Candy Cane Lane | 5 / 6 / 7 | Splitting gummies, bouncing mints and caramel ambushes |
| 3 | Fairy Tale Trail | 9 / 7 / 7 | Witches that turn you into a frog, giants and spider swarms |
| 4 | Clowning Around | 6 / 6 / 8 | Clown cars, pie throwers and fast conveyor lanes |
| 5 | Games Gallery | 7 / 6 / 10 | Race cars, ricocheting eight balls and wind-up robots |

Before each area, follow Pete across the miniature world map. Green
check marks show cleared areas and the red marker shows his destination.
Each world's first area also takes you down a toy-store aisle. Both
scenes advance automatically. Fire or tap anywhere to skip the current
scene. Retries take you straight back into play.

Rescue the last bunny and Pete rockets skyward. The bonus panel counts
600 points per bunny and 25 per jawbreaker, up to 300 jawbreakers per
area. Collect 201 in one area to earn one extra heart of maximum health
for the rest of the run, up to eight hearts. Fire or tap to finish the
count early, then fire or tap again to continue.

Keys open matching doors on contact.
Press Tab to see the map, including the remaining bunnies, keys and
locks. Cyan rings mark portal entrances and purple lanes mark conveyors.

Blue jawbreakers scatter from defeated enemies and bounce for four to
five seconds. Run over their shadows to collect them for the area bonus.
You can also rescue a bunny at any point in its hop.

## Autosave

When you advance to a new area, Tiny Hero saves your difficulty, score,
health, extra hearts, spare lives, weapons and ammo. Closing the game
and returning puts you at the start of that area, just like a retry.
The first save is made when you enter Area 1-2. Continuing past the
last area clears the save and starts a fresh run.

* **Browser** — The launcher shows your saved world, area, difficulty
  and score. Press **Continue** to play. To choose a new difficulty,
  select **Start over** and confirm **Erase save**.
* **Desktop** — The opening world map shows where you're continuing
  and advances automatically. Press **R** on that map to start over
  on the same difficulty, then **R** again to erase or **Esc** to cancel.
  During play, **R** still retries the current area.

Each browser stores one save in local storage for this site. Desktop
keeps a separate `tinyhero/save.json` in your user data directory.
Direct starts with `world` or `area` and desktop captures skip autosaving
and leave your existing save alone.

## Weapons

You start with the Suction Cup. It has unlimited ammo (∞) and never
drops from enemies. Pick up other weapons on the map or from defeated
enemies. Some drops only become available in later worlds. New weapons
equip automatically and duplicate pickups refill ammunition. When a
weapon runs out, you return to the Suction Cup.

Switch weapons to briefly see the wheel on the left. Gold marks the
equipped weapon, and each icon shows its remaining ammo. Scroll up or
press Q for the weapon above it, and scroll down or press E for the one
below. With two weapons, either direction selects the same alternative.

* Cake and rock land in an arc and damage a group. Pies fly straight.
* Rubber bands and tracers bounce off obstacles. Heat seekers turn toward enemies.
* The Oozie, toothpaste and flamethrower deliver rapid fire. Flames pierce a crowd.
* Double and triple shots have wider hits. The elephant gun deals heavy
  damage, pixie dust leaves a sparkling trail and rockets pierce armor.

Hold fire to repeat shots. If an enemy deflects a weak hit with blue
sparks, try a stronger weapon.

## Power-ups

Active timers stack under the weapon name. From top to bottom, the bars
show **speed (yellow), shield (green), spaceship (pink) and freeze (blue)**.
Each bar drains independently and disappears when its effect ends.

| Pickup | Look for | Duration | Effect |
| --- | --- | --- | --- |
| Speed boost | Yellow badge | 15 s | Raises running speed from 7.5 to 11 tiles per second on clear ground. |
| Shield | Green badge | 10 s | Blocks hits without hurting enemies. Deadly terrain still costs a life. |
| Spaceship | Flying saucer | 15 s | Fly over hazards and ram enemies, even frozen ones. You can't shoot while piloting. The ship's lights warn you during the last 3 seconds. |
| Freeze | Blue badge | 7 s | Stops enemies. You can still hit them. Incoming shots and RC cars keep moving. |
| Earthquake | Black badge | 4 s | Scatters explosions around the pickup site. Each blast can hit one nearby enemy. |
| Ring of fire | Red badge | One burst | Fires 16 flames in all directions. They can pass through walls on the same level. |
| Extra life | Miniature Pete | Until used | Respawn at the area entrance with full health. The top-right counter shows spare lives, even at zero. |

Enemies can drop any of the five colored badges. Dropped badges and
weapons last six seconds and blink for the last two. Speed and freeze come only
from drops. Extra lives and spaceships are placed on the map, with
ships in areas 5-1 and 5-2. Placed pickups stay until collected.

Teleporting also grants at least 2 seconds of shield. Food restores
two hearts on Easy or Normal and one on Hard. A witch's frog spell
slows Pete and prevents firing for up to 7 seconds. Taking damage
breaks the spell.

## Difficulty

Choose `-d easy`, `-d normal` (the default) or `-d hard`. The browser
accepts the same names in the [difficulty parameter](http://127.0.0.1:8000/?difficulty=hard).

| Mode | Worlds | Starting hearts | Native weapon or suction cup | Other weapons | Keys and armor |
| --- | --- | --- | --- | --- | --- |
| Easy | 1–3 | 5 | 200% | 100% | No locks or armor checks |
| Normal | 1–5 | 4 | 100% | 50% | Enabled |
| Hard | 1–5 | 4 | 50% | 25% | Enabled |

Each limited-ammo weapon holds up to **5 pickups on Easy**, **3 on Normal** or
**2 on Hard**. For example, each Rocket Gun pickup adds 20 rounds, so
its limits are 100, 60 and 40.

Defeated enemies can drop a weapon or a powerup alongside jawbreakers.
The chances are the same on every difficulty. Summoned enemies and
offspring use the first row regardless of their starting health.

| Enemy | Weapon | Powerup |
| --- | ---: | ---: |
| Summoned enemy or offspring | 10% | 5% |
| 1–2 starting HP | 15% | 10% |
| 3–7 starting HP | 20% | 15% |
| 8+ starting HP | 25% | 20% |

Armor checks the weapon's original power before applying either damage
modifier. Damage is tracked in quarter points. Incoming hits cost one
heart on every difficulty. You can still start directly in any world
for testing. On Easy, a direct start past World 3 ends after that world.

## Desktop

Use current stable Rust, a C++ compiler, CMake for SoLoud and a driver
with desktop OpenGL 3.3 support. Linux needs pkg-config and libudev
development headers for gilrs.

```sh
cargo run --locked
cargo run --locked -- -d hard --world 4 --area 2
cargo run --locked -- --difficulty easy
cargo run --locked -- --world 2 --area 2 --capture candy.png
```

The capture command skips the introduction, renders a fixed sequence
in a hidden window and exits.
It still requires a graphical session. For a standalone build run
`cargo build --release --locked` and place the `assets` directory alongside
the executable. Asset lookup also checks the working directory first and
the development workspace last.

## Browser

```sh
rustup target add wasm32-unknown-unknown
./html/build.sh
python3 -m http.server --bind 127.0.0.1 --directory html/dist 8000
```

Open [the game](http://127.0.0.1:8000/) in a WebGL 2 browser. Choose a
difficulty and control scheme, then press **Start game** to enable Web Audio
and begin the intro. Sound and fullscreen controls are available on the
launch screen and while paused. Fullscreen requires browser support.

The launcher suggests a connected standard gamepad, then touch on a
touchscreen, otherwise keyboard and mouse. The selection changes the
binding guide and enables the on-screen pads for Touch. Keyboard, mouse
and gamepad input stay available together.

Links can preselect `difficulty=easy|normal|hard` and
`controls=keyboard|gamepad|touch`. The old `?touch` shortcut still works.
Try [world 5 with touch controls](http://127.0.0.1:8000/?world=5&area=3&touch)
to test the pads on a desktop.

## Controls

| Action | Mouse and keyboard | Standard gamepad | Touch |
| --- | --- | --- | --- |
| Move | WASD | Left stick or D-pad | Left pad |
| Aim and shoot | Hold left click, or use arrow keys | Right stick | Right pad |
| Fire or confirm | Left click or Space | A or right trigger | Push right pad past 25% to fire, tap to confirm |
| Cycle weapon | Q / E or mouse wheel | X / Y | Arrow button |
| Pause or resume | Enter (browser) or Esc | Select | Pause button |
| Toggle area map | Tab | Start or RB | Map button while paused |
| Restart area | R | | Retry on defeat |
| Mute | M | | Speaker button while paused |
| Desktop fullscreen | F11 | | |

Each touch pad responds out to twice its visible radius. You can also start
farther away and slide onto a pad without lifting your thumb. On the right
pad, move your thumb slightly to turn Pete. Firing starts just past a quarter
of the distance from the center to the visible rim. Slide back inside that
radius to keep aiming without shooting, or lift your thumb to stop.

In the browser, use Enter to pause or resume even when fullscreen or
mouse capture intercepts Esc. Enter still confirms intros, rewards and
retries. On desktop, Enter also fires during gameplay.

Switching tabs or leaving the game window pauses play and releases the
mouse. The game stays paused when you return. Press Enter in the browser
or Esc on desktop to resume. An open map stays open.
Closing the map returns to the paused screen. On touch, the pause button
becomes a play button in the same spot. Tap it to resume from either view.

Opening the map, intros, liftoff, rewards and defeat also release the pointer. In a
browser, choose Keyboard for mouse capture. If the browser needs a fresh
gesture after an intro or pause, click the canvas or press a movement key.
Mouse aiming still works if the browser blocks pointer lock.

Enemies wait until the first movement or shot. The compass points
toward the nearest bunny when it is offscreen. Current health, weapons,
ammunition, extra lives and score carry over between areas and worlds.
An extra heart earned from jawbreakers starts empty. Spending an extra
life refills all hearts. A retry restores the health, inventory and score
you had at the start of the area.

Pete swims at half walking speed. You can still aim in the water.
Hold fire to resume shooting as soon as you reach dry ground, a stepping
stone or a moving platform. Avoid the bubbling black tar in Prehistoric
Plaza. Falling in costs a life.

Each world has its own map introduction and gameplay theme. The toy
aisles share a separate intro cue. Rescuing the last bunny starts the
victory fanfare as Pete lifts off. Music pauses in both pause views or
when the game loses focus.

## Exploring different heights

In Prehistoric Plaza, follow sandstone steps onto the plateau or down
into the pit. In Candy Cane Lane area 2, the blue stairways lead to
raised ice rinks. At four crossings, follow the icing arrows between
striped posts to walk beneath the ice. Bridge decks and cave roofs
stay in place. A translucent silhouette marks your position underneath.
Enemies on the ice cannot touch you or shoot through the floor.

The source maps store one collision layer and use foreground masks to
suggest depth. Elevations are reconstructed from the artwork, stair
runs and connected rooms. The four lower passages are additional routes.
In Prehistoric Plaza, hand-drawn polygons define the sandstone cliffs.
The summit terraces, cave openings and scenery are placed independently
of the floor. Run `python3 -B tools/pack_plaza.py` after editing an area.

## Engine layout

* `crates/game` decodes one area at a time and runs the simulation at
  120 Hz. One tile spans 32 source pixels. The movement code sweeps
  footprints across directional tile edges. In `contours.rs`, a swept disc
  follows sloped edges and rounds corners. Special tiles, keys, portals,
  platforms and track pieces use their authored parameters.
* `crates/game/src/floor.rs` builds walkable patches with north and
  south edge heights. Flood filling between stair runs assigns a level
  to each connected room. An overpass has separate connections for
  its upper lane and the lower passage. Movement, aiming, projectiles
  and sprite placement use this floor independently of the art.
* `crates/play` turns host input into ticks and renders with Shade.
  The perspective camera in `camera.rs` looks down at 57° with a
  48° vertical field of view in landscape. It pulls back in portrait.
  It projects the top and bottom of the view onto the player's floor
  and shifts halfway toward centering the visible ground around Pete.
  Framing adjusts near the map boundaries.
  Mouse aim casts a ray through the cursor to shot height above the
  terrain. The HUD projects objectives through the same camera.
* `crates/play/src/tour.rs` times the introductions and moves the camera.
  `models/tour/` builds the five miniatures, their shelf toys and the shop
  displays. `render/tour.rs` caches the geometry and shadow map for each
  scene and renders the aisle reflection from the moving camera.
* `crates/play/src/themes/` maps each world's source tiles to floor,
  wall and cap textures. `models/` builds reusable scenery. `landscape.rs`
  assembles these into 16×16 chunks. `landscape/blocks.rs` combines
  floors, cliff faces, rounded rims, roofs and suspended decks.
  `landscape/mesas.rs` builds stratified cliff faces and fills concave
  summits between pairs of edges. It joins the sandstone across Plaza
  caves and bakes the sand along the base of each cliff.
  `landscape/gates.rs` gives the gate artwork depth. The Plaza's
  painted dinosaur wall crumbles through the original animation frames,
  updating the sun shadow with each change. The rubble is walkable.
* `crates/play/src/lighting.rs` sets each world's light direction, shadow
  softness, colors, mist and bloom. Scenery and actors share the same sun
  and shadow map. Leaves, sugar and confetti use a random seed per patch
  of terrain so they stay in place as the camera moves and never affect
  gameplay randomness.
* Characters, pickups and projectiles are camera-facing pixel sprites.
  Their hidden portions show through scenery as tinted silhouettes. The
  depth buffer drives foreground and distance blur. The HUD is drawn
  after bloom, haze and focus effects.
* `crates/desktop` and `crates/wasm` handle host-specific I/O. Each frame
  returns a 64-bit mask of sound cues so catch-up ticks do not replay bursts
  of identical samples. Native builds use SoLoud and browsers use Web Audio.
  Missing sounds do not prevent play.

Terrain height, 3D decorations, attack timing,
steering, contact bounds and race car motion are approximations. Doors
open immediately. The engine limits active enemies in dense rooms and
supports continuous aiming and held fire.

### Tests

```sh
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

The navigation tests finish all 15 areas with simulated controls,
enemies disabled and extra health. Separate tests check combat, weapon
behavior, all map cells, sprite coverage, camera projection and
campaign progression. Combat difficulty still needs human playtesting.

### Rebuilding the media pack

The converted files are included. Building and playing do not require
the original repository. To regenerate from a supplied copy, use Python 3
and FFmpeg from the workspace root.

```sh
python3 -B tools/convert_maps.py /path/to/MightyMike/Data
python3 -B tools/convert_tiles.py /path/to/MightyMike/Data
python3 -B tools/convert_sprites.py /path/to/MightyMike/Data
./tools/convert_sfx.sh /path/to/MightyMike/Data
./tools/convert_music.sh /path/to/MightyMike/Data
```

The converters write `maps.bin`, two 2048×2048 texture atlases, the
matching Rust region table, 38 mono WAV effects and voice clips, five
looping world themes, six introductions and the victory fanfare. The music
converter keeps the original PCM samples of the loops and decodes the
MACE-compressed cues.

## Licensing

The engine code is [GPL-3.0-or-later](LICENSE), following the ChipDX
project's licensing. The renderer and platform design draw on ChipDX and
its Galleon prototype, copyright 2025 Casper (CasualX). The Shade
JavaScript bridge retains its MIT notice in `html/shade.js`. Third-party
libraries keep their own licenses.

The supplied maps, art and audio are loaded separately at runtime.
[Media credits](assets/mike/CREDITS.md) and the
[CC BY-NC-SA 4.0 terms](assets/mike/LICENSE.md) cover the contents of
`assets/mike` and `assets/plaza`. Keep both files with the media. Use builds containing this
pack only for noncommercial purposes. The engine license does not grant
commercial rights to the media. See the [upstream release notice](https://github.com/jorio/MightyMike#license)
and [Creative Commons compatibility list](https://creativecommons.org/compatible-licenses/).
The original names and trademarks belong to their respective owners.
No endorsement is implied.

When sharing a binary or browser build, provide the corresponding engine
source under GPL terms and retain all applicable third-party notices.
A distribution combining code and art may require further review if it
adapts protected material beyond the separate media pack.
