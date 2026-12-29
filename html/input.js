// Screen axes, +Y down. Radial dead zone preserves direction and analog speed.
function stick(x, y, dead = 0.18) {
	const length = Math.hypot(x, y);
	if (length <= dead) return null;
	const scale = Math.min(1, (length - dead) / (1 - dead)) / length;
	return [x * scale, y * scale];
}

// Each thumb owns its pointer, even when moving outside the pad.
function thumb(element, pressed) {
	const knob = element.querySelector("svg");
	let owner = null;
	let value = null;
	function update(e, rect) {
		// Measure the thumb against the visible circle. The knob can travel
		// only 60% of that radius before it reaches the rim.
		const radius = rect.width / 2;
		const x = (e.clientX - rect.left - radius) / radius;
		const y = (e.clientY - rect.top - radius) / radius;
		const distance = Math.hypot(x, y);
		value = { direction: stick(x / 0.6, y / 0.6, 0.1), distance };
		const travel = radius * 0.6 / Math.max(0.6, distance);
		knob.style.transform = "translate(" + x * travel + "px," + y * travel + "px)";
	}
	function reset() {
		owner = null;
		value = null;
		knob.style.transform = "";
	}
	function grab(e) {
		if (owner !== null) return false;
		// Double the hit radius without changing the visible pad or its response.
		const rect = element.getBoundingClientRect();
		if (Math.hypot(e.clientX - rect.left - rect.width / 2, e.clientY - rect.top - rect.height / 2) > rect.width) return false;
		element.setPointerCapture(e.pointerId);
		owner = e.pointerId;
		update(e, rect);
		pressed?.(value);
		return true;
	}
	element.onpointerdown = grab;
	element.onpointermove = e => {
		if (owner === e.pointerId) update(e, element.getBoundingClientRect());
	};
	element.onlostpointercapture = e => { if (e.pointerId === owner) reset(); };
	return { grab, reset, get value() { return value; }, get held() { return owner !== null; } };
}

// Sandboxed frames may reject gamepad access. Keep the other devices live.
let enabled = true;
export function gamepad() {
	try {
		return enabled && navigator.getGamepads?.().find(p => p?.mapping === "standard");
	} catch (error) {
		if (error.name !== "SecurityError") throw error;
		enabled = false;
	}
}

export function controls(canvas, scheme, focusLost) {
	const touch = document.querySelector("#touch");
	touch.hidden = scheme !== "touch";
	let x = NaN, y = NaN, mouseFire = false;
	let fire = false, pause = false, map = false, restart = false;
	let cycle = 0, heldX = false, heldY = false;
	let playing = false, locked = false, paused = false;
	let tapAim = null;
	const left = thumb(document.querySelector("#move"));
	const right = thumb(document.querySelector("#aim"), aim => {
		// Keep the direction and distance of taps shorter than a frame.
		if (playing) tapAim = aim;
		else fire = true;
	});
	const pauseButton = document.querySelector("#pause");
	const mapButton = document.querySelector("#map");
	pauseButton.onpointerdown = () => { pause = true; };
	mapButton.onpointerdown = () => { map = true; };
	document.querySelector("#cycle").onpointerdown = () => { cycle = 1; };
	window.addEventListener("pointerdown", e => {
		if (e.pointerType === "touch") x = y = NaN;
	}, true);

	let inactive = false, waitForPadRelease = false;
	async function capture() {
		if (!playing || locked || scheme !== "keyboard" || !canvas.requestPointerLock) return;
		// A timed intro or the browser's Escape shortcut may leave us without
		// activation. A subsequent click or gameplay key can authorize the lock.
		if (navigator.userActivation?.isActive === false) return;
		try {
			await canvas.requestPointerLock();
		} catch {
			// Embedded games may deny pointer lock. Keep absolute aiming available.
		}
	}
	function setGameplay(active) {
		if (playing === active) return;
		playing = active;
		canvas.classList.toggle("playing", active);
		if (active) capture();
		else if (document.pointerLockElement === canvas) document.exitPointerLock();
	}
	document.addEventListener("pointerlockchange", () => {
		const wasLocked = locked;
		locked = document.pointerLockElement === canvas;
		// A pending request can finish after the map opens or focus is lost.
		if (locked && !playing) document.exitPointerLock();
		// Browsers can consume Escape themselves without sending a keydown.
		if (wasLocked && !locked && playing) reset();
	});

	function point(e) {
		// A press on the canvas can slide onto a free pad. Buttons handle
		// their own presses, and captured pointers stay with their first pad.
		if (scheme === "touch" && playing && (e.buttons & 1)) {
			const pad = e.clientX < innerWidth / 2 ? left : right;
			if (pad.grab(e)) {
				if (e.pointerType !== "touch") {
					mouseFire = false;
					x = y = NaN;
				}
				return;
			}
		}
		if (e.pointerType === "touch" || !document.hasFocus()) return;
		if (locked) {
			// While locked the absolute coordinates stay fixed. Move the reticle
			// in CSS pixels and discard excess motion at each edge.
			if (e.type === "pointermove") {
				x = Math.max(0, Math.min(innerWidth, (Number.isFinite(x) ? x : innerWidth / 2) + e.movementX));
				y = Math.max(0, Math.min(innerHeight, (Number.isFinite(y) ? y : innerHeight / 2) + e.movementY));
			}
		} else {
			x = e.clientX;
			y = e.clientY;
		}
		mouseFire = !!(e.buttons & 1);
		if (mouseFire) fire = true;
	}
	canvas.oncontextmenu = e => e.preventDefault();
	canvas.onpointerdown = e => {
		if (!locked) canvas.setPointerCapture(e.pointerId);
		if (e.pointerType === "touch" && touch.classList.contains("advance")) fire = true;
		point(e);
		if (e.pointerType === "mouse") capture();
	};
	canvas.onpointermove = canvas.onpointerup = point;
	canvas.onpointercancel = () => { mouseFire = false; };
	canvas.onwheel = e => {
		if (!e.deltaY || e.ctrlKey) return;
		e.preventDefault();
		cycle = Math.sign(e.deltaY);
	};

	const keys = new Set();
	const codes = new Set(["KeyW", "KeyA", "KeyS", "KeyD", "ArrowUp", "ArrowLeft", "ArrowDown", "ArrowRight",
		"Space", "Escape", "Tab", "KeyR", "Enter", "NumpadEnter", "KeyQ", "KeyE"]);
	window.addEventListener("keydown", e => {
		if (!codes.has(e.code) || e.metaKey || e.ctrlKey || e.altKey) return;
		e.preventDefault();
		if (e.repeat) return;
		// Escape can be consumed by fullscreen or pointer lock. Keep Enter
		// edge-triggered so holding it through an intro never fires a shot.
		if (e.code === "Enter" || e.code === "NumpadEnter") {
			if (playing || paused) pause = true;
			else fire = true;
			return;
		}
		if (e.code !== "Escape" && e.code !== "Tab") capture();
		keys.add(e.code);
		if (e.code === "Space") fire = true;
		if (e.code === "Escape") pause = true;
		if (e.code === "Tab") map = true;
		if (e.code === "KeyR") restart = true;
		if (e.code === "KeyQ") cycle = -1;
		if (e.code === "KeyE") cycle = 1;
	});
	window.addEventListener("keyup", e => keys.delete(e.code));

	function reset() {
		setGameplay(false);
		keys.clear();
		left.reset();
		right.reset();
		tapAim = null;
		mouseFire = false;
		x = y = NaN;
		fire = pause = map = restart = false;
		cycle = 0;
		heldX = heldY = false;
		waitForPadRelease = true;
		if (!inactive) focusLost();
		inactive = true;
	}
	window.addEventListener("blur", reset);
	window.addEventListener("pagehide", reset);
	document.addEventListener("visibilitychange", () => { if (document.hidden) reset(); });

	function read(active) {
		// Background windows can keep receiving frames. Pause even if the
		// browser missed blur, and never let background input resume play.
		if (active) inactive = false;
		else reset();
		let pad = active && gamepad();
		if (pad && waitForPadRelease) {
			// A held trigger or aim stick would otherwise look like a new confirm.
			waitForPadRelease = pad.buttons.some(b => b.pressed) || !!stick(pad.axes[2] ?? 0, pad.axes[3] ?? 0);
			if (waitForPadRelease) pad = null;
		}
		const button = i => pad?.buttons?.[i]?.pressed ?? false;
		const axis = i => pad?.axes?.[i] ?? 0;
		const key = code => keys.has(code);
		const move = stick(key("KeyD") - key("KeyA"), key("KeyS") - key("KeyW"))
			|| left.value?.direction || stick(button(15) - button(14), button(13) - button(12))
			|| stick(axis(0), axis(1)) || [0, 0];
		const touchAim = right.held ? right.value : tapAim;
		const aim = stick(key("ArrowRight") - key("ArrowLeft"), key("ArrowDown") - key("ArrowUp"))
			|| touchAim?.direction || stick(axis(2), axis(3)) || [0, 0];
		if (aim[0] || aim[1]) x = y = NaN;
		if (button(2) && !heldX) cycle = -1;
		if (button(3) && !heldY) cycle = 1;
		heldX = button(2);
		heldY = button(3);
		const input = {
			move, aim, x, y, cycle, restart,
			aimOnly: aim === touchAim?.direction && touchAim.distance <= 0.25,
			fire: fire || mouseFire || key("Space") || button(0) || button(7),
			pause: pause || button(8),
			map: map || button(9) || button(5),
		};
		// Keep taps shorter than one animation frame.
		tapAim = null;
		fire = pause = map = restart = false;
		cycle = 0;
		return input;
	}

	function setPaused(active, showingMap) {
		if (paused !== active) {
			paused = active;
			touch.classList.toggle("paused", paused);
			pauseButton.ariaLabel = paused ? "Resume" : "Pause";
			// A finger still on a hidden stick must not keep firing or moving.
			left.reset();
			right.reset();
		}
		if ((mapButton.ariaPressed === "true") !== showingMap) mapButton.ariaPressed = String(showingMap);
	}

	return { read, setGameplay, setPaused };
}
