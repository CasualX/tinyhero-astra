# Tiny Hero maps, artwork, sound effects and music

The campaign, sprites, terrain artwork, effects and music come from the supplied copy of
[Mighty Mike](https://github.com/jorio/MightyMike), originally released
as Power Pete. The repository credits the following rights holders.

* © 1995–2000 Pangea Software, Inc.
* Portions of the software © 2021 Iliyas Jorio.
* Original music by Eugene Koh, credited in `Data/System/credits.txt`.

The Tiny Hero contributors made these changes.

* `maps.bin` includes the tile tables and twelve playfields from worlds
  2 through 5 in `Data/Maps`. Tiny Hero contributors adapted the three
  Prehistoric Plaza playfields into editable floor and encounter files
  in `assets/plaza`, redrew the cliffs and passages, added summit
  terraces and scenery, and replaced painted ground borders with sand
  and soil brushes. The pack includes the compiled areas.
* `tiles.png` combines the five tilesets with their color masks and animation tables.
* `atlas.png` arranges selected frames and transparency masks from `Data/Shapes`.
  Both atlases use the palette from `Data/Images/border.tga`.
* Thirty-one effects and voice clips from `Data/Audio/Default` and eight effects
  (four doors, the dinosaur stomp, the maiden’s shriek, the jack-in-the-box spring and the spaceship exit) from
  `Data/Audio/Jurassic`, `Data/Audio/Fairy`, `Data/Audio/Clown` and `Data/Audio/Bargain` were converted to mono PCM WAV and
  renamed for gameplay cues in `sfx/`. See `tools/convert_sfx.sh` for the file mapping.
* The RC car pass-by in `sfx/passby.wav` is a new effect. The Tiny Hero contributors edited a short Sound-generated noise sample with a pitch sweep, resonant filters and a fade.
* The five world themes, six introduction cues and level victory fanfare
  (`MikeFinishLevel`) from `Data/Audio/Music` are in `music/`.
  The conversion in `tools/convert_music.sh` copies the
  8-bit mono PCM samples of the loops and decodes the MACE-compressed
  cues into 16-bit mono WAV files.
* The 3D miniatures and shop displays in `crates/play/src/models/tour/`
  are modeled after the overhead map and department scenes in `Data/Images`.

The original assets and this adaptation are distributed under
[Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International](https://creativecommons.org/licenses/by-nc-sa/4.0/).
See [LICENSE.md](LICENSE.md) for the full terms and warranty disclaimer.
Keep attribution, notices and licensing with shared copies, indicate any
further changes, and use the same license for shared adaptations. Use of
this pack is noncommercial only.

Mighty Mike is a trademark of Pangea Software, Inc. No endorsement or
trademark license is implied. Tiny Hero is an independent project.
