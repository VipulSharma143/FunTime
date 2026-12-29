use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use macroquad::audio::{
    load_sound_from_bytes, play_sound, play_sound_once, set_sound_volume, stop_sound,
    PlaySoundParams, Sound,
};
use pixel_raid_core::synth::{SoundBank, SoundId};
use pixel_raid_core::AudioEvent;

pub struct AudioPlayer {
    sounds: Arc<Mutex<HashMap<SoundId, Sound>>>,
    muted: bool,
    wants_music: bool,
    music_playing: bool,
}

impl AudioPlayer {
    pub fn new(muted: bool) -> Self {
        let sounds = Arc::new(Mutex::new(HashMap::new()));
        let bank = SoundBank::generate();

        let map = sounds.clone();
        macroquad::experimental::coroutines::start_coroutine(async move {
            for (id, wav) in bank.wavs {
                if let Ok(snd) = load_sound_from_bytes(&wav).await {
                    if let Ok(mut guard) = map.lock() {
                        guard.insert(id, snd);
                    }
                }
            }
        });

        Self {
            sounds,
            muted,
            wants_music: false,
            music_playing: false,
        }
    }

    pub fn process(&mut self, events: Vec<AudioEvent>) {
        let Ok(map) = self.sounds.lock() else {
            return;
        };
        for ev in events {
            match ev {
                AudioEvent::SetMuted(m) => {
                    self.muted = m;
                    if let Some(music) = map.get(&SoundId::MusicLoop) {
                        set_sound_volume(music, if m { 0.0 } else { 0.42 });
                    }
                }
                AudioEvent::StartMusic => {
                    self.wants_music = true;
                }
                AudioEvent::StopMusic => {
                    self.wants_music = false;
                    if self.music_playing {
                        if let Some(music) = map.get(&SoundId::MusicLoop) {
                            stop_sound(music);
                        }
                        self.music_playing = false;
                    }
                }
                other => {
                    if self.muted {
                        continue;
                    }
                    if let Some(id) = SoundId::from_event(other) {
                        if let Some(snd) = map.get(&id) {
                            play_sound_once(snd);
                        }
                    }
                }
            }
        }
        if self.wants_music && !self.music_playing {
            if let Some(music) = map.get(&SoundId::MusicLoop) {
                play_sound(
                    music,
                    PlaySoundParams {
                        looped: true,
                        volume: if self.muted { 0.0 } else { 0.42 },
                    },
                );
                self.music_playing = true;
            }
        }
    }
}
