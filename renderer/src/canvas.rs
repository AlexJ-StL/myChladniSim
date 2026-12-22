mod effects;

use crate::{Scene, effects::Effect};
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

pub(crate) struct Canvas {
    canvas: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    pixels: Vec<u8>,
    effects: effects::Chain,
}

impl Canvas {
    pub(crate) fn new(canvas: &HtmlCanvasElement) -> Result<Self, JsValue> {
        let context = canvas
            .get_context("2d")?
            .ok_or_else(|| JsValue::from_str("Canvas 2D unavailable"))?
            .dyn_into::<CanvasRenderingContext2d>()?;
        Ok(Self {
            canvas: canvas.clone(),
            context,
            pixels: Vec::new(),
            effects: effects::Chain::default(),
        })
    }

    pub(crate) fn reset_effects(&mut self) {
        self.effects = effects::Chain::default();
    }

    pub(crate) fn render(
        &mut self,
        scene: &Scene,
        time: f32,
        line_width: f32,
        effects: &[Effect],
        dt: f32,
    ) -> Result<(), JsValue> {
        let width = self.canvas.width();
        let height = self.canvas.height();
        if width == 0 || height == 0 {
            return Ok(());
        }

        self.pixels.resize(width as usize * height as usize * 4, 0);
        draw_pixels(&mut self.pixels, width, height, scene, time, line_width);
        self.effects
            .apply(&mut self.pixels, width, height, effects, dt);
        let image =
            ImageData::new_with_u8_clamped_array_and_sh(Clamped(&self.pixels), width, height)?;
        self.context.put_image_data(&image, 0.0, 0.0)
    }
}

fn draw_pixels(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    scene: &Scene,
    time: f32,
    line_width: f32,
) {
    let aspect = width as f32 / height as f32;
    let total_amp: f32 = scene.sources.iter().map(|s| s.amp).sum();
    let scale = if total_amp > 0.0001 {
        1.0 / total_amp
    } else {
        0.0
    };
    // Combine the shader's Gaussian and its contrast exponent into one exp.
    let falloff = -1.35 / (2.0 * line_width * line_width);
    for (py, row) in pixels.chunks_exact_mut(width as usize * 4).enumerate() {
        let y = py as f32 / height as f32;
        for (px, pixel) in row.chunks_exact_mut(4).enumerate() {
            let x = px as f32 / width as f32;
            let mut sum = 0.0;
            for s in &scene.sources {
                let dx = (x - s.x) * aspect;
                let dy = y - s.y;
                let distance = (dx * dx + dy * dy).sqrt();
                let omega = time * (2.2 + s.freq * 0.035);
                sum += s.amp * (distance * s.freq - omega + s.phase).sin();
            }
            let norm = sum * scale;
            let intensity = match scene.mode {
                0 => 0.5 + 0.5 * norm,
                1 => (falloff * norm * norm).exp(),
                _ => norm.abs(),
            };
            let c = (intensity * 255.0) as u8;
            let rgba = if scene.palette == 0 {
                [c, (c as f32 * 0.85) as u8, (c as f32 * 0.48) as u8, 255]
            } else {
                [c, c, c, 255]
            };
            pixel.copy_from_slice(&rgba);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Source;

    #[test]
    fn crest_and_node_in_each_mode() {
        // On a 2:1 canvas the left pixel is one unit from the source.
        let mut scene = Scene {
            sources: vec![Source {
                x: 0.5,
                y: 0.0,
                freq: std::f32::consts::FRAC_PI_2,
                amp: 0.5,
                phase: 0.0,
            }],
            mode: 0,
            palette: 0,
        };
        let mut pixels = [0; 8];
        draw_pixels(&mut pixels, 2, 1, &scene, 0.0, 0.14);
        assert_eq!(pixels, [255, 216, 122, 255, 127, 107, 60, 255]);

        scene.mode = 1;
        scene.palette = 1;
        draw_pixels(&mut pixels, 2, 1, &scene, 0.0, 0.14);
        assert_eq!(pixels, [0, 0, 0, 255, 255, 255, 255, 255]);

        scene.mode = 2;
        draw_pixels(&mut pixels, 2, 1, &scene, 0.0, 0.14);
        assert_eq!(pixels, [255, 255, 255, 255, 0, 0, 0, 255]);
    }
}
