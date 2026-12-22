attribute vec2 a_position;
uniform mat4 u_viewProjection;

void main() {
  if (!u_surface) {
    gl_Position = vec4(a_position, 0.0, 1.0);
    return;
  }

  vec2 slope;
  v_height = wave(a_position, 1.0, slope);
  // The source square spans two world units at the center of the larger mesh.
  vec2 xz = a_position * 2.0 - 1.0;
  v_normal = normalize(vec3(-0.125 * slope.x, 1.0, -0.125 * slope.y));
  gl_Position = u_viewProjection * vec4(xz.x, 0.25 * v_height, xz.y, 1.0);
}
