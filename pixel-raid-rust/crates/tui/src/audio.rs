use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

use pixel_raid_core::synth::{SoundBank, SoundId};
use pixel_raid_core::AudioEvent;
use quad_snd::{AudioContext, PlaySoundParams, Sound};

pub struct TuiAudio {
    ctx: Option<AudioContext>,
    sounds: HashMap<SoundId, Sound>,
    muted: bool,
    music_playing: bool,
}

impl TuiAudio {
    pub fn new(muted: bool, no_audio: bool) -> Self {
        if no_audio || std::env::var("PIXEL_RAID_NO_AUDIO").ok().as_deref() == Some("1") {
            return Self {
                ctx: None,
                sounds: HashMap::new(),
                muted,
                music_playing: false,
            };
        }
        let ctx = catch_unwind(AssertUnwindSafe(AudioContext::new)).ok();
        let mut sounds = HashMap::new();
        if let Some(mut c) = ctx {
            let bank = SoundBank::generate();
            for (id, wav) in bank.wavs {
                let snd = Sound::load(&mut c, &wav);
                sounds.insert(id, snd);
            }
            return Self {
                ctx: Some(c),
                sounds,
                muted,
                music_playing: false,
            };
        }
        Self {
            ctx: None,
            sounds,
            muted,
            music_playing: false,
        }
    }

    pub fn process(&mut self, events: Vec<AudioEvent>) {
        let Some(ref mut ctx) = self.ctx else {
            return;
        };
        for ev in events {
            match ev {
                AudioEvent::SetMuted(m) => {
                    self.muted = m;
                    if let Some(music) = self.sounds.get(&SoundId::MusicLoop) {
                        music.set_volume(ctx, if m { 0.0 } else { 0.42 });
                    }
                }
                AudioEvent::StartMusic => {
                    if !self.music_playing {
                        if let Some(music) = self.sounds.get(&SoundId::MusicLoop) {
                            music.play(
                                ctx,
                                PlaySoundParams {
                                    looped: true,
                                    volume: if self.muted { 0.0 } else { 0.42 },
                                },
                            );
                            self.music_playing = true;
                        }
                    }
                }
                AudioEvent::StopMusic => {
                    if self.music_playing {
                        if let Some(music) = self.sounds.get(&SoundId::MusicLoop) {
                            music.stop(ctx);
                        }
                        self.music_playing = false;
                    }
                }
                other => {
                    if self.muted {
                        continue;
                    }
                    if let Some(id) = SoundId::from_event(other) {
                        if let Some(snd) = self.sounds.get(&id) {
                            snd.play(
                                ctx,
                                PlaySoundParams {
                                    looped: false,
                                    volume: 0.9,
                                },
                            );
                        }
                    }
                }
            }
        }
    }
}
