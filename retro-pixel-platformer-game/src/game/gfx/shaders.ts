// GLSL for the 2D compositor. All coordinates are in the 480x270 virtual space, y down.

export const QUAD_VS = `#version 300 es
out vec2 uv;
void main() {
  vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  uv = p;
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;

const HEAD = `#version 300 es
precision highp float;
in vec2 uv;
out vec4 o;
`;

// Off-screen textures are rendered bottom-up, canvas uploads are top-down.
export const BLUR_FS = HEAD + `
uniform sampler2D src;
uniform vec2 step_;
uniform bool flip;
uniform float threshold;
void main() {
  vec2 p = flip ? vec2(uv.x, 1.0 - uv.y) : uv;
  vec4 c = texture(src, p) * 0.227;
  for (int i = 1; i <= 3; i++) {
    float w = i == 1 ? 0.195 : i == 2 ? 0.122 : 0.07;
    c += (texture(src, p + step_ * float(i)) + texture(src, p - step_ * float(i))) * w;
  }
  o = max(c - threshold, 0.0);
}`;

export const SCENE_FS = HEAD + `
#define MAX_LIGHTS 24
uniform sampler2D bgTex, worldTex, matTex, normTex, emisTex, bgBlur, glow;
uniform float emissive;
uniform vec4 lightPos[MAX_LIGHTS];   // x, y, radius, intensity
uniform vec3 lightCol[MAX_LIGHTS];
uniform int lightCount, shadowSteps;
uniform float softness, time, camX, wet, cover, rain, fogAmt, night;
uniform vec3 ambient, sunCol, skyTint, fogCol;
uniform vec2 sunPos;
uniform bool useGi, useAo, useRefl, useWater, useFog, useMat, useDof, useShafts;

const vec2 VIEW = vec2(480.0, 270.0);
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + 1.0), f.x), f.y);
}
vec4 world(vec2 p) { return texture(worldTex, p / VIEW); }
vec3 behind(vec2 p) { return texture(bgTex, p / VIEW).rgb * skyTint; }

// 1 = lit, towards 0 = blocked by tiles or sprites between p and the light
float visibility(vec2 p, vec2 to, float reach) {
  if (shadowSteps == 0) return 1.0;
  vec2 d = to - p;
  float len = min(length(d), reach);
  vec2 dir = normalize(d + 0.001);
  float jitter = hash(floor(p * 2.0));
  float vis = 1.0;
  for (int i = 0; i < shadowSteps; i++) {
    float t = 2.0 + (float(i) + jitter * softness) / float(shadowSteps) * len;
    float spread = softness * t * 0.06;
    vec2 q = p + dir * t + vec2(-dir.y, dir.x) * (jitter - 0.5) * spread;
    vis -= world(q).a * (1.6 / float(shadowSteps)) * 2.0;
    if (vis <= 0.0) return 0.0;
  }
  return vis;
}

void main() {
  vec2 p = vec2(uv.x, 1.0 - uv.y) * VIEW;
  vec4 w = world(p);
  vec4 m = texture(matTex, p / VIEW);   // r gloss, g depth below surface, b metal/water
  bool water = m.a > 0.5 && m.r > 0.9 && m.b > 0.9;

  // ---- background with distance haze and depth of field
  vec3 bg = behind(p);
  if (useDof) bg = mix(bg, texture(bgBlur, uv).rgb * skyTint, 0.55);
  vec2 sunDir = normalize(sunPos - p + 0.001);
  // silhouettes of the play layer fall faintly on the scenery behind it
  if (shadowSteps > 0) bg *= 1.0 - 0.22 * world(p + sunDir * vec2(9.0, 7.0)).a * (1.0 - night * 0.6);
  if (useShafts && night < 0.9) {
    float open_ = 0.0;
    for (int i = 1; i <= 20; i++) open_ += 1.0 - world(mix(p, sunPos, float(i) / 22.0)).a;
    float fall = exp(-length(p - sunPos) / 130.0);
    float rays = 0.6 + 0.4 * noise(vec2(atan(p.y - sunPos.y, p.x - sunPos.x) * 14.0, time * 0.4));
    bg += sunCol * pow(open_ / 20.0, 3.0) * fall * rays * 0.7 * smoothstep(-10.0, 80.0, p.y - sunPos.y) * (1.0 - night);
  }
  if (useFog) {
    float n = noise(vec2((p.x + camX * 0.4) / 70.0 + time * 0.12, p.y / 28.0)) * 0.6 + noise(vec2((p.x + camX * 0.6) / 30.0 + time * 0.3, p.y / 14.0)) * 0.4;
    float f = fogAmt * smoothstep(70.0, 250.0, p.y) * (0.35 + n * 0.75);
    bg = mix(bg, fogCol, clamp(f, 0.0, 0.7));
  }

  // ---- authored normal maps for tiles and sprites
  vec3 n = vec3(0.0, 0.0, 1.0);
  vec4 nm = texture(normTex, p / VIEW);
  if (useMat && w.a > 0.5 && nm.a > 0.5) n = normalize(nm.rgb * 2.0 - 1.0);
  float gloss = m.a > 0.5 ? m.r : 0.25;
  float metal = m.a > 0.5 && !water ? m.b : 0.0;
  if (w.a > 0.5) gloss = mix(gloss, 0.85, wet * 0.6);

  // ---- ambient occlusion: darker under overhangs and in corners
  float ao = 1.0;
  if (useAo) {
    float occ = world(p + vec2(0, -5)).a + world(p + vec2(0, -11)).a * 0.6 + world(p + vec2(-6, -3)).a * 0.5 + world(p + vec2(6, -3)).a * 0.5;
    ao = 1.0 - (w.a > 0.5 ? 0.0 : occ * 0.11);
  }

  // ---- lighting
  vec3 sun3 = normalize(vec3(sunDir, 0.7));
  float sunVis = w.a > 0.5 ? 1.0 : visibility(p, sunPos, mix(70.0, 26.0, clamp((270.0 - sunPos.y) / 230.0, 0.0, 1.0)));
  vec3 lit = ambient + sunCol * max(dot(n, sun3), 0.0) * (0.45 + 0.55 * sunVis);
  vec3 spec = vec3(0.0);
  vec3 air = vec3(0.0);
  for (int i = 0; i < MAX_LIGHTS; i++) {
    if (i >= lightCount) break;
    vec2 d = lightPos[i].xy - p;
    float dist = length(d), rad = lightPos[i].z;
    if (dist >= rad) continue;
    float att = 1.0 - dist / rad;
    att *= att * lightPos[i].w;
    vec3 ld = normalize(vec3(d, 22.0));
    float vis = w.a > 0.5 ? 1.0 : mix(0.3, 1.0, visibility(p, lightPos[i].xy, dist));
    float diff = useMat ? max(dot(n, ld), 0.0) : 1.0;
    lit += lightCol[i] * att * diff * vis;
    if (useMat && w.a > 0.5) spec += lightCol[i] * att * pow(max(dot(n, normalize(ld + vec3(0, 0, 1))), 0.0), 8.0 + gloss * 50.0) * gloss;
    air += lightCol[i] * att * vis;
  }
  if (useMat && w.a > 0.5) spec += sunCol * pow(max(dot(n, normalize(sun3 + vec3(0, 0, 1))), 0.0), 8.0 + gloss * 50.0) * gloss * 0.6;
  // bounced colour from nearby glowing things
  if (useGi) lit += texture(glow, uv).rgb * 0.6 + behind(vec2(p.x, max(p.y - 40.0, 0.0))) * 0.07;

  vec3 albedo = w.a > 0.001 ? w.rgb / w.a : vec3(0.0);
  vec3 surf = albedo * lit * (1.0 - wet * 0.14) + spec * mix(vec3(1.0), albedo * 1.6, metal);
  vec3 col = mix(bg * ao + air * (0.08 + fogAmt * 0.22), surf, w.a);

  // ---- wet ground and platforms mirror what stands on them
  if (useRefl && wet > 0.01 && m.a > 0.5 && !water && w.a > 0.5) {
    float depth = m.g * 32.0;
    float puddle = smoothstep(0.42, 0.7, noise(vec2((p.x + camX) / 26.0, floor((p.y - depth) / 8.0))));
    float ripple = sin((p.x + camX) * 0.9 + time * 7.0) * 0.6 * puddle + sin(depth * 2.0 - time * 9.0) * 0.5 * rain;
    vec2 q = vec2(p.x + ripple, p.y - depth * 2.0 - 1.0);
    vec4 obj = world(q);
    vec3 mirror = mix(behind(q), obj.rgb / max(obj.a, 0.001) * ambient, obj.a) + texture(glow, vec2(q.x / VIEW.x, 1.0 - q.y / VIEW.y)).rgb;
    float k = wet * clamp(gloss * (0.55 + 0.6 * puddle), 0.0, 0.85) * clamp(1.0 - depth / 28.0, 0.0, 1.0);
    col = mix(col, mirror, k);
    // rain rings on puddles
    vec2 cell = vec2(floor((p.x + camX) / 18.0), floor(time * 3.0));
    float age = fract(time * 3.0);
    float ring = abs(length(vec2(mod(p.x + camX, 18.0) - 9.0, depth * 3.0 - 6.0)) - age * 8.0);
    col += rain * step(0.55, hash(cell)) * smoothstep(1.2, 0.0, ring) * (1.0 - age) * puddle * 0.45;
  }

  // ---- water in the pits: refraction, reflection, waves
  if (water && useWater && w.a < 0.5) {
    float depth = m.g * 32.0;
    float wave = sin((p.x + camX) * 0.22 + time * 2.6) * 1.4 + sin((p.x + camX) * 0.57 - time * 3.7) * 0.8;
    if (depth + wave * 0.6 > 1.0) {
      vec2 q = vec2(p.x + wave * (0.5 + depth * 0.12), p.y - depth * 2.0 + wave);
      vec4 obj = world(q);
      vec3 mirror = mix(behind(q), obj.rgb * ambient, obj.a);
      vec3 deep = behind(p + vec2(wave, 0.0)) * vec3(0.18, 0.4, 0.5) + vec3(0.01, 0.05, 0.1) * ambient;
      col = mix(deep, mirror, clamp(0.55 - depth / 60.0, 0.1, 0.55));
      col += air * 0.35 + smoothstep(2.6, 1.0, depth + wave * 0.6) * (0.25 + 0.25 * (1.0 - night));
    }
  }

  // ---- settled snow on exposed top edges
  if (cover > 0.01 && w.a > 0.5 && m.a > 0.5 && world(p - vec2(0.0, 2.0 + noise(vec2((p.x + camX) / 5.0, 0.0)) * 2.0)).a < 0.5)
    col = mix(col, vec3(0.9, 0.95, 1.0) * (ambient + 0.12), cover * 0.9);

  vec4 e = texture(emisTex, p / VIEW);
  col = col * (1.0 - e.a) + e.rgb * emissive;
  o = vec4(col, 1.0);
}`;

// Rain and snow are positioned entirely on the GPU from the instance id.
export const PRECIP_VS = `#version 300 es
uniform float time, camX, wind;
uniform bool snow;
out float fade;
float hash(float n) { return fract(sin(n * 91.3458) * 47453.5453); }
void main() {
  float id = float(gl_InstanceID);
  float depth = 0.4 + 0.6 * hash(id * 1.7);
  float fall = (snow ? 34.0 : 330.0) * depth;
  float x = hash(id) * 520.0 + time * wind * depth * (snow ? 0.5 : 1.0) - camX * depth;
  float y = mod(hash(id * 3.1) * 300.0 + time * fall, 290.0) - 10.0;
  if (snow) x += sin(time * 1.3 + id) * 7.0;
  x = mod(x, 520.0) - 20.0;
  vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  vec2 size = snow ? vec2(depth * 2.2) : vec2(0.6, 9.0 * depth);
  vec2 p = vec2(x, y) + corner * size;
  if (!snow) p.x += corner.y * size.y * wind / fall;
  fade = depth;
  gl_Position = vec4(p.x / 240.0 - 1.0, 1.0 - p.y / 135.0, 0.0, 1.0);
}`;

export const PRECIP_FS = `#version 300 es
precision highp float;
uniform bool snow;
uniform float amount;
in float fade;
out vec4 o;
void main() {
  float a = (snow ? 0.85 : 0.4) * fade * amount;
  vec3 c = snow ? vec3(0.95, 0.97, 1.0) : vec3(0.65, 0.78, 1.0);
  o = vec4(c * a, a);
}`;

export const POST_FS = HEAD + `
uniform sampler2D scene, bloom1, bloom2, bright, uiTex;
uniform bool hasBright;
uniform float time, zoom, camSpeed, brightness, contrast, gamma, exposure, flare, night;
uniform vec2 sunPos, texel, focus;
uniform bool useBloom, useVignette, useGrain, useChroma, useSharpen, useScan, useAa, usePost;

vec3 take(vec2 q) { return texture(scene, q).rgb; }
void main() {
  vec2 f = vec2(focus.x / 480.0, 1.0 - focus.y / 270.0);
  vec2 q = f + (uv - f) / zoom;
  vec3 c = take(q);
  if (useAa) c = c * 0.5 + 0.125 * (take(q + vec2(texel.x, 0)) + take(q - vec2(texel.x, 0)) + take(q + vec2(0, texel.y)) + take(q - vec2(0, texel.y)));
  if (usePost) {
    if (useChroma) {
      vec2 off = (uv - 0.5) * 0.004;
      c.r = take(q + off).r;
      c.b = take(q - off).b;
    }
    if (abs(camSpeed) > 0.5) {
      // only the upper scenery streaks, so the action stays sharp
      float k = smoothstep(0.5, 0.95, uv.y);
      for (int i = 1; i <= 3; i++) c = mix(c, take(q + vec2(camSpeed / 480.0 * float(i) * 0.35, 0.0)), k * 0.2);
    }
    if (useSharpen) c += (c * 4.0 - take(q + vec2(texel.x, 0)) - take(q - vec2(texel.x, 0)) - take(q + vec2(0, texel.y)) - take(q - vec2(0, texel.y))) * 0.12;
    if (useBloom) c += texture(bloom1, q).rgb * 0.55 + texture(bloom2, q).rgb * 0.6;
    if (hasBright) c += texture(bright, q).rgb * 0.6;
    if (flare > 0.0) {
      vec2 sun = vec2(sunPos.x / 480.0, 1.0 - sunPos.y / 270.0);
      vec2 axis = vec2(0.5) - sun;
      for (int i = 1; i <= 3; i++) {
        vec2 d = (uv - (sun + axis * float(i) * 0.6)) * vec2(1.78, 1.0);
        c += vec3(0.5, 0.35 + 0.1 * float(i), 0.6) * smoothstep(0.02 + 0.015 * float(i), 0.0, length(d)) * 0.12 * flare;
      }
    }
    c *= exposure;
    // tone map: leave mid-tones alone, roll off highlights
    vec3 over = max(c - 0.8, 0.0);
    c = min(c, 0.8) + 0.2 * (1.0 - exp(-over / 0.55));
    // grade: cool shadows, warm highlights
    float l = dot(c, vec3(0.3, 0.59, 0.11));
    c = mix(vec3(l), c, 1.08) + mix(vec3(-0.012, 0.0, 0.025), vec3(0.02, 0.008, -0.015), l);
    if (useVignette) c *= 1.0 - 0.35 * smoothstep(0.35, 0.85, length((uv - 0.5) * vec2(1.15, 1.0)));
    if (useGrain) c += (fract(sin(dot(uv * 700.0 + fract(time), vec2(12.99, 78.23))) * 43758.5) - 0.5) * 0.045;
  }
  c = (c - 0.5) * contrast + 0.5 + brightness;
  c = pow(max(c, 0.0), vec3(1.0 / gamma));
  if (useScan && mod(floor(uv.y * 270.0), 2.0) < 0.5) c *= 0.9;
  vec4 ui = texture(uiTex, vec2(uv.x, 1.0 - uv.y));
  o = vec4(c * (1.0 - ui.a) + ui.rgb, 1.0);
}`;
