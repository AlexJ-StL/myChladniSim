precision highp float;
precision highp int;

uniform sampler2D u_input;
uniform sampler2D u_history;
uniform vec2 u_size;
uniform int u_kind;
uniform vec3 u_params;
uniform float u_mix;
uniform float u_gain;

// Pixelate and halftone use exact texel centers in top-left coordinates.
vec3 sampleAt(vec2 p) {
  vec2 uv = (floor(p) + 0.5) / u_size;
  return texture2D(u_input, vec2(uv.x, 1.0 - uv.y)).rgb;
}

float screenDot(vec2 p, float angle, vec3 channel) {
  float spacing = u_params.x;
  vec2 center = u_size * 0.5;
  float c = cos(angle), s = sin(angle);
  mat2 rotate = mat2(c, s, -s, c);
  vec2 grid = rotate * (p - center) / spacing;
  vec2 cell = floor(grid) + 0.5;
  // Multiplying on the left applies the inverse rotation.
  vec2 samplePos = center + (cell * spacing) * rotate;
  float value = dot(sampleAt(samplePos), channel);
  float radius = 0.6 * sqrt(value);
  float aa = 0.65 / spacing;
  float coverage = 1.0 - smoothstep(radius - aa, radius + aa, distance(grid, cell));
  // Keep shadows black and fill the small gaps between dots in highlights.
  coverage *= clamp(value * 20.0, 0.0, 1.0);
  return mix(coverage, 1.0, clamp((value - 0.9) * 10.0, 0.0, 1.0));
}

vec2 kaleidoscope(vec2 p) {
  vec2 center = u_size * 0.5;
  vec2 d = p - center;
  float sector = 6.28318530718 / u_params.x;
  float angle = d.x == 0.0 && d.y == 0.0 ? 0.0 : atan(d.y, d.x);
  float folded = abs(mod(angle + sector * 0.5, sector) - sector * 0.5);
  float a = folded + u_params.y;
  vec2 q = center + vec2(cos(a), sin(a)) * length(d) / u_params.z;
  return u_size - abs(mod(q, 2.0 * u_size) - u_size);
}

void main() {
  vec2 uv = gl_FragCoord.xy / u_size;
  vec2 p = vec2(gl_FragCoord.x, u_size.y - gl_FragCoord.y);
  vec3 source = texture2D(u_input, uv).rgb;
  vec3 color;
  if (u_kind <= 1) {
    vec3 faded = texture2D(u_history, uv).rgb * u_gain;
    if (u_kind == 0) {
      // Write the history independently of Mix. Round down so dim trails expire.
      float luma = dot(source, vec3(0.2126, 0.7152, 0.0722));
      float gate = smoothstep(u_params.x - 0.05, u_params.x + 0.05, luma);
      color = max(source * gate, floor(faded * 255.0) / 255.0);
    } else {
      color = max(source, faded * u_mix);
    }
  } else {
    vec3 wet;
    if (u_kind == 2) {
      float cell = u_params.x;
      wet = sampleAt((floor(p / cell) + 0.5) * cell);
    } else if (u_kind == 3) {
      float a = u_params.y;
      wet = vec3(screenDot(p, a, vec3(1, 0, 0)),
                 screenDot(p, a + 1.04719755, vec3(0, 1, 0)),
                 screenDot(p, a + 2.09439510, vec3(0, 0, 1)));
    } else {
      // Interpolate across texels to keep rotated contours smooth.
      vec2 q = kaleidoscope(p) / u_size;
      wet = texture2D(u_input, vec2(q.x, 1.0 - q.y)).rgb;
    }
    color = mix(source, wet, u_mix);
  }
  gl_FragColor = vec4(color, 1.0);
}
