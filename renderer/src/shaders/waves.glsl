precision highp float;
precision highp int;

uniform float u_time;
uniform int u_numSources;
uniform vec2 u_pos[MAX_SOURCES];
uniform vec3 u_params[MAX_SOURCES]; // frequency, amplitude, phase
uniform bool u_surface;
varying vec3 v_normal;
varying float v_height;

// Both views use the same dispersion and amplitude normalization.
// The surface also needs the analytic slope for lighting.
float wave(vec2 uv, float aspect, out vec2 slope) {
  float sum = 0.0;
  float totalAmp = 0.0;
  slope = vec2(0.0);
  for (int i = 0; i < MAX_SOURCES; i++) {
    if (i >= u_numSources) break;
    vec2 diff = uv - u_pos[i];
    diff.x *= aspect;
    float dist = length(diff);
    float k = u_params[i].x;
    float amp = u_params[i].y;
    float angle = dist * k - u_time * (2.2 + k * 0.035) + u_params[i].z;
    sum += amp * sin(angle);
    totalAmp += amp;
#ifdef SURFACE_VERTEX
    slope += amp * k * cos(angle) * diff / max(dist, 0.00001);
#endif
  }
  if (totalAmp <= 0.0001) return 0.0;
  slope /= totalAmp;
  return sum / totalAmp;
}
