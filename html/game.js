import { createWasmAPI } from "./shade.js";
import { controls } from "./input.js";
import { gameAudio } from "./audio.js";
import { launcher, fullscreenButton } from "./launcher.js";

const canvas = document.querySelector("canvas");
const status = document.querySelector("output");
const menu = document.querySelector("#launcher");
const tools = document.querySelector("#tools");
const touch = document.querySelector("#touch");
const query = new URLSearchParams(location.search);
const campaign = !query.has("world") && !query.has("area");
const saveKey = "tinyhero.save";

function saveWarning(message, error) {
	if (error) console.warn(message, error);
	const warning = document.querySelector("#save-warning");
	warning.textContent = message;
	warning.hidden = false;
	setTimeout(() => { warning.hidden = true; }, 6000);
}

function storeSave(data) {
	try {
		if (data) localStorage.setItem(saveKey, data);
		else localStorage.removeItem(saveKey);
		return true;
	} catch (error) {
		saveWarning(data ? "Couldn’t save this area." : "Couldn’t erase the save.", error);
		return false;
	}
}

function loadSave(game) {
	if (!campaign) return null;
	try {
		const data = localStorage.getItem(saveKey);
		if (!data) return null;
		const bytes = new TextEncoder().encode(data);
		const ptr = game.asset_buffer(3, bytes.length);
		new Uint8Array(game.memory.buffer, ptr, bytes.length).set(bytes);
		if (game.load_save()) {
			const saved = JSON.parse(data);
			if (typeof saved.difficulty === "string") return saved;
		}
		saveWarning("This save couldn’t be read. The next autosave will replace it.");
	} catch (error) {
		saveWarning("Browser storage is unavailable. Progress may not be saved.", error);
	}
	return null;
}

function fail(error) {
	console.error(error);
	status.textContent = "Could not run Tiny Hero. " + error.message;
	status.hidden = false;
	menu.hidden = tools.hidden = touch.hidden = true;
}

async function load(path) {
	const response = await fetch(path);
	if (!response.ok) throw new Error(path + " returned HTTP " + response.status);
	return response.arrayBuffer();
}

async function prepare() {
	const options = { alpha: false, antialias: false };
	if (!canvas.getContext("webgl2", options)) throw new Error("This game requires WebGL 2.");
	const webgl = createWasmAPI(canvas, options);
	const [module, ...assets] = await Promise.all([
		load("thwasm.wasm"), load("mike/atlas.png"), load("mike/tiles.png"), load("mike/maps.bin"),
	]);
	const storage = {
		save(ptr, len) {
			if (campaign) storeSave(new TextDecoder().decode(new Uint8Array(game.memory.buffer, ptr, len)));
		},
	};
	const { instance } = await WebAssembly.instantiate(module, { webgl, storage });
	webgl.bindInstance(instance);

	const game = instance.exports;
	assets.forEach((bytes, index) => {
		const ptr = game.asset_buffer(index, bytes.byteLength);
		new Uint8Array(game.memory.buffer, ptr, bytes.byteLength).set(new Uint8Array(bytes));
	});

	return game;
}

function index(key, count) {
	const number = Number(query.get(key));
	return Number.isInteger(number) && number >= 1 && number <= count ? number - 1 : 0;
}

function run(game, difficulty, scheme, resume) {
	const play = gameAudio(load);
	const difficultyCode = difficulty === "easy" ? -1 : difficulty === "hard" ? 1 : 0;
	game.start(index("world", 5), index("area", 3), difficultyCode, scheme === "touch", resume);
	let last = null;
	const { read, setGameplay, setPaused } = controls(canvas, scheme, () => {
		game.focus_lost();
		play(0n, game.music_track(), true);
		last = null;
	});
	canvas.addEventListener("webglcontextlost", () => {
		setGameplay(false);
		fail(new Error("Graphics context lost. Reload to restart."));
	});

	function frame(now) {
		if (!status.hidden) return;
		// Cap the backing store on high-DPI screens to bound fill rate and VRAM.
		const scale = Math.min(devicePixelRatio, 1920 / Math.max(innerWidth, innerHeight));
		const width = Math.max(1, Math.round(innerWidth * scale));
		const height = Math.max(1, Math.round(innerHeight * scale));
		if (canvas.width !== width) canvas.width = width;
		if (canvas.height !== height) canvas.height = height;
		const active = !document.hidden && document.hasFocus();
		const dt = active && last !== null ? (now - last) * 0.001 : 0;
		last = active ? now : null;
		try {
			const { move, aim, aimOnly, x, y, fire, pause, map, restart, cycle } = read(active);
			const cues = game.frame(width, height, dt, ...move, ...aim, x * width / innerWidth, y * height / innerHeight,
				fire, pause, map, restart, cycle, aimOnly);
			const paused = !!game.paused();
			setGameplay(active && !!game.gameplay_active());
			play(cues, game.music_track(), paused || !active, game.proximity_gain);
			tools.hidden = !paused;
			setPaused(paused, paused && !!game.map_visible());
			touch.classList.toggle("advance", !!game.tap_to_advance());
			requestAnimationFrame(frame);
		} catch (error) {
			setGameplay(false);
			fail(error);
		}
	}
	menu.hidden = tools.hidden = true;
	canvas.focus();
	requestAnimationFrame(frame);
}

fullscreenButton();
const ready = launcher(query);
prepare().then(game => {
	ready(loadSave(game), () => storeSave(null), (difficulty, scheme, resume) => {
		try {
			run(game, difficulty, scheme, resume);
		} catch (error) {
			fail(error);
		}
	});
}).catch(fail);
