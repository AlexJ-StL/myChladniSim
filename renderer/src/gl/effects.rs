use super::{Gl, link};
use crate::effects::{EchoClock, Effect, Kind};
use wasm_bindgen::JsValue;
use web_sys::{WebGlFramebuffer, WebGlProgram, WebGlTexture, WebGlUniformLocation};

const VERTEX: &str = "attribute vec2 a_position;
void main() { gl_Position = vec4(a_position, 0.0, 1.0); }";
const FRAGMENT: &str = include_str!("../shaders/effects.glsl");

struct Target {
    gl: Gl,
    texture: WebGlTexture,
    framebuffer: WebGlFramebuffer,
}

impl Target {
    fn new(gl: &Gl) -> Result<Self, JsValue> {
        let texture = gl
            .create_texture()
            .ok_or("Cannot allocate effect texture")?;
        let framebuffer = gl
            .create_framebuffer()
            .ok_or("Cannot allocate effect framebuffer")?;
        let target = Self {
            gl: gl.clone(),
            texture,
            framebuffer,
        };
        gl.bind_texture(Gl::TEXTURE_2D, Some(&target.texture));
        for param in [Gl::TEXTURE_MIN_FILTER, Gl::TEXTURE_MAG_FILTER] {
            gl.tex_parameteri(Gl::TEXTURE_2D, param, Gl::LINEAR as i32);
        }
        for param in [Gl::TEXTURE_WRAP_S, Gl::TEXTURE_WRAP_T] {
            gl.tex_parameteri(Gl::TEXTURE_2D, param, Gl::CLAMP_TO_EDGE as i32);
        }
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            Gl::TEXTURE_2D,
            0,
            Gl::RGBA as i32,
            gl.drawing_buffer_width(),
            gl.drawing_buffer_height(),
            0,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            None,
        )?;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&target.framebuffer));
        gl.framebuffer_texture_2d(
            Gl::FRAMEBUFFER,
            Gl::COLOR_ATTACHMENT0,
            Gl::TEXTURE_2D,
            Some(&target.texture),
            0,
        );
        let status = gl.check_framebuffer_status(Gl::FRAMEBUFFER);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        if status != Gl::FRAMEBUFFER_COMPLETE {
            return Err("Incomplete effect framebuffer".into());
        }
        Ok(target)
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        self.gl.delete_texture(Some(&self.texture));
        self.gl.delete_framebuffer(Some(&self.framebuffer));
    }
}

pub(super) struct Processor {
    gl: Gl,
    program: WebGlProgram,
    kind: Option<WebGlUniformLocation>,
    params: Option<WebGlUniformLocation>,
    mix: Option<WebGlUniformLocation>,
    gain: Option<WebGlUniformLocation>,
    frames: Option<Frames>,
}

struct Frames {
    input: Target,
    scratch: Option<Target>,
    echoes: Vec<(EchoClock, Target)>,
}

impl Processor {
    pub(super) fn new(gl: &Gl) -> Result<Self, JsValue> {
        let program = link(gl, VERTEX, FRAGMENT)?;
        Ok(Self {
            gl: gl.clone(),
            kind: gl.get_uniform_location(&program, "u_kind"),
            params: gl.get_uniform_location(&program, "u_params"),
            mix: gl.get_uniform_location(&program, "u_mix"),
            gain: gl.get_uniform_location(&program, "u_gain"),
            program,
            frames: None,
        })
    }

    pub(super) fn reset(&mut self) {
        self.frames = None;
    }

    pub(super) fn begin(&mut self, effects: &[Effect], surface: bool) -> Result<(), JsValue> {
        let gl = &self.gl;
        if self.frames.is_none() {
            let mut echoes = Vec::new();
            for effect in effects {
                if effect.kind == Kind::Echo {
                    echoes.push((EchoClock::default(), Target::new(gl)?));
                }
            }
            let needs_scratch = effects.len() > 1 || !echoes.is_empty();
            self.frames = Some(Frames {
                input: Target::new(gl)?,
                scratch: needs_scratch.then(|| Target::new(gl)).transpose()?,
                echoes,
            });
            gl.use_program(Some(&self.program));
            let location = |name| gl.get_uniform_location(&self.program, name);
            gl.uniform1i(location("u_history").as_ref(), 1);
            gl.uniform2f(
                location("u_size").as_ref(),
                gl.drawing_buffer_width() as f32,
                gl.drawing_buffer_height() as f32,
            );
        }
        // The 3D pass needs the depth buffer on the default framebuffer.
        if !surface {
            gl.bind_framebuffer(
                Gl::FRAMEBUFFER,
                Some(&self.frames.as_ref().unwrap().input.framebuffer),
            );
        }
        Ok(())
    }

    pub(super) fn apply(&mut self, effects: &[Effect], surface: bool, dt: f32) {
        let gl = &self.gl;
        let frames = self.frames.as_mut().unwrap();
        gl.use_program(Some(&self.program));
        if surface {
            gl.bind_texture(Gl::TEXTURE_2D, Some(&frames.input.texture));
            gl.copy_tex_sub_image_2d(
                Gl::TEXTURE_2D,
                0,
                0,
                0,
                0,
                0,
                gl.drawing_buffer_width(),
                gl.drawing_buffer_height(),
            );
        }
        let mut echoes = frames.echoes.iter_mut();
        for (index, effect) in effects.iter().enumerate() {
            gl.active_texture(Gl::TEXTURE0);
            gl.bind_texture(Gl::TEXTURE_2D, Some(&frames.input.texture));
            gl.uniform3fv_with_f32_array(self.params.as_ref(), &effect.params);
            gl.uniform1f(self.mix.as_ref(), effect.mix);
            gl.active_texture(Gl::TEXTURE1);
            if effect.kind == Kind::Echo {
                let (clock, history) = echoes.next().unwrap();
                let [_, decay, delay] = effect.params;
                let (gain, capture) = clock.tick(dt, decay, delay);
                gl.bind_texture(Gl::TEXTURE_2D, Some(&history.texture));
                gl.uniform1f(self.gain.as_ref(), gain);
                if capture {
                    // The old history becomes available for the next output.
                    let scratch = frames.scratch.as_mut().unwrap();
                    gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&scratch.framebuffer));
                    gl.uniform1i(self.kind.as_ref(), 0);
                    gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
                    std::mem::swap(scratch, history);
                    gl.bind_texture(Gl::TEXTURE_2D, Some(&history.texture));
                    gl.uniform1f(self.gain.as_ref(), 1.0);
                }
            } else {
                // Keep both sampler units complete on WebGL 1.
                gl.bind_texture(Gl::TEXTURE_2D, Some(&frames.input.texture));
            }
            gl.uniform1i(self.kind.as_ref(), effect.kind as i32);
            if index + 1 == effects.len() {
                gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
            } else {
                let scratch = frames.scratch.as_mut().unwrap();
                gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&scratch.framebuffer));
                std::mem::swap(scratch, &mut frames.input);
            }
            gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
        }
        gl.active_texture(Gl::TEXTURE0);
    }
}

impl Drop for Processor {
    fn drop(&mut self) {
        self.gl.delete_program(Some(&self.program));
    }
}
