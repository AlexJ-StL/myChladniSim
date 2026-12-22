use wasm_bindgen::JsValue;

// Keep discriminants in sync with src/effects.js and shaders/effects.glsl.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kind {
    Echo = 1,
    Pixelate = 2,
    Halftone = 3,
    Kaleidoscope = 4,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Effect {
    pub kind: Kind,
    pub mix: f32,
    pub params: [f32; 3],
}

pub(crate) fn unpack(data: &[f32]) -> Result<Vec<Effect>, JsValue> {
    if !data.len().is_multiple_of(5) || data.len() > 8 * 5 || !data.iter().all(|v| v.is_finite()) {
        return Err("Invalid effects buffer".into());
    }
    data.chunks_exact(5)
        .map(|row| {
            let kind = match row[0] {
                1.0 => Kind::Echo,
                2.0 => Kind::Pixelate,
                3.0 => Kind::Halftone,
                4.0 => Kind::Kaleidoscope,
                _ => return Err("Unknown effect".into()),
            };
            Ok(Effect {
                kind,
                mix: row[1],
                params: [row[2], row[3], row[4]],
            })
        })
        .collect()
}

// Compute attenuation from the last stored image, even between delayed captures.
#[derive(Default)]
pub(crate) struct EchoClock {
    elapsed: f32,
    started: bool,
}

impl EchoClock {
    pub fn tick(&mut self, dt: f32, decay: f32, delay: f32) -> (f32, bool) {
        self.elapsed += dt;
        let gain = (-std::f32::consts::LN_10 * self.elapsed / decay).exp();
        let capture = !self.started || (dt > 0.0 && self.elapsed >= delay);
        if capture {
            self.started = true;
            self.elapsed = 0.0;
        }
        (gain, capture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacing_and_fade_use_seconds_independent_of_frame_rate() {
        let mut clock = EchoClock::default();
        assert!(clock.tick(0.0, 0.5, 0.5).1);
        let (gain, capture) = clock.tick(0.25, 0.5, 0.5);
        assert!(!capture);
        assert_eq!(clock.tick(0.0, 0.5, 0.5), (gain, false));
        let (next, capture) = clock.tick(0.25, 0.5, 0.5);
        assert!(capture);
        assert!((next - 0.1).abs() < 1e-6);
        assert!((gain * gain - next).abs() < 1e-6);
        assert!(!clock.tick(0.0, 0.5, 0.0).1);
    }
}
