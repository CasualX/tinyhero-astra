import { gamepad } from "./input.js";

const rules = {
	easy: "3 worlds · 5 hearts · Double damage",
	normal: "5 worlds · 4 hearts · Standard damage",
	hard: "5 worlds · 4 hearts · Half damage",
};
const worlds = ["Prehistoric Plaza", "Candy Cane Lane", "Fairy Tale Trail", "Clowning Around", "Games Gallery"];

export function launcher(query) {
	const form = document.querySelector("#settings");
	const { difficulty, scheme } = form.elements;
	const start = document.querySelector("#start");
	const bindings = document.querySelectorAll("#guide dd");
	const summary = document.querySelector("#rules");
	const detection = new AbortController();

	const descriptions = Array.from(difficulty, radio => {
		const line = document.createElement("span");
		line.textContent = rules[radio.value];
		summary.append(line);
		return line;
	});

	function refresh() {
		descriptions.forEach((line, i) => line.setAttribute("aria-hidden", !difficulty[i].checked));
		for (const binding of bindings) binding.setAttribute("aria-hidden", !binding.classList.contains(scheme.value));
	}

	function preferredScheme() {
		const touch = matchMedia("(any-pointer: coarse)").matches || navigator.maxTouchPoints > 0;
		return gamepad() ? "gamepad" : touch ? "touch" : "keyboard";
	}
	function detect() {
		scheme.value = preferredScheme();
		refresh();
	}

	const mode = query.get("difficulty");
	const preset = query.get("controls");
	difficulty.value = Object.hasOwn(rules, mode) ? mode : "normal";
	if (Array.from(scheme).some(radio => radio.value === preset)) scheme.value = preset;
	else if (query.has("touch")) scheme.value = "touch";
	else {
		scheme.value = preferredScheme();
		const { signal } = detection;
		window.addEventListener("gamepadconnected", detect, { signal });
		window.addEventListener("gamepaddisconnected", detect, { signal });
	}

	refresh();
	form.onchange = event => {
		event.target.classList.add("changed");
		refresh();
	};
	// A deliberate choice, even of the detected scheme, wins over hotplug.
	for (const radio of scheme) radio.onclick = () => detection.abort();

	return function ready(saved, eraseSave, startGame) {
		const progress = document.querySelector("#saved");
		const modes = document.querySelector("#modes");
		const dialog = document.querySelector("#erase");
		function showCampaign() {
			progress.hidden = !saved;
			modes.hidden = modes.disabled = !!saved;
			start.textContent = saved ? "Continue" : "Start game";
			if (!saved) return;
			const area = `Area ${saved.world + 1}-${saved.area + 1}`;
			const mode = saved.difficulty[0].toUpperCase() + saved.difficulty.slice(1);
			document.querySelector("#destination").textContent = `${worlds[saved.world]} · ${area}`;
			document.querySelector("#progress").textContent = `${mode} · ${saved.score.toLocaleString()} points`;
			document.querySelector("#erase-detail").textContent =
				`You’ll lose your progress in ${area}, including your score and weapons. This can’t be undone.`;
		}
		showCampaign();
		document.querySelector("#start-over").onclick = () => dialog.showModal();
		document.querySelector("#keep").onclick = () => dialog.close();
		document.querySelector("#delete").onclick = () => {
			dialog.close();
			if (!eraseSave()) return;
			saved = null;
			showCampaign();
			modes.querySelector(":checked").focus();
		};
		start.disabled = false;
		form.onsubmit = e => {
			e.preventDefault();
			if (start.disabled) return;
			detection.abort();
			start.disabled = true;
			start.textContent = "Starting…";
			startGame(saved?.difficulty ?? difficulty.value, scheme.value, !!saved);
		};
	};
}

export function fullscreenButton() {
	const button = document.querySelector("#fullscreen");
	if (!document.fullscreenEnabled) return;
	button.hidden = false;
	function sync() {
		const active = !!document.fullscreenElement;
		button.setAttribute("aria-pressed", String(active));
		button.title = active ? "Exit fullscreen" : "Fullscreen";
	}
	sync();
	document.addEventListener("fullscreenchange", async () => {
		sync();
		try {
			if (document.fullscreenElement) await screen.orientation?.lock?.("landscape");
			else screen.orientation?.unlock?.();
		} catch {
			// Keep fullscreen usable when the browser denies orientation changes.
		}
	});
	button.onclick = async () => {
		try {
			if (document.fullscreenElement) await document.exitFullscreen();
			else await document.documentElement.requestFullscreen();
		} catch (error) {
			console.warn("Fullscreen unavailable", error);
		}
	};
}
