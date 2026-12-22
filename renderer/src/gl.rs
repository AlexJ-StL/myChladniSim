mod effects;

use crate::{MAX_SOURCES, Scene, effects::Effect, surface};
use js_sys::{Float32Array, Uint16Array};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlCanvasElement, WebGlBuffer, WebGlContextAttributes, WebGlProgram,
    WebGlRenderingContext as Gl, WebGlUniformLocation,
};

const WAVES: &str = include_str!("shaders/waves.glsl");
const VERTEX: &str = include_str!("shaders/vertex.glsl");
const FRAGMENT: &str = include_str!("shaders/fragment.glsl");

pub(crate) struct WebGl {
    gl: Gl,
    program: WebGlProgram,
    quad: WebGlBuffer,
    mesh: Option<Mesh>,
    processor: Option<Box<effects::Processor>>,
    time: Option<WebGlUniformLocation>,
    sharpness: Option<WebGlUniformLocation>,
    surface: Option<WebGlUniformLocation>,
    matrix: Option<WebGlUniformLocation>,
}

struct Mesh {
    vertices: WebGlBuffer,
    indices: WebGlBuffer,
    count: i32,
}

fn attach(gl: &Gl, program: &WebGlProgram, kind: u32, src: &str) -> Result<(), JsValue> {
    let shader = gl.create_shader(kind).ok_or("Cannot create shader")?;
    gl.shader_source(&shader, src);
    gl.compile_shader(&shader);
    let ok = gl
        .get_shader_parameter(&shader, Gl::COMPILE_STATUS)
        .is_truthy();
    let result = if ok {
        gl.attach_shader(program, &shader);
        Ok(())
    } else {
        Err(gl.get_shader_info_log(&shader).unwrap_or_default().into())
    };
    gl.delete_shader(Some(&shader));
    result
}

fn link(gl: &Gl, vertex: &str, fragment: &str) -> Result<WebGlProgram, JsValue> {
    let program = gl.create_program().ok_or("Cannot create program")?;
    attach(gl, &program, Gl::VERTEX_SHADER, vertex)
        .and_then(|()| attach(gl, &program, Gl::FRAGMENT_SHADER, fragment))
        .inspect_err(|_| gl.delete_program(Some(&program)))?;
    gl.bind_attrib_location(&program, 0, "a_position");
    gl.link_program(&program);
    if !gl
        .get_program_parameter(&program, Gl::LINK_STATUS)
        .is_truthy()
    {
        let log = gl.get_program_info_log(&program).unwrap_or_default();
        gl.delete_program(Some(&program));
        return Err(log.into());
    }
    Ok(program)
}

fn upload(gl: &Gl, target: u32, data: &js_sys::Object) -> Result<WebGlBuffer, JsValue> {
    let buffer = gl.create_buffer().ok_or("Cannot allocate WebGL buffer")?;
    gl.bind_buffer(target, Some(&buffer));
    gl.buffer_data_with_array_buffer_view(target, data, Gl::STATIC_DRAW);
    Ok(buffer)
}

impl WebGl {
    pub(crate) fn new(canvas: &HtmlCanvasElement) -> Result<Self, JsValue> {
        let options = WebGlContextAttributes::new();
        options.set_antialias(false);
        let gl: Gl = canvas
            .get_context_with_context_options("webgl", &options)?
            .ok_or("WebGL unavailable")?
            .dyn_into()?;
        let shared = format!("#define MAX_SOURCES {MAX_SOURCES}\n{WAVES}");
        let program = link(
            &gl,
            &format!("#define SURFACE_VERTEX\n{shared}{VERTEX}"),
            &format!("{shared}{FRAGMENT}"),
        )?;
        let corners = [-1., -1., 1., -1., -1., 1., 1., 1.];
        let quad = upload(&gl, Gl::ARRAY_BUFFER, &Float32Array::from(&corners[..]))
            .inspect_err(|_| gl.delete_program(Some(&program)))?;
        gl.use_program(Some(&program));
        gl.enable_vertex_attrib_array(0);
        gl.clear_color(0.025, 0.033, 0.055, 1.);
        Ok(Self {
            time: gl.get_uniform_location(&program, "u_time"),
            sharpness: gl.get_uniform_location(&program, "u_sharpness"),
            surface: gl.get_uniform_location(&program, "u_surface"),
            matrix: gl.get_uniform_location(&program, "u_viewProjection"),
            gl,
            program,
            quad,
            mesh: None,
            processor: None,
        })
    }

    pub(crate) fn resize(&self, width: u32, height: u32) {
        self.gl.viewport(0, 0, width as i32, height as i32);
        let resolution = self.gl.get_uniform_location(&self.program, "u_resolution");
        self.gl
            .uniform2f(resolution.as_ref(), width as f32, height as f32);
    }

    pub(crate) fn configure(&self, scene: &Scene) {
        let mut positions = [0.; MAX_SOURCES * 2];
        let mut params = [0.; MAX_SOURCES * 3];
        for (i, s) in scene.sources.iter().enumerate() {
            positions[2 * i..2 * i + 2].copy_from_slice(&[s.x, s.y]);
            params[3 * i..3 * i + 3].copy_from_slice(&[s.freq, s.amp, s.phase]);
        }
        let gl = &self.gl;
        let location = |name| gl.get_uniform_location(&self.program, name);
        gl.uniform1i(
            location("u_numSources").as_ref(),
            scene.sources.len() as i32,
        );
        gl.uniform1i(location("u_mode").as_ref(), scene.mode);
        gl.uniform1i(location("u_palette").as_ref(), scene.palette);
        gl.uniform2fv_with_f32_array(location("u_pos[0]").as_ref(), &positions);
        gl.uniform3fv_with_f32_array(location("u_params[0]").as_ref(), &params);
    }

    pub(crate) fn reset_effects(&mut self) {
        if let Some(processor) = &mut self.processor {
            processor.reset();
        }
    }

    fn bind_quad(&self) {
        let gl = &self.gl;
        gl.disable(Gl::DEPTH_TEST);
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.quad));
        gl.vertex_attrib_pointer_with_i32(0, 2, Gl::FLOAT, false, 0, 0);
    }

    pub(crate) fn render(
        &mut self,
        time: f32,
        line_width: f32,
        camera: Option<&surface::Camera>,
        effects: &[Effect],
        dt: f32,
    ) -> Result<(), JsValue> {
        let gl = &self.gl;
        if !effects.is_empty() {
            if self.processor.is_none() {
                self.processor = Some(Box::new(effects::Processor::new(gl)?));
            }
            self.processor
                .as_mut()
                .unwrap()
                .begin(effects, camera.is_some())?;
            gl.use_program(Some(&self.program));
        }
        gl.uniform1f(self.time.as_ref(), time);
        gl.uniform1f(self.sharpness.as_ref(), line_width);
        gl.uniform1i(self.surface.as_ref(), camera.is_some() as i32);
        if let Some(camera) = camera {
            // Upload the grid once, only when the 3D view is first requested.
            if self.mesh.is_none() {
                let (uv, indices) = surface::grid();
                let vertices = upload(gl, Gl::ARRAY_BUFFER, &Float32Array::from(uv.as_slice()))?;
                let elements = upload(
                    gl,
                    Gl::ELEMENT_ARRAY_BUFFER,
                    &Uint16Array::from(indices.as_slice()),
                )
                .inspect_err(|_| gl.delete_buffer(Some(&vertices)))?;
                self.mesh = Some(Mesh {
                    vertices,
                    indices: elements,
                    count: indices.len() as i32,
                });
            }
            let mesh = self.mesh.as_ref().unwrap();
            let aspect =
                gl.drawing_buffer_width() as f32 / gl.drawing_buffer_height().max(1) as f32;
            gl.uniform_matrix4fv_with_f32_array(
                self.matrix.as_ref(),
                false,
                &camera.matrix(aspect),
            );
            gl.enable(Gl::DEPTH_TEST);
            gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&mesh.vertices));
            gl.vertex_attrib_pointer_with_i32(0, 2, Gl::FLOAT, false, 0, 0);
            gl.draw_elements_with_i32(Gl::TRIANGLES, mesh.count, Gl::UNSIGNED_SHORT, 0);
        } else {
            self.bind_quad();
            gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
        }
        if !effects.is_empty() {
            if camera.is_some() {
                self.bind_quad();
            }
            self.processor
                .as_mut()
                .unwrap()
                .apply(effects, camera.is_some(), dt);
            gl.use_program(Some(&self.program));
        }
        Ok(())
    }
}

impl Drop for WebGl {
    fn drop(&mut self) {
        let gl = &self.gl;
        if let Some(mesh) = &self.mesh {
            gl.delete_buffer(Some(&mesh.vertices));
            gl.delete_buffer(Some(&mesh.indices));
        }
        gl.delete_buffer(Some(&self.quad));
        gl.use_program(None);
        gl.delete_program(Some(&self.program));
    }
}
