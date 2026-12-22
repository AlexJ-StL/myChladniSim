use glam::{Mat4, Vec3};

const CELLS: u16 = 224; // 225² vertices fit WebGL 1's UNSIGNED_SHORT indices.
const HALF_SIZE: f32 = 2.5;

pub(crate) fn grid() -> (Vec<f32>, Vec<u16>) {
    let stride = CELLS + 1;
    // Extend the wave field past the source square without stretching the waves.
    let coord = |i: u16| 0.5 + (i as f32 / CELLS as f32 - 0.5) * HALF_SIZE;
    let mut uv = Vec::with_capacity(2 * usize::from(stride).pow(2));
    let mut indices = Vec::with_capacity(6 * usize::from(CELLS).pow(2));
    for row in 0..=CELLS {
        for col in 0..=CELLS {
            uv.extend([coord(col), coord(row)]);
            if row < CELLS && col < CELLS {
                // Increasing v points along +Z, so down then right faces +Y.
                let top = row * stride + col;
                let bottom = top + stride;
                indices.extend([top, bottom, top + 1, top + 1, bottom, bottom + 1]);
            }
        }
    }
    (uv, indices)
}

const PITCH: f32 = 48.0_f32.to_radians();
const VERTICAL_FOV: f32 = 36.0_f32.to_radians();
const MAX_HORIZONTAL_FOV: f32 = 62.0_f32.to_radians();
const HEIGHT: f32 = 0.25;
const NEAR: f32 = 0.1;

pub(crate) struct Camera {
    yaw: f32,
    pitch: f32,
    distance: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: PITCH,
            distance: 2.5,
        }
    }
}

impl Camera {
    pub(crate) fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw -= dx * 0.006;
        self.pitch = (self.pitch + dy * 0.006).clamp(0.15, 1.55);
    }

    pub(crate) fn zoom(&mut self, delta: f32) {
        self.distance = (self.distance * (delta * 0.001).exp()).clamp(1.25, 15.0);
    }

    pub(crate) fn matrix(&self, aspect: f32) -> [f32; 16] {
        // Keep the eye above the tallest crest even when zoomed in at a low angle.
        let min_pitch = ((HEIGHT + NEAR) / self.distance).asin();
        let (up, out) = self.pitch.max(min_pitch).sin_cos();
        let (x, z) = self.yaw.sin_cos();
        let eye = Vec3::new(out * x, up, out * z) * self.distance;
        let view = Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::Y);
        // Limit horizontal coverage on ultrawide canvases without distorting the field.
        let wide_fov = 2.0 * ((MAX_HORIZONTAL_FOV * 0.5).tan() / aspect).atan();
        let far = self.distance + HALF_SIZE * std::f32::consts::SQRT_2 + HEIGHT;
        let projection = Mat4::perspective_rh_gl(VERTICAL_FOV.min(wide_fov), aspect, NEAR, far);
        (projection * view).to_cols_array()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expanded_grid_is_centered_and_faces_up() {
        let (uv, indices) = grid();
        assert_eq!(uv.len(), 225 * 225 * 2);
        assert_eq!(indices.len(), 224 * 224 * 6);
        assert_eq!(&uv[..2], &[-0.75, -0.75]);
        assert_eq!(&uv[uv.len() - 2..], &[1.75, 1.75]);
        let point = |index: u16| {
            let i = usize::from(index) * 2;
            Vec3::new(uv[i], 0.0, uv[i + 1])
        };
        for tri in indices.chunks_exact(3) {
            let a = point(tri[0]);
            assert!((point(tri[1]) - a).cross(point(tri[2]) - a).y > 0.0);
        }
    }

    #[test]
    fn default_view_covers_every_corner_from_trough_to_crest() {
        for aspect in [0.5, 1.0, 16.0 / 9.0, 21.0 / 9.0, 3.5] {
            let inverse = Mat4::from_cols_array(&Camera::default().matrix(aspect)).inverse();
            for x in [-1.0, 1.0] {
                for y in [-1.0, 1.0] {
                    let near = inverse.project_point3(Vec3::new(x, y, -1.0));
                    let far = inverse.project_point3(Vec3::new(x, y, 1.0));
                    for height in [-HEIGHT, HEIGHT] {
                        let t = (height - near.y) / (far.y - near.y);
                        assert!((0.0..1.0).contains(&t));
                        let point = near.lerp(far, t);
                        assert!(point.x.abs().max(point.z.abs()) < HALF_SIZE);
                    }
                }
            }
        }
    }

    #[test]
    fn zoom_out_shrinks_plate_and_extreme_drags_stay_finite() {
        let mut camera = Camera::default();
        let extent = |camera: &Camera| {
            Mat4::from_cols_array(&camera.matrix(1.0))
                .project_point3(Vec3::X)
                .x
        };
        let initial = extent(&camera);
        camera.zoom(300.0);
        assert!(extent(&camera) < initial);
        camera.zoom(-600.0);
        assert!(extent(&camera) > initial);
        camera.orbit(600.0, 1e5);
        assert!(camera.matrix(1.0).iter().all(|x| x.is_finite()));
    }
}
