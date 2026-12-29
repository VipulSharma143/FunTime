// Tiny WebAudio chiptune synth: all sound effects are generated on the fly and
// the music is a two-channel step sequencer. No audio files required.

type ToneOpts = {
  f: number;
  f2?: number;
  dur: number;
  type?: OscillatorType;
  vol?: number;
  at?: number;
  attack?: number;
  detune?: number;
};

class AudioEngine {
  private ctx: AudioContext | null = null;
  private master: GainNode | null = null;
  private musicGain: GainNode | null = null;
  private sfxGain: GainNode | null = null;
  private noise: AudioBuffer | null = null;
  private timer: number | null = null;
  private step = 0;
  private nextTime = 0;
  private playing = false;
  private suspended = false;
  muted = false;

  constructor() {
    try {
      this.muted = localStorage.getItem("pixelraid.muted") === "1";
    } catch {
      this.muted = false;
    }
  }

  /** Must be called from a user gesture at least once. */
  unlock(): void {
    if (typeof window === "undefined") return;
    if (!this.ctx) {
      const Ctor: typeof AudioContext | undefined =
        window.AudioContext ?? (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
      if (!Ctor) return;
      const ctx = new Ctor();
      this.ctx = ctx;
      this.master = ctx.createGain();
      this.master.gain.value = this.muted ? 0 : 0.55;
      this.master.connect(ctx.destination);
      this.musicGain = ctx.createGain();
      this.musicGain.gain.value = 0.5;
      this.musicGain.connect(this.master);
      this.sfxGain = ctx.createGain();
      this.sfxGain.gain.value = 0.85;
      this.sfxGain.connect(this.master);
      // white noise buffer used for explosions / hats
      const len = Math.floor(ctx.sampleRate * 0.6);
      const buf = ctx.createBuffer(1, len, ctx.sampleRate);
      const data = buf.getChannelData(0);
      for (let i = 0; i < len; i++) data[i] = Math.random() * 2 - 1;
      this.noise = buf;
    }
    if (this.ctx && this.ctx.state === "suspended" && !this.suspended) void this.ctx.resume();
  }

  setMuted(m: boolean): void {
    this.muted = m;
    try {
      localStorage.setItem("pixelraid.muted", m ? "1" : "0");
    } catch {
      /* ignore */
    }
    if (this.master && this.ctx) {
      this.master.gain.setTargetAtTime(m ? 0 : 0.55, this.ctx.currentTime, 0.02);
    }
  }

  toggleMute(): boolean {
    this.setMuted(!this.muted);
    this.unlock();
    return this.muted;
  }

  private tone(o: ToneOpts, dest?: AudioNode): void {
    const ctx = this.ctx;
    if (!ctx) return;
    const t0 = ctx.currentTime + (o.at ?? 0);
    const osc = ctx.createOscillator();
    osc.type = o.type ?? "square";
    osc.frequency.setValueAtTime(Math.max(20, o.f), t0);
    if (o.f2 !== undefined) osc.frequency.exponentialRampToValueAtTime(Math.max(20, o.f2), t0 + o.dur);
    if (o.detune) osc.detune.value = o.detune;
    const g = ctx.createGain();
    const vol = o.vol ?? 0.12;
    const atk = o.attack ?? 0.005;
    g.gain.setValueAtTime(0.0001, t0);
    g.gain.linearRampToValueAtTime(vol, t0 + atk);
    g.gain.exponentialRampToValueAtTime(0.0001, t0 + o.dur);
    osc.connect(g);
    g.connect(dest ?? this.sfxGain ?? ctx.destination);
    osc.start(t0);
    osc.stop(t0 + o.dur + 0.02);
  }

  private noiseBurst(dur: number, vol: number, at = 0, freq = 1200, sweepTo = 200, q = 0.8): void {
    const ctx = this.ctx;
    if (!ctx || !this.noise) return;
    const t0 = ctx.currentTime + at;
    const src = ctx.createBufferSource();
    src.buffer = this.noise;
    const filt = ctx.createBiquadFilter();
    filt.type = "lowpass";
    filt.Q.value = q;
    filt.frequency.setValueAtTime(freq, t0);
    filt.frequency.exponentialRampToValueAtTime(Math.max(60, sweepTo), t0 + dur);
    const g = ctx.createGain();
    g.gain.setValueAtTime(vol, t0);
    g.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
    src.connect(filt);
    filt.connect(g);
    g.connect(this.sfxGain ?? ctx.destination);
    src.start(t0);
    src.stop(t0 + dur + 0.02);
  }

  // ---------------- sound effects ----------------
  jump(): void {
    this.tone({ f: 330, f2: 720, dur: 0.13, type: "square", vol: 0.09 });
  }
  shoot(weapon: string): void {
    if (weapon === "spread") {
      this.tone({ f: 520, f2: 190, dur: 0.1, type: "square", vol: 0.07 });
      this.noiseBurst(0.06, 0.05, 0, 2400, 500);
    } else if (weapon === "laser") {
      this.tone({ f: 1500, f2: 420, dur: 0.11, type: "sawtooth", vol: 0.055 });
    } else {
      this.tone({ f: 900, f2: 300, dur: 0.07, type: "square", vol: 0.06 });
    }
  }
  hit(): void {
    this.tone({ f: 260, f2: 120, dur: 0.05, type: "square", vol: 0.05 });
    this.noiseBurst(0.04, 0.04, 0, 3000, 800);
  }
  explode(big = false): void {
    this.noiseBurst(big ? 0.55 : 0.3, big ? 0.28 : 0.16, 0, big ? 1500 : 2000, 90);
    this.tone({ f: big ? 160 : 220, f2: 40, dur: big ? 0.5 : 0.26, type: "triangle", vol: big ? 0.2 : 0.12 });
  }
  podBreak(): void {
    this.tone({ f: 880, f2: 1320, dur: 0.1, type: "square", vol: 0.07 });
    this.noiseBurst(0.12, 0.08, 0, 2600, 400);
  }
  hurt(): void {
    this.tone({ f: 420, f2: 90, dur: 0.26, type: "sawtooth", vol: 0.13 });
    this.noiseBurst(0.18, 0.1, 0, 1200, 200);
  }
  death(): void {
    this.tone({ f: 500, f2: 60, dur: 0.6, type: "square", vol: 0.13 });
    this.noiseBurst(0.4, 0.12, 0, 1000, 100);
  }
  pickup(): void {
    [660, 880, 1320].forEach((f, i) => this.tone({ f, dur: 0.09, at: i * 0.055, type: "square", vol: 0.08 }));
  }
  oneUp(): void {
    [523, 659, 784, 1047, 1319].forEach((f, i) => this.tone({ f, dur: 0.11, at: i * 0.07, type: "square", vol: 0.08 }));
  }
  warning(): void {
    for (let i = 0; i < 3; i++) {
      this.tone({ f: 720, dur: 0.16, at: i * 0.34, type: "square", vol: 0.07 });
      this.tone({ f: 540, dur: 0.16, at: i * 0.34 + 0.17, type: "square", vol: 0.07 });
    }
  }
  stageClear(): void {
    const notes = [523, 659, 784, 1047, 988, 1047, 1319];
    const times = [0, 0.1, 0.2, 0.32, 0.5, 0.6, 0.74];
    notes.forEach((f, i) => {
      this.tone({ f, dur: 0.24, at: times[i], type: "square", vol: 0.085 });
      this.tone({ f: f / 2, dur: 0.24, at: times[i], type: "triangle", vol: 0.09 });
    });
  }
  gameOver(): void {
    [392, 330, 262, 196, 147].forEach((f, i) => {
      this.tone({ f, dur: 0.34, at: i * 0.22, type: "square", vol: 0.1 });
      this.tone({ f: f / 2, dur: 0.36, at: i * 0.22, type: "triangle", vol: 0.1 });
    });
  }
  start(): void {
    [392, 523, 659, 784].forEach((f, i) => this.tone({ f, dur: 0.1, at: i * 0.07, type: "square", vol: 0.085 }));
  }
  bossHit(): void {
    this.tone({ f: 180, f2: 80, dur: 0.06, type: "square", vol: 0.06 });
  }

  // ---------------- music ----------------
  private static BASS = [0, 0, 7, 0, 5, 5, 0, 0, 3, 3, 10, 3, 5, 5, 7, 7];
  private static LEAD = [12, 19, 24, 19, 15, 19, 24, 27, 12, 19, 24, 19, 15, 22, 19, 12];
  private static LEAD_B = [12, 15, 19, 24, 19, 15, 12, 15, 17, 19, 22, 24, 19, 15, 12, 12];

  startMusic(): void {
    this.unlock();
    if (!this.ctx || this.playing) return;
    this.playing = true;
    this.step = 0;
    this.nextTime = this.ctx.currentTime + 0.08;
    this.timer = window.setInterval(() => this.schedule(), 25);
  }

  stopMusic(): void {
    this.playing = false;
    if (this.timer !== null) {
      window.clearInterval(this.timer);
      this.timer = null;
    }
    try {
      if (this.ctx && this.master) {
        this.master.gain.cancelScheduledValues(this.ctx.currentTime);
      }
    } catch {
      /* ignore */
    }
  }

  /** Pause/resume the sequencer without losing the song position. */
  setSuspended(s: boolean): void {
    this.suspended = s;
    if (!this.ctx) return;
    try {
      if (s) void this.ctx.suspend();
      else if (!this.muted) void this.ctx.resume();
    } catch {
      /* ignore */
    }
  }

  private schedule(): void {
    const ctx = this.ctx;
    if (!ctx || !this.playing || !this.musicGain) return;
    if (ctx.state !== "running") return;
    const stepDur = 0.128;
    while (this.nextTime < ctx.currentTime + 0.14) {
      const s = this.step % 16;
      const bar = Math.floor(this.step / 16) % 4;
      const root = 110; // A2
      // bass (triangle)
      const b = AudioEngine.BASS[s];
      this.tone(
        { f: root * Math.pow(2, b / 12), dur: stepDur * 0.92, type: "triangle", vol: 0.16, at: this.nextTime - ctx.currentTime },
        this.musicGain
      );
      // lead arpeggio (square), one octave above the bass register
      const lead = bar % 2 === 0 ? AudioEngine.LEAD : AudioEngine.LEAD_B;
      const l = lead[s] + (bar === 3 ? 12 : 0);
      this.tone(
        {
          f: root * Math.pow(2, l / 12),
          dur: stepDur * 0.72,
          type: "square",
          vol: 0.055,
          at: this.nextTime - ctx.currentTime,
          attack: 0.004,
        },
        this.musicGain
      );
      // hats on off-beats
      if (s % 4 === 2 && this.noise && this.musicGain) {
        const t0 = this.nextTime;
        const src = ctx.createBufferSource();
        src.buffer = this.noise;
        const hp = ctx.createBiquadFilter();
        hp.type = "highpass";
        hp.frequency.value = 5000;
        const g = ctx.createGain();
        g.gain.setValueAtTime(0.035, t0);
        g.gain.exponentialRampToValueAtTime(0.0001, t0 + 0.05);
        src.connect(hp);
        hp.connect(g);
        g.connect(this.musicGain);
        src.start(t0);
        src.stop(t0 + 0.07);
      }
      this.nextTime += stepDur;
      this.step++;
    }
  }
}

export const audio = new AudioEngine();
