#!/bin/sh
# Usage from the workspace root: tools/convert_music.sh /path/to/Data
set -eu
source_dir=${1:?Supply the Mighty Mike Data directory}/Audio/Music
mkdir -p assets/mike/music
convert_theme() {
	# All five themes loop over the entire clip. Preserve the unsigned
	# 8-bit PCM samples and the original rate, changing only the container.
	ffmpeg -nostdin -loglevel error -y -i "$source_dir/$1.aiff" -map_metadata -1 \
		-bitexact -c:a copy "assets/mike/music/$2.wav"
}
convert_theme PrehistoricPlaza jurassic
convert_theme CandyCaneLane candy
convert_theme FairyTaleTrail fairy
convert_theme ClowningAround clown
convert_theme GamesGallery bargain

# One-shot transition cues use MACE compression in the supplied AIFF-C files.
convert_cue() {
	ffmpeg -nostdin -loglevel error -y -i "$source_dir/$1.aiff" -map_metadata -1 \
		-bitexact -c:a pcm_s16le "assets/mike/music/$2.wav"
}
convert_cue IntroToPrehistoric intro_jurassic
convert_cue IntroToCandyCane intro_candy
convert_cue IntroToFairyTale intro_fairy
convert_cue IntroToClowning intro_clown
convert_cue IntroToGamesGallery intro_bargain
convert_cue IntroToEnteringWorlds intro_world
convert_cue MikeFinishLevel victory
