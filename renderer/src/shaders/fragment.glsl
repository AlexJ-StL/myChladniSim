uniform vec2 u_resolution;
uniform int u_mode;
uniform int u_palette;
uniform float u_sharpness;

// Smooth procedural color palettes mapped from t in [0, 1]
vec3 paletteClassicChladni(float t) {
  // Dark obsidian slate plate to warm shimmering gold/ivory sand
  vec3 c0 = vec3(0.03, 0.035, 0.045);
  vec3 c1 = vec3(0.24, 0.17, 0.09);
  vec3 c2 = vec3(0.76, 0.59, 0.25);
  vec3 c3 = vec3(0.99, 0.94, 0.78);
  if (t < 0.35) return mix(c0, c1, t / 0.35);
  if (t < 0.72) return mix(c1, c2, (t - 0.35) / 0.37);
  return mix(c2, c3, (t - 0.72) / 0.28);
}

vec3 paletteViridis(float t) {
  vec3 c0 = vec3(0.267, 0.005, 0.329);
  vec3 c1 = vec3(0.229, 0.322, 0.545);
  vec3 c2 = vec3(0.128, 0.567, 0.551);
  vec3 c3 = vec3(0.369, 0.789, 0.383);
  vec3 c4 = vec3(0.993, 0.906, 0.144);
  if (t < 0.25) return mix(c0, c1, t * 4.0);
  if (t < 0.50) return mix(c1, c2, (t - 0.25) * 4.0);
  if (t < 0.75) return mix(c2, c3, (t - 0.50) * 4.0);
  return mix(c3, c4, (t - 0.75) * 4.0);
}

vec3 palettePlasma(float t) {
  vec3 c0 = vec3(0.050, 0.030, 0.528);
  vec3 c1 = vec3(0.494, 0.012, 0.658);
  vec3 c2 = vec3(0.798, 0.280, 0.469);
  vec3 c3 = vec3(0.973, 0.580, 0.254);
  vec3 c4 = vec3(0.940, 0.975, 0.131);
  if (t < 0.25) return mix(c0, c1, t * 4.0);
  if (t < 0.50) return mix(c1, c2, (t - 0.25) * 4.0);
  if (t < 0.75) return mix(c2, c3, (t - 0.50) * 4.0);
  return mix(c3, c4, (t - 0.75) * 4.0);
}

vec3 paletteInferno(float t) {
  vec3 c0 = vec3(0.001, 0.000, 0.014);
  vec3 c1 = vec3(0.342, 0.062, 0.429);
  vec3 c2 = vec3(0.736, 0.216, 0.330);
  vec3 c3 = vec3(0.978, 0.558, 0.035);
  vec3 c4 = vec3(0.988, 0.998, 0.645);
  if (t < 0.25) return mix(c0, c1, t * 4.0);
  if (t < 0.50) return mix(c1, c2, (t - 0.25) * 4.0);
  if (t < 0.75) return mix(c2, c3, (t - 0.50) * 4.0);
  return mix(c3, c4, (t - 0.75) * 4.0);
}

vec3 paletteMagma(float t) {
  vec3 c0 = vec3(0.001, 0.000, 0.014);
  vec3 c1 = vec3(0.232, 0.059, 0.438);
  vec3 c2 = vec3(0.550, 0.161, 0.506);
  vec3 c3 = vec3(0.871, 0.289, 0.409);
  vec3 c4 = vec3(0.987, 0.991, 0.750);
  if (t < 0.25) return mix(c0, c1, t * 4.0);
  if (t < 0.50) return mix(c1, c2, (t - 0.25) * 4.0);
  if (t < 0.75) return mix(c2, c3, (t - 0.50) * 4.0);
  return mix(c3, c4, (t - 0.75) * 4.0);
}

vec3 paletteElectricCyan(float t) {
  vec3 c0 = vec3(0.01, 0.04, 0.09);
  vec3 c1 = vec3(0.03, 0.28, 0.48);
  vec3 c2 = vec3(0.05, 0.72, 0.92);
  vec3 c3 = vec3(0.88, 0.99, 1.00);
  if (t < 0.35) return mix(c0, c1, t / 0.35);
  if (t < 0.72) return mix(c1, c2, (t - 0.35) / 0.37);
  return mix(c2, c3, (t - 0.72) / 0.28);
}

vec3 paletteNeonSunset(float t) {
  vec3 c0 = vec3(0.06, 0.02, 0.14);
  vec3 c1 = vec3(0.55, 0.08, 0.46);
  vec3 c2 = vec3(0.98, 0.34, 0.32);
  vec3 c3 = vec3(1.00, 0.88, 0.42);
  if (t < 0.33) return mix(c0, c1, t / 0.33);
  if (t < 0.66) return mix(c1, c2, (t - 0.33) / 0.33);
  return mix(c2, c3, (t - 0.66) / 0.34);
}

vec3 getColor(float t) {
  t = clamp(t, 0.0, 1.0);
  if (u_palette == 0) return paletteClassicChladni(t);
  if (u_palette == 1) return paletteViridis(t);
  if (u_palette == 2) return palettePlasma(t);
  if (u_palette == 3) return paletteInferno(t);
  if (u_palette == 4) return paletteMagma(t);
  if (u_palette == 5) return paletteElectricCyan(t);
  if (u_palette == 6) return paletteNeonSunset(t);
  return vec3(t);
}

void main() {
  float norm = v_height;
  if (!u_surface) {
    vec2 uv = gl_FragCoord.xy / u_resolution;
    vec2 unused;
    norm = wave(vec2(uv.x, 1.0 - uv.y), u_resolution.x / u_resolution.y, unused);
  }

  float val = 0.0;

  if (u_mode == 0) {
    // Wave Field (signed amplitude mapped from [-1, 1] to [0, 1])
    val = 0.5 + 0.5 * norm;
  } else if (u_mode == 1) {
    // Nodal Map / Chladni Sand (highlights zero-crossing lines where |Z| ≈ 0)
    float absZ = abs(norm);
    float sand = exp(-(absZ * absZ) / (2.0 * u_sharpness * u_sharpness));
    val = pow(sand, 1.35);
  } else {
    // Interference Energy (|Z| heatmap)
    val = abs(norm);
  }

  vec3 col = getColor(val);
  if (u_surface) {
    vec3 normal = normalize(v_normal);
    vec3 light = normalize(vec3(-0.55, 0.85, 0.4));
    float diffuse = max(dot(normal, light), 0.0);
    float highlight = pow(max(dot(normal, normalize(vec3(-0.3, 1.0, 0.5))), 0.0), 18.0);
    col = (col + vec3(0.055, 0.075, 0.115)) * (0.42 + 0.68 * diffuse);
    col += vec3(0.22, 0.27, 0.36) * highlight;
  }
  gl_FragColor = vec4(col, 1.0);
}
