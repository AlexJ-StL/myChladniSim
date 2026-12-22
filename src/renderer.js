import { MAX_SOURCES } from './simulation.svelte.js';

// --- WebGL Shaders ---
const VERT_SRC = `
  attribute vec2 a_position;
  void main() {
    gl_Position = vec4(a_position, 0.0, 1.0);
  }
`;

const FRAG_SRC = `
  precision highp float;

  uniform vec2 u_resolution;
  uniform float u_time;
  uniform int u_numSources;
  uniform int u_mode;
  uniform int u_palette;
  uniform float u_sharpness;
  uniform vec2 u_pos[${MAX_SOURCES}];
  uniform vec3 u_params[${MAX_SOURCES}]; // x = freq (k), y = amp (A), z = phase (rad)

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
    // Normalize pixel coordinates to [0, 1] with Y flipped so (0,0) is top-left
    vec2 uv = vec2(gl_FragCoord.x / u_resolution.x, 1.0 - gl_FragCoord.y / u_resolution.y);
    float aspect = u_resolution.x / max(u_resolution.y, 1.0);

    float sum = 0.0;
    float totalAmp = 0.0;

    for (int i = 0; i < ${MAX_SOURCES}; i++) {
      if (i >= u_numSources) break;
      vec2 diff = uv - u_pos[i];
      // Correct aspect ratio so circular waves are never stretched
      diff.x *= aspect;
      float dist = length(diff);

      float k = u_params[i].x;
      float amp = u_params[i].y;
      float phase = u_params[i].z;

      // Angular velocity scaled slightly by k for physical wave dispersion feel
      float omega = u_time * (2.2 + k * 0.035);
      sum += amp * sin(dist * k - omega + phase);
      totalAmp += amp;
    }

    float norm = (totalAmp > 0.0001) ? (sum / totalAmp) : 0.0;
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
    gl_FragColor = vec4(col, 1.0);
  }
`;

export function createRenderer(glCanvas, fallbackCanvas) {
  // --- WebGL Initialization ---
  let gl = null;
  let program = null;
  let uniforms = {};
  let buffer = null;

  function initWebGL() {
    try {
      gl = glCanvas.getContext('webgl', { antialias: false, preserveDrawingBuffer: false }) ||
           glCanvas.getContext('experimental-webgl');
      if (!gl) return false;

      program = gl.createProgram();
      const attachShader = (type, src) => {
        const shader = gl.createShader(type);
        gl.shaderSource(shader, src);
        gl.compileShader(shader);
        const compiled = gl.getShaderParameter(shader, gl.COMPILE_STATUS);
        if (compiled) gl.attachShader(program, shader);
        else console.warn('Shader compile error:', gl.getShaderInfoLog(shader));
        // Attached shaders stay alive until their program is deleted.
        gl.deleteShader(shader);
        return compiled;
      };

      if (!attachShader(gl.VERTEX_SHADER, VERT_SRC) ||
          !attachShader(gl.FRAGMENT_SHADER, FRAG_SRC)) return false;
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
        console.warn('Program link error:', gl.getProgramInfoLog(program));
        return false;
      }

      gl.useProgram(program);

      // Fullscreen quad
      const quadVerts = new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]);
      buffer = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, quadVerts, gl.STATIC_DRAW);

      const posLoc = gl.getAttribLocation(program, 'a_position');
      gl.enableVertexAttribArray(posLoc);
      gl.vertexAttribPointer(posLoc, 2, gl.FLOAT, false, 0, 0);

      // Cache uniform locations
      uniforms = {
        resolution: gl.getUniformLocation(program, 'u_resolution'),
        time: gl.getUniformLocation(program, 'u_time'),
        numSources: gl.getUniformLocation(program, 'u_numSources'),
        mode: gl.getUniformLocation(program, 'u_mode'),
        palette: gl.getUniformLocation(program, 'u_palette'),
        sharpness: gl.getUniformLocation(program, 'u_sharpness'),
        pos: gl.getUniformLocation(program, 'u_pos'),
        params: gl.getUniformLocation(program, 'u_params')
      };

      return true;
    } catch (err) {
      console.warn('WebGL unavailable, falling back to 2D Canvas.', err);
      return false;
    }
  }

  // Reusable typed arrays for WebGL uniform uploads (zero GC pressure per frame)
  const posBuffer = new Float32Array(MAX_SOURCES * 2);
  const paramBuffer = new Float32Array(MAX_SOURCES * 3);

  const useWebGL = initWebGL();

  // --- 2D Canvas Fallback ---
  const fbCtx = useWebGL ? null : fallbackCanvas.getContext('2d');
  const fbScale = 0.25; // lower internal res for smooth 2D fallback performance

  function renderFallback2D({ sources, mode, palette }, time, lineWidth) {
    const w = fallbackCanvas.width;
    const h = fallbackCanvas.height;
    if (w <= 0 || h <= 0) return;
    const img = fbCtx.createImageData(w, h);
    const data = img.data;
    const aspect = w / h;
    const n = sources.length;
    const sharpSq2 = 2.0 * lineWidth * lineWidth;

    for (let py = 0; py < h; py++) {
      const y = py / h;
      for (let px = 0; px < w; px++) {
        const x = px / w;
        let sum = 0;
        let totalAmp = 0;
        for (let i = 0; i < n; i++) {
          const s = sources[i];
          const dx = (x - s.x) * aspect;
          const dy = y - s.y;
          const dist = Math.sqrt(dx * dx + dy * dy);
          const omega = time * (2.2 + s.freq * 0.035);
          sum += s.amp * Math.sin(dist * s.freq - omega + s.phase);
          totalAmp += s.amp;
        }
        const norm = totalAmp > 0.0001 ? sum / totalAmp : 0;
        let val = 0;
        if (mode === 0) val = 0.5 + 0.5 * norm;
        else if (mode === 1) val = Math.pow(Math.exp(-(norm * norm) / sharpSq2), 1.35);
        else val = Math.abs(norm);

        const idx = (py * w + px) * 4;
        const c = Math.max(0, Math.min(255, Math.floor(val * 255)));
        if (palette === 0) {
          data[idx] = c;
          data[idx + 1] = Math.floor(c * 0.85);
          data[idx + 2] = Math.floor(c * 0.48);
        } else {
          data[idx] = c;
          data[idx + 1] = c;
          data[idx + 2] = c;
        }
        data[idx + 3] = 255;
      }
    }
    fbCtx.putImageData(img, 0, 0);
  }

  function render(state, time, lineWidth) {
    if (!useWebGL) return renderFallback2D(state, time, lineWidth);

    const n = state.sources.length;
    for (let i = 0; i < n; i++) {
      const s = state.sources[i];
      posBuffer[i * 2] = s.x;
      posBuffer[i * 2 + 1] = s.y;
      paramBuffer[i * 3] = s.freq;
      paramBuffer[i * 3 + 1] = s.amp;
      paramBuffer[i * 3 + 2] = s.phase;
    }

    gl.uniform2f(uniforms.resolution, glCanvas.width, glCanvas.height);
    gl.uniform1f(uniforms.time, time);
    gl.uniform1i(uniforms.numSources, n);
    gl.uniform1i(uniforms.mode, state.mode);
    gl.uniform1i(uniforms.palette, state.palette);
    gl.uniform1f(uniforms.sharpness, lineWidth);
    gl.uniform2fv(uniforms.pos, posBuffer);
    gl.uniform3fv(uniforms.params, paramBuffer);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  const viewport = glCanvas.parentElement;
  const canvas = useWebGL ? glCanvas : fallbackCanvas;

  function resize() {
    const rect = viewport.getBoundingClientRect();
    const scale = useWebGL ? Math.min(window.devicePixelRatio || 1, 2) : fbScale;
    const width = Math.max(1, Math.floor(rect.width * scale));
    const height = Math.max(1, Math.floor(rect.height * scale));
    if (canvas.width !== width) canvas.width = width;
    if (canvas.height !== height) canvas.height = height;
    if (useWebGL) gl.viewport(0, 0, width, height);
  }

  const observer = new ResizeObserver(resize);
  observer.observe(viewport);
  window.addEventListener('resize', resize);
  resize();

  function destroy() {
    observer.disconnect();
    window.removeEventListener('resize', resize);
    if (buffer) gl.deleteBuffer(buffer);
    if (program) {
      gl.useProgram(null);
      gl.deleteProgram(program);
    }
  }

  return { useWebGL, render, destroy };
}
