use glam::{Mat4, Vec3};

const CELLS: u16 = 224; // 225² vertices fit WebGL 1's UNSIGNED_SHORT indices.

pub(crate) fn grid() -> (Vec<f32>, Vec<u16>) {
    let stride = CELLS + 1;
    let mut uv = Vec::with_capacity(2 * usize::from(stride).pow(2));
    let mut indices = Vec::with_capacity(6 * usize::from(CELLS).pow(2));
    for row in 0..=CELLS {
        for col in 0..=CELLS {
            uv.extend([col as f32 / CELLS as f32, row as f32 / CELLS as f32]);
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
const FOV: f32 = 36.0_f32.to_radians();
const HEIGHT: f32 = 0.25;

pub(crate) struct Camera {
    yaw: f32,
    pitch: f32,
    distance_scale: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: PITCH,
            distance_scale: 1.0,
        }
    }
}

impl Camera {
    pub(crate) fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw -= dx * 0.006;
        self.pitch = (self.pitch + dy * 0.006).clamp(0.15, 1.55);
    }

    pub(crate) fn zoom(&mut self, delta: f32) {
        self.distance_scale = (self.distance_scale * (delta * 0.001).exp()).clamp(0.5, 3.0);
    }

    pub(crate) fn matrix(&self, aspect: f32) -> [f32; 16] {
        // Fit the front crest horizontally and the front trough vertically.
        // Use the initial pitch so orbiting never changes the camera distance.
        let (s, c) = PITCH.sin_cos();
        let focal = 1.0 / ((FOV * 0.5).tan() * 0.9);
        let fit_x = c + HEIGHT * s + focal / aspect;
        let fit_y = c - HEIGHT * s + focal * (s + HEIGHT * c);
        let distance = self.distance_scale * fit_x.max(fit_y);

        let (up, out) = self.pitch.sin_cos();
        let (x, z) = self.yaw.sin_cos();
        let eye = Vec3::new(out * x, up, out * z) * distance;
        let view = Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::Y);
        let projection = Mat4::perspective_rh_gl(FOV, aspect, 0.1, distance + 2.0);
        (projection * view).to_cols_array()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_covers_unit_square_facing_up() {
        let (uv, indices) = grid();
        assert_eq!(uv.len(), 225 * 225 * 2);
        assert_eq!(indices.len(), 224 * 224 * 6);
        assert_eq!(&uv[..2], &[0.0, 0.0]);
        assert_eq!(&uv[uv.len() - 2..], &[1.0, 1.0]);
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
    fn default_view_frames_all_wave_extremes() {
        for aspect in [0.5, 1.0, 16.0 / 9.0] {
            let vp = Mat4::from_cols_array(&Camera::default().matrix(aspect));
            for x in [-1.0, 1.0] {
                for y in [-HEIGHT, HEIGHT] {
                    for z in [-1.0, 1.0] {
                        let point = vp.project_point3(Vec3::new(x, y, z));
                        assert!(point.abs().max_element() < 1.0);
                        assert!(point.x * x > 0.0 && point.y * z < 0.0);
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
