use soloud::{AudioExt, Handle, LoadExt, Soloud, Wav};
use std::path::Path;

// Cue positions match the bits returned by thplay::App::frame.
const CUES: [(&str, f32); thcore::VOICE_START + 9] = [
	("fire.wav", 0.13),
	("launch.wav", 0.28),
	("hurt.wav", 0.33),
	("ko.wav", 0.24),
	("rescue.wav", 0.36),
	("pickup.wav", 0.32),
	("win.wav", 0.4),
	("dead.wav", 0.36),
	("tracer.wav", 0.15),
	("automatic.wav", 0.08),
	("throw.wav", 0.19),
	("rifle.wav", 0.18),
	("rubber.wav", 0.19),
	("dust.wav", 0.18),
	("seek.wav", 0.19),
	("splat.wav", 0.19),
	("coin.wav", 0.14),
	("key.wav", 0.32),
	("arm.wav", 0.24),
	("nuke.wav", 0.16),
	("crumble.wav", 0.32),
	("doorblast.wav", 0.38),
	("splash.wav", 0.47),
	("spring.wav", 0.14),
	("shriek.wav", 0.16),
	("clowndoor.wav", 0.18),
	("truckdoor.wav", 0.13),
	("heart.wav", 0.35),
	("stomp.wav", 0.22),
	("exitship.wav", 0.18),
	("passby.wav", 0.11),
	// Voices in thcore::Speech order.
	("save.wav", 0.35),
	("rodent.wav", 0.35),
	("takethat.wav", 0.35),
	("eatdust.wav", 0.35),
	("food.wav", 0.32),
	("freedude.wav", 0.35),
	("ouch.wav", 0.32),
	("niceguy.wav", 0.35),
	("firehole.wav", 0.42),
];

// Keep in sync with App::music_track and html/audio.js. Only the gameplay tracks loop.
const MUSIC: [(&str, f32); thcore::WORLD_COUNT * 2 + 2] = [
	("jurassic.wav", 0.12),
	("candy.wav", 0.095),
	("fairy.wav", 0.12),
	("clown.wav", 0.08),
	("bargain.wav", 0.11),
	("intro_jurassic.wav", 0.12),
	("intro_candy.wav", 0.12),
	("intro_fairy.wav", 0.12),
	("intro_clown.wav", 0.12),
	("intro_bargain.wav", 0.12),
	("intro_world.wav", 0.12),
	("victory.wav", 0.08),
];

pub struct Audio {
	clips: [Option<Wav>; CUES.len()],
	tracks: [Option<Wav>; MUSIC.len()],
	track: Option<usize>,
	music: Option<Handle>,
	speech: Option<Handle>,
	engine: Soloud,
	muted: bool,
	paused: bool,
}

impl Audio {
	pub fn open(directory: &Path) -> Option<Self> {
		if !directory.is_dir() {
			return None;
		}
		let engine = Soloud::default().map_err(|e| eprintln!("Sound unavailable: {e}")).ok()?;
		let load = |folder: &str, (file, volume): (&str, f32)| {
			let mut wav = Wav::default();
			wav.load(directory.join(folder).join(file)).map_err(|e| eprintln!("Skipping {file}: {e}")).ok()?;
			wav.set_volume(volume);
			Some(wav)
		};
		let clips = CUES.map(|cue| load("sfx", cue));
		let tracks = std::array::from_fn(|i| {
			let mut wav = load("music", MUSIC[i])?;
			wav.set_looping(i < thcore::WORLD_COUNT);
			Some(wav)
		});
		Some(Self { clips, tracks, track: None, music: None, speech: None, engine, muted: false, paused: false })
	}

	pub fn toggle_mute(&mut self) {
		self.muted = !self.muted;
		self.engine.set_global_volume(if self.muted { 0. } else { 1. });
	}

	pub fn set_paused(&mut self, paused: bool) {
		if self.paused != paused {
			self.paused = paused;
			self.engine.set_pause_all(paused);
		}
	}

	pub fn play(&mut self, cues: u64, track: usize, paused: bool, proximity_gains: &[f32]) {
		self.set_paused(paused);
		if paused {
			return;
		}
		if self.track != Some(track) {
			self.track = Some(track);
			if let Some(previous) = self.music.take() {
				self.engine.stop(previous);
			}
			if let Some(track) = &self.tracks[track] {
				let voice = self.engine.play(track);
				self.engine.set_protect_voice(voice, true);
				self.music = Some(voice);
			}
		}
		if self.muted || cues == 0 {
			return;
		}
		for (bit, clip) in self.clips.iter().enumerate() {
			if cues & (1 << bit) != 0
				&& let Some(wav) = clip
			{
				if matches!(bit, thcore::STOMP_CUE | thcore::PASS_BY_CUE) {
					// Offset simultaneous passes slightly so identical samples
					// don't just sound like one louder car. Match html/audio.js.
					for (i, &gain) in proximity_gains.iter().enumerate() {
						let voice = self.engine.play_ex(wav, CUES[bit].1 * gain, 0., i > 0, Handle::PRIMARY);
						if i > 0 {
							let delay = self.engine.backend_samplerate() * 75 * i as u32 / 1000;
							self.engine.set_delay_samples(voice, delay);
							self.engine.set_pause(voice, false);
						}
					}
				} else if bit >= thcore::VOICE_START {
					if let Some(previous) = self.speech.take() {
						self.engine.stop(previous);
					}
					self.speech = Some(self.engine.play(wav));
				} else {
					self.engine.play(wav);
				}
			}
		}
	}
}

#[test]
fn sound_pack_decodes_without_an_output_device() {
	let directory = super::asset_directory();
	for (file, _) in CUES {
		let mut wav = Wav::default();
		wav.load(directory.join("sfx").join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
		assert!(wav.length() > 0.0, "{file} has no samples");
	}
	for (i, (file, _)) in MUSIC.into_iter().enumerate() {
		let mut wav = Wav::default();
		wav.load(directory.join("music").join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
		let duration = match file {
			"victory.wav" => 6.6..6.8,
			_ if i < thcore::WORLD_COUNT => 21.0..26.0,
			_ => 8.0..12.0,
		};
		assert!(duration.contains(&wav.length()), "{file} is missing samples or has an incorrect rate");
	}
}
