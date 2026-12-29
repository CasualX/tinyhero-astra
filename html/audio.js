// Bit order matches the cue mask returned by thplay::App::frame.
const cues = [
	["fire", 0.13], ["launch", 0.28], ["hurt", 0.33], ["ko", 0.24],
	["rescue", 0.36], ["pickup", 0.32], ["win", 0.4], ["dead", 0.36],
	["tracer", 0.15],
	["automatic", 0.08],
	["throw", 0.19],
	["rifle", 0.18],
	["rubber", 0.19],
	["dust", 0.18],
	["seek", 0.19],
	["splat", 0.19],
	["coin", 0.14],
	["key", 0.32],
	["arm", 0.24],
	["nuke", 0.16],
	["crumble", 0.32],
	["doorblast", 0.38],
	["splash", 0.47],
	["spring", 0.14],
	["shriek", 0.16],
	["clowndoor", 0.18],
	["truckdoor", 0.13],
	["heart", 0.35],
];
const stompBit = cues.length;
cues.push(["stomp", 0.22]);
cues.push(["exitship", 0.18]);
const passByBit = cues.length;
cues.push(["passby", 0.11]);
const voiceStart = cues.length;
// Voices in thcore::Speech order.
cues.push(
	["save", 0.35],
	["rodent", 0.35],
	["takethat", 0.35],
	["eatdust", 0.35],
	["food", 0.32],
	["freedude", 0.35],
	["ouch", 0.32],
	["niceguy", 0.35],
	["firehole", 0.42],
);

// World order and levels match the native mixer.
const loops = [
	["jurassic", 0.12], ["candy", 0.095], ["fairy", 0.12], ["clown", 0.08], ["bargain", 0.11],
];

const themes = [...loops,
	["intro_jurassic", 0.12], ["intro_candy", 0.12], ["intro_fairy", 0.12],
	["intro_clown", 0.12], ["intro_bargain", 0.12], ["intro_world", 0.12],
	["victory", 0.08],
];

const mute = document.querySelector("#mute");
mute.hidden = !window.AudioContext;
let master;
mute.onclick = () => {
	const muted = mute.getAttribute("aria-pressed") !== "true";
	mute.setAttribute("aria-pressed", String(muted));
	mute.title = muted ? "Unmute audio" : "Mute audio";
	if (master) master.gain.value = muted ? 0 : 1;
};

// Called synchronously from Start so browsers can authorize Web Audio.
export function gameAudio(load) {
	let context;
	try {
		context = new AudioContext();
	} catch {
		// Web Audio can be disabled by the embedding browser.
		mute.hidden = true;
		return () => {};
	}
	master = context.createGain();
	master.connect(context.destination);
	const music = context.createGain();
	music.connect(master);
	let track = -1;
	let playing;
	let speech;
	let paused = false;
	master.gain.value = mute.getAttribute("aria-pressed") === "true" ? 0 : 1;
	unlock();

	async function loadMusic(name) {
		return context.decodeAudioData(await load("mike/music/" + name + ".wav"));
	}

	// Have the fanfare ready for the last bunny. Retry on demand if loading failed.
	const victory = loadMusic("victory").catch(() => null);

	async function changeTrack(index) {
		track = index;
		playing?.stop();
		playing = null;
		const [name, gain] = themes[index];
		try {
			const buffer = (name === "victory" && await victory) || await loadMusic(name);
			if (index !== track || playing) return;
			music.gain.value = gain;
			playing = context.createBufferSource();
			playing.buffer = buffer;
			playing.loop = index < loops.length;
			playing.connect(music);
			playing.start();
		} catch (error) {
			console.warn("Music unavailable", name, error);
		}
	}

	// A missing cue never delays startup.
	const sounds = [];
	cues.forEach(async ([name, gain], bit) => {
		try {
			const bytes = await load("mike/sfx/" + name + ".wav");
			const buffer = await context.decodeAudioData(bytes);
			const volume = context.createGain();
			volume.gain.value = gain;
			volume.connect(master);
			sounds[bit] = { buffer, volume, flag: 1n << BigInt(bit) };
		} catch (error) {
			console.warn("Sound unavailable", name, error);
		}
	});

	// Some mobile browsers only authorize audio on release.
	function unlock() {
		if (!paused && context.state !== "running") context.resume().catch(() => {});
	}
	window.addEventListener("pointerdown", unlock);
	window.addEventListener("pointerup", unlock);
	window.addEventListener("touchend", unlock, { passive: true });
	window.addEventListener("keydown", e => {
		unlock();
		if (e.code === "KeyM" && !e.repeat && !e.metaKey && !e.ctrlKey && !e.altKey) {
			mute.click();
		}
	});

	return (mask, index, stop, proximityGain) => {
		if (paused !== stop) {
			paused = stop;
			if (paused) context.suspend().catch(() => {});
			else unlock();
		}
		if (paused) return;
		if (index !== track) changeTrack(index);
		if (!mask || !master.gain.value || context.state !== "running") return;
		for (let bit = 0; bit < sounds.length; bit++) {
			if (!sounds[bit] || !(mask & sounds[bit].flag)) continue;
			if (bit === stompBit || bit === passByBit) {
				// One gain per voice, terminated by zero. Match the native
				// mixer’s slight separation of simultaneous car passes.
				const now = context.currentTime;
				for (let i = 0; ; i++) {
					const gain = proximityGain(i);
					if (!gain) break;
					const source = context.createBufferSource();
					source.buffer = sounds[bit].buffer;
					const distance = context.createGain();
					distance.gain.value = gain;
					source.connect(distance);
					distance.connect(sounds[bit].volume);
					source.start(now + 0.075 * i);
				}
				continue;
			}
			const source = context.createBufferSource();
			source.buffer = sounds[bit].buffer;
			source.connect(sounds[bit].volume);
			if (bit >= voiceStart) {
				speech?.stop();
				speech = source;
			}
			source.start();
		}
	};
}
