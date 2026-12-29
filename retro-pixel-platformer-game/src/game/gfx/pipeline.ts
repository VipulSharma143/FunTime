// WebGL2 compositor. The renderer paints pixel-art layers on 2D canvases; this
// lights them, adds reflections and weather, and post-processes the result.

import { BLUR_FS, POST_FS, PRECIP_FS, PRECIP_VS, QUAD_VS, SCENE_FS } from "./shaders";
import { gfx } from "./settings";
import type { RGB, Sky } from "./atmosphere";

export interface Light {
  x: number;
  y: number;
  r: number;
  color: RGB;
  power: number;
}

export interface Layers {
  bg: HTMLCanvasElement;
  world: HTMLCanvasElement;
  mat: HTMLCanvasElement;
  norm: HTMLCanvasElement;
  emis: HTMLCanvasElement;
  ui: HTMLCanvasElement;
}

export interface FrameInfo {
  sky: Sky;
  lights: Light[];
  time: number;
  camX: number;
  camSpeed: number;
  zoom: number;
  focus: [number, number];
}

interface Target {
  tex: WebGLTexture;
  fbo: WebGLFramebuffer;
  w: number;
  h: number;
  hdr: boolean;
}

interface Program {
  p: WebGLProgram;
  loc: Map<string, WebGLUniformLocation | null>;
}

const W = 480;
const H = 270;
const MAX_LIGHTS = 24;

export class Pipeline {
  private gl: WebGL2RenderingContext;
  private scene!: Program;
  private blur!: Program;
  private precip!: Program;
  private post!: Program;
  private tex: Record<keyof Layers, WebGLTexture>;
  private targets = new Map<string, Target>();
  private scale = 0;
  private dynamicCap = 3;
  private slow = 0;
  private lastFrame = 0;
  private float = false;
  lost = false;

  /** Returns null when WebGL2 is unavailable so the caller can fall back to 2D. */
  static create(canvas: HTMLCanvasElement): Pipeline | null {
    if (typeof WebGL2RenderingContext === "undefined") return null;
    const gl = canvas.getContext("webgl2", { alpha: false, antialias: false, powerPreference: "high-performance" });
    if (!gl) return null;
    try {
      return new Pipeline(canvas, gl);
    } catch (err) {
      console.warn("graphics pipeline disabled", err);
      return null;
    }
  }

  private constructor(private canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.tex = {} as Record<keyof Layers, WebGLTexture>;
    this.init();
    canvas.addEventListener("webglcontextlost", (e) => {
      e.preventDefault();
      this.lost = true;
    });
    canvas.addEventListener("webglcontextrestored", () => {
      this.targets.clear();
      this.scale = 0;
      this.init();
      this.lost = false;
    });
  }

  private init(): void {
    // half-float targets keep values above white for real HDR
    this.float = !!this.gl.getExtension("EXT_color_buffer_float");
    this.scene = this.program(QUAD_VS, SCENE_FS);
    this.blur = this.program(QUAD_VS, BLUR_FS);
    this.precip = this.program(PRECIP_VS, PRECIP_FS);
    this.post = this.program(QUAD_VS, POST_FS);
    for (const k of ["bg", "world", "mat", "norm", "emis", "ui"] as const) this.tex[k] = this.texture(k !== "emis" && k !== "ui");
  }

  private program(vs: string, fs: string): Program {
    const gl = this.gl;
    const p = gl.createProgram()!;
    for (const [type, src] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]] as const) {
      const s = gl.createShader(type)!;
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? "shader error");
      gl.attachShader(p, s);
    }
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) ?? "link error");
    return { p, loc: new Map() };
  }

  private texture(nearest: boolean): WebGLTexture {
    const gl = this.gl;
    const t = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, t);
    const filter = nearest ? gl.NEAREST : gl.LINEAR;
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return t;
  }

  private target(name: string, w: number, h: number): Target {
    const gl = this.gl;
    let t = this.targets.get(name);
    const hdr = this.float && gfx.hdr;
    if (t && t.w === w && t.h === h && t.hdr === hdr) return t;
    if (t) {
      gl.deleteTexture(t.tex);
      gl.deleteFramebuffer(t.fbo);
    }
    const tex = this.texture(false);
    gl.texImage2D(gl.TEXTURE_2D, 0, hdr ? gl.RGBA16F : gl.RGBA8, w, h, 0, gl.RGBA, hdr ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    t = { tex, fbo, w, h, hdr };
    this.targets.set(name, t);
    return t;
  }

  private u(prog: Program, name: string): WebGLUniformLocation | null {
    let l = prog.loc.get(name);
    if (l === undefined) {
      l = this.gl.getUniformLocation(prog.p, name);
      prog.loc.set(name, l);
    }
    return l;
  }

  private set(prog: Program, values: Record<string, number | boolean | number[]>): void {
    const gl = this.gl;
    for (const [name, v] of Object.entries(values)) {
      const l = this.u(prog, name);
      if (typeof v === "boolean") gl.uniform1i(l, v ? 1 : 0);
      else if (typeof v === "number") gl.uniform1f(l, v);
      else if (v.length === 2) gl.uniform2fv(l, v);
      else gl.uniform3fv(l, v);
    }
  }

  private bind(prog: Program, textures: Record<string, WebGLTexture>): void {
    const gl = this.gl;
    Object.entries(textures).forEach(([name, t], i) => {
      gl.activeTexture(gl.TEXTURE0 + i);
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.uniform1i(this.u(prog, name), i);
    });
  }

  private draw(into: Target | null): void {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, into?.fbo ?? null);
    gl.viewport(0, 0, into?.w ?? this.canvas.width, into?.h ?? this.canvas.height);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  /** Separable gaussian at a lower resolution. */
  private blurred(name: string, src: WebGLTexture, w: number, h: number, flip: boolean, threshold = 0): WebGLTexture {
    const a = this.target(name + "a", w, h);
    const b = this.target(name + "b", w, h);
    const gl = this.gl;
    gl.useProgram(this.blur.p);
    this.bind(this.blur, { src });
    this.set(this.blur, { step_: [1 / w, 0], flip, threshold });
    this.draw(a);
    this.bind(this.blur, { src: a.tex });
    this.set(this.blur, { step_: [0, 1 / h], flip: false, threshold: 0 });
    this.draw(b);
    return b.tex;
  }

  /** Drop resolution after sustained slow frames. */
  private adapt(): void {
    const now = performance.now();
    const dt = now - this.lastFrame;
    this.lastFrame = now;
    if (!gfx.dynamicRes) {
      this.dynamicCap = 3;
      return;
    }
    if (dt > 250) return; // tab was hidden
    const budget = gfx.fpsLimit ? 1000 / gfx.fpsLimit + 6 : 23;
    this.slow = dt > budget ? this.slow + 1 : Math.max(0, this.slow - 2);
    if (this.slow > 90 && this.dynamicCap > 1) {
      this.dynamicCap -= 1;
      this.slow = 0;
    }
  }

  /** Re-arm dynamic resolution, e.g. after the player picks a new preset. */
  resetAdaptive(): void {
    this.dynamicCap = 3;
    this.slow = 0;
  }

  render(layers: Layers, f: FrameInfo): void {
    if (this.lost) return;
    const gl = this.gl;
    this.adapt();
    const scale = Math.min(gfx.scale, this.dynamicCap);
    if (scale !== this.scale) {
      this.scale = scale;
      this.canvas.width = W * scale;
      this.canvas.height = H * scale;
    }
    for (const k of ["bg", "world", "mat", "norm", "emis", "ui"] as const) {
      gl.bindTexture(gl.TEXTURE_2D, this.tex[k]);
      // the material map is data, so it must not be alpha-multiplied
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, k !== "mat" && k !== "norm");
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, layers[k]);
    }
    gl.disable(gl.BLEND);

    const wantsGlow = gfx.bloom || gfx.gi || gfx.reflections;
    const empty = this.target("empty", 1, 1).tex;
    const glow1 = wantsGlow ? this.blurred("g1", this.tex.emis, W / 2, H / 2, true) : empty;
    const glow2 = wantsGlow ? this.blurred("g2", glow1, W / 4, H / 4, false) : empty;
    const bgBlur = gfx.dof ? this.blurred("bg", this.tex.bg, W / 2, H / 2, true) : empty;

    const sky = f.sky;
    const sunPos = [sky.sunX * W, 200 - sky.elev * 170];
    const lights = f.lights
      .filter((l) => l.x > -l.r && l.x < W + l.r)
      .sort((a, b) => Math.abs(a.x - f.focus[0]) - Math.abs(b.x - f.focus[0]))
      .slice(0, Math.min(MAX_LIGHTS, gfx.lights));
    const pos = new Float32Array(MAX_LIGHTS * 4);
    const col = new Float32Array(MAX_LIGHTS * 3);
    lights.forEach((l, i) => {
      // lamps and glows matter more after dark
      pos.set([l.x, l.y, l.r, l.power * (0.45 + 0.75 * sky.night)], i * 4);
      col.set(l.color, i * 3);
    });

    const scene = this.target("scene", W * scale, H * scale);
    const s = this.scene;
    gl.useProgram(s.p);
    this.bind(s, { bgTex: this.tex.bg, worldTex: this.tex.world, matTex: this.tex.mat, emisTex: this.tex.emis, normTex: this.tex.norm, bgBlur, glow: glow2 });
    gl.uniform4fv(this.u(s, "lightPos[0]"), pos);
    gl.uniform3fv(this.u(s, "lightCol[0]"), col);
    gl.uniform1i(this.u(s, "lightCount"), lights.length);
    gl.uniform1i(this.u(s, "shadowSteps"), gfx.shadows);
    const fogCol = [0.62 * sky.tint[0], 0.7 * sky.tint[1], 0.82 * sky.tint[2]];
    this.set(s, {
      softness: gfx.softness, time: f.time, camX: f.camX, wet: sky.wet, cover: sky.cover, rain: sky.rain,
      fogAmt: sky.fog, night: sky.night, ambient: sky.ambient, sunCol: sky.sun, skyTint: sky.tint, fogCol, sunPos,
      useGi: gfx.gi, useAo: gfx.ao, useRefl: gfx.reflections, useWater: gfx.water, useFog: gfx.fog,
      useMat: gfx.materials, useDof: gfx.dof, useShafts: gfx.shafts,
      emissive: this.float && gfx.hdr ? 2.2 : 1,
    });
    this.draw(scene);

    // rain / snow, drawn into the lit scene
    gl.useProgram(this.precip.p);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    for (const [amount, snow, max] of [[sky.rain, false, 420], [sky.snow, true, 260]] as const) {
      const count = Math.floor(max * gfx.particles * amount);
      if (!count) continue;
      this.set(this.precip, { time: f.time, camX: f.camX, wind: sky.wind, snow, amount });
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, count);
    }
    gl.disable(gl.BLEND);

    // anything brighter than white in the lit scene blooms
    const bright = gfx.bloom && this.float && gfx.hdr ? this.blurred("hdr", scene.tex, W / 2, H / 2, false, 1) : empty;

    const p = this.post;
    gl.useProgram(p.p);
    this.bind(p, { scene: scene.tex, bloom1: glow1, bloom2: glow2, bright, uiTex: this.tex.ui });
    this.set(p, {
      time: f.time, zoom: f.zoom, camSpeed: gfx.motionBlur ? f.camSpeed : 0, brightness: gfx.brightness,
      contrast: gfx.contrast, gamma: gfx.gamma, exposure: gfx.exposure, flare: gfx.flare ? 1 - sky.night : 0,
      night: sky.night, sunPos, texel: [1 / scene.w, 1 / scene.h], focus: f.focus,
      useBloom: gfx.bloom, useVignette: gfx.vignette, useGrain: gfx.grain, useChroma: gfx.chroma,
      hasBright: bright !== empty, useSharpen: gfx.sharpen, useScan: gfx.scanlines, useAa: gfx.aa, usePost: gfx.post,
    });
    this.draw(null);
  }
}
