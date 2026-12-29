#!/bin/sh
# Usage from the workspace root: tools/convert_sfx.sh /path/to/Data
set -eu
source_dir=${1:?Supply the Mighty Mike Data directory}/Audio
mkdir -p assets/mike/sfx
convert_effect() {
	ffmpeg -nostdin -loglevel error -y -i "$source_dir/${3:-Default}/$1.aiff" -map_metadata -1 \
		-ac 1 -c:a pcm_s16le "assets/mike/sfx/$2.wav"
}
convert_effect SuctionCupPop fire
convert_effect MissleLaunch launch
convert_effect BadHit hurt
convert_effect EnemyExplode ko
convert_effect Squeek rescue
convert_effect GetPOW pickup
convert_effect SelectChime win
convert_effect DeathScream dead
convert_effect TracerShot tracer
convert_effect MachineGun automatic
convert_effect Pop throw
convert_effect RifleShot rifle
convert_effect RubberGun rubber
convert_effect PixieDust dust
convert_effect HeatSeekBeew seek
convert_effect Pie splat
convert_effect GetCoin coin
convert_effect Heart heart
convert_effect GetKey key
convert_effect WeaponPickup arm
convert_effect Food food
convert_effect Nuke nuke
convert_effect DoorOpen crumble Jurassic
convert_effect DinoBoom stomp Jurassic
convert_effect DoorOpen doorblast Fairy
convert_effect Splash splash
convert_effect DoorOpen clowndoor Clown
convert_effect DoorOpen truckdoor Bargain
convert_effect ExitShip exitship Bargain
convert_effect JackInTheBox spring Clown
convert_effect Shriek shriek Fairy
convert_effect IllSaveYou save
convert_effect ComeHereRodent rodent
convert_effect TakeThat takethat
convert_effect EatMyDust eatdust
convert_effect FreeDude freedude
convert_effect Ouch ouch
convert_effect NoMoreNiceGuy niceguy
convert_effect FireInTheHole firehole
