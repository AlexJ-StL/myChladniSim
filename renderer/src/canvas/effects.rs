use crate::effects::{EchoClock, Effect, Kind};
use glam::{Vec2, Vec3, vec2};
use std::f32::consts::{FRAC_PI_3, TAU};

#[derive(Default)]
pub(super) struct Chain {
    scratch: Vec<u8>,
    echoes: Vec<Echo>,
}

impl Chain {
    pub(super) fn apply(
        &mut self,
        pixels: &mut Vec<u8>,
        width: u32,
        height: u32,
        effects: &[Effect],
        dt: f32,
    ) {
        self.echoes.resize_with(effects.len(), Echo::default);
        let size = vec2(width as f32, height as f32);
        let center = size * 0.5;
        for (index, &effect) in effects.iter().enumerate() {
            let frame = Frame { pixels, size };
            match effect.kind {
                Kind::Echo => {
                    self.echoes[index].apply(pixels, effect, dt);
                    continue;
                }
                _ if effect.mix == 0.0 => continue,
                Kind::Pixelate => {
                    let cell = effect.params[0];
                    frame.draw(&mut self.scratch, effect.mix, |p| {
                        frame.sample(((p / cell).floor() + 0.5) * cell)
                    });
                }
                Kind::Halftone => {
                    let [spacing, angle, _] = effect.params;
                    let angles =
                        [angle, angle + FRAC_PI_3, angle + 2.0 * FRAC_PI_3].map(Vec2::from_angle);
                    frame.draw(&mut self.scratch, effect.mix, |p| {
                        let mut dots = Vec3::ZERO;
                        for (channel, rotation) in angles.iter().enumerate() {
                            let grid = rotation.rotate(p - center) / spacing;
                            let cell = grid.floor() + 0.5;
                            let inverse = vec2(rotation.x, -rotation.y);
                            let sample = center + inverse.rotate(cell * spacing);
                            let value = frame.sample(sample)[channel] / 255.0;
                            dots[channel] = 255.0 * dot(value, grid.distance(cell), 0.65 / spacing);
                        }
                        dots
                    });
                }
                Kind::Kaleidoscope => {
                    let [segments, rotation, zoom] = effect.params;
                    let sector = TAU / segments;
                    let half = sector * 0.5;
                    frame.draw(&mut self.scratch, effect.mix, |p| {
                        let delta = p - center;
                        let angle = delta.y.atan2(delta.x);
                        let folded = ((angle + half).rem_euclid(sector) - half).abs();
                        let sample =
                            center + Vec2::from_angle(folded + rotation) * (delta.length() / zoom);
                        // Mirror at both edges when zooming out.
                        frame.sample(size - (sample.rem_euclid(size * 2.0) - size).abs())
                    });
                }
            }
            // Spatial passes read the previous output and write to the other buffer.
            std::mem::swap(pixels, &mut self.scratch);
        }
    }
}

struct Frame<'a> {
    pixels: &'a [u8],
    size: Vec2,
}

impl Frame<'_> {
    fn sample(&self, p: Vec2) -> Vec3 {
        let p = p.clamp(Vec2::ZERO, self.size - 1.0);
        let offset = (p.y as usize * self.size.x as usize + p.x as usize) * 4;
        rgb(&self.pixels[offset..])
    }

    fn draw(&self, output: &mut Vec<u8>, mix: f32, filter: impl Fn(Vec2) -> Vec3) {
        output.resize(self.pixels.len(), 0);
        let width = self.size.x as usize;
        for (i, pixel) in output.chunks_exact_mut(4).enumerate() {
            let p = vec2((i % width) as f32, (i / width) as f32) + 0.5;
            let source = rgb(&self.pixels[4 * i..]);
            let color = source.lerp(filter(p), mix).round();
            pixel.copy_from_slice(&[color.x as u8, color.y as u8, color.z as u8, 255]);
        }
    }
}

fn rgb(pixel: &[u8]) -> Vec3 {
    Vec3::new(pixel[0] as f32, pixel[1] as f32, pixel[2] as f32)
}

fn smoothstep(low: f32, high: f32, value: f32) -> f32 {
    let t = ((value - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn dot(value: f32, distance: f32, aa: f32) -> f32 {
    let radius = value.sqrt() * 0.6;
    let coverage = 1.0 - smoothstep(radius - aa, radius + aa, distance);
    let dark = coverage * (value * 20.0).clamp(0.0, 1.0);
    dark + (1.0 - dark) * ((value - 0.9) * 10.0).clamp(0.0, 1.0)
}

#[derive(Default)]
struct Echo {
    clock: EchoClock,
    history: Vec<u8>,
}

impl Echo {
    fn apply(&mut self, pixels: &mut [u8], effect: Effect, dt: f32) {
        let [threshold, decay, delay] = effect.params;
        let (gain, capture) = self.clock.tick(dt, decay, delay);
        self.history.resize(pixels.len(), 0);
        for (input, old) in pixels
            .chunks_exact_mut(4)
            .zip(self.history.chunks_exact_mut(4))
        {
            let color = rgb(input);
            let faded = rgb(old) * gain;
            if capture {
                let luma = color.dot(Vec3::new(0.2126, 0.7152, 0.0722)) / 255.0;
                let gate = smoothstep(threshold - 0.05, threshold + 0.05, luma);
                let next = (color * gate).max(faded.floor()).round();
                old[..3].copy_from_slice(&[next.x as u8, next.y as u8, next.z as u8]);
            }
            let out = color.max(faded * effect.mix).round();
            input[..3].copy_from_slice(&[out.x as u8, out.y as u8, out.z as u8]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gray(values: &[u8]) -> Vec<u8> {
        values.iter().flat_map(|&v| [v, v, v, 255]).collect()
    }

    #[test]
    fn echoes_keep_independent_thresholds_and_trails() {
        let mut chain = Chain::default();
        let stages = [
            Effect {
                kind: Kind::Echo,
                mix: 0.5,
                params: [0.3, 1.0, 0.0],
            },
            Effect {
                kind: Kind::Echo,
                mix: 1.0,
                params: [0.7, 1.0, 0.0],
            },
        ];
        chain.apply(&mut gray(&[40, 120, 240]), 3, 1, &stages, 0.0);
        let mut pixels = gray(&[0, 0, 0]);
        chain.apply(&mut pixels, 3, 1, &stages, 1.0);
        // After one decay period, 10% of the captured luminance remains.
        assert_eq!(pixels, gray(&[0, 6, 24]));
    }

    #[test]
    fn pixelate_samples_cell_centers_in_chain_order() {
        let mut pixels = gray(&[0, 30, 60, 90, 120, 150]);
        let stages = [
            Effect {
                kind: Kind::Pixelate,
                mix: 0.5,
                params: [2.0, 0.0, 0.0],
            },
            Effect {
                kind: Kind::Pixelate,
                mix: 1.0,
                params: [3.0, 0.0, 0.0],
            },
        ];
        Chain::default().apply(&mut pixels, 6, 1, &stages, 0.0);
        assert_eq!(pixels, gray(&[30, 30, 30, 135, 135, 135]));
    }

    #[test]
    fn kaleidoscope_folds_quarter_turns_onto_the_same_pixel() {
        let mut pixels = gray(&[0, 1, 2, 3, 4, 5, 6, 7, 8]);
        let effect = Effect {
            kind: Kind::Kaleidoscope,
            mix: 1.0,
            params: [4.0, 0.0, 1.0],
        };
        Chain::default().apply(&mut pixels, 3, 3, &[effect], 0.0);
        assert_eq!(pixels, gray(&[8, 5, 8, 5, 4, 5, 8, 5, 8]));
    }

    #[test]
    fn halftone_preserves_black_and_white() {
        let effect = Effect {
            kind: Kind::Halftone,
            mix: 1.0,
            params: [3.0, 0.2, 0.0],
        };
        for shade in [0, 255] {
            let mut pixels = gray(&[shade; 16]);
            Chain::default().apply(&mut pixels, 4, 4, &[effect], 0.0);
            assert_eq!(pixels, gray(&[shade; 16]));
        }
    }
}
