mod canvas;
mod gl;
mod surface;

use canvas::Canvas;
use gl::WebGl;
use surface::Camera;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

const MAX_SOURCES: usize = 16;

struct Source {
    x: f32,
    y: f32,
    freq: f32,
    amp: f32,
    phase: f32,
}

#[derive(Default)]
struct Scene {
    sources: Vec<Source>,
    mode: i32,
    palette: i32,
}

enum Backend {
    WebGl(WebGl),
    Canvas(Canvas),
}

#[wasm_bindgen]
pub struct Renderer {
    backend: Backend,
    canvas: HtmlCanvasElement,
    scene: Scene,
    camera: Camera,
    time: f64,
}

#[wasm_bindgen]
impl Renderer {
    #[wasm_bindgen(constructor)]
    pub fn new(
        primary: HtmlCanvasElement,
        fallback: HtmlCanvasElement,
    ) -> Result<Renderer, JsValue> {
        let (backend, canvas) = match WebGl::new(&primary) {
            Ok(gl) => (Backend::WebGl(gl), primary),
            Err(error) => {
                web_sys::console::warn_2(&"Using Canvas 2D".into(), &error);
                (Backend::Canvas(Canvas::new(&fallback)?), fallback)
            }
        };
        Ok(Self {
            backend,
            canvas,
            scene: Scene::default(),
            camera: Camera::default(),
            time: 0.0,
        })
    }

    #[wasm_bindgen(getter, js_name = useWebGL)]
    pub fn use_webgl(&self) -> bool {
        matches!(self.backend, Backend::WebGl(_))
    }

    pub fn resize(&self, width: f64, height: f64, dpr: f64) {
        let scale = if self.use_webgl() { dpr.min(2.0) } else { 0.25 };
        let w = (width * scale).max(1.0) as u32;
        let h = (height * scale).max(1.0) as u32;
        if self.canvas.width() != w {
            self.canvas.set_width(w);
        }
        if self.canvas.height() != h {
            self.canvas.set_height(h);
        }
        if let Backend::WebGl(gl) = &self.backend {
            gl.resize(w, h);
        }
    }

    // The UI sends five floats per source only when the controls change.
    pub fn configure(&mut self, sources: &[f32], mode: i32, palette: i32) -> Result<(), JsValue> {
        if !sources.len().is_multiple_of(5) || sources.len() > MAX_SOURCES * 5 {
            return Err("Invalid source buffer".into());
        }
        self.scene.sources.clear();
        self.scene
            .sources
            .extend(sources.chunks_exact(5).map(|s| Source {
                x: s[0],
                y: s[1],
                freq: s[2],
                amp: s[3],
                phase: s[4],
            }));
        self.scene.mode = mode;
        self.scene.palette = palette;
        if let Backend::WebGl(gl) = &self.backend {
            gl.configure(&self.scene);
        }
        Ok(())
    }

    pub fn render(&mut self, delta: f64, line_width: f32, surface: bool) -> Result<(), JsValue> {
        self.time += delta;
        let time = self.time as f32;
        match &mut self.backend {
            Backend::WebGl(gl) => gl.render(time, line_width, surface.then_some(&self.camera)),
            Backend::Canvas(canvas) => canvas.render(&self.scene, time, line_width),
        }
    }

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.camera.orbit(dx, dy);
    }

    pub fn zoom(&mut self, delta: f32) {
        self.camera.zoom(delta);
    }

    #[wasm_bindgen(js_name = resetCamera)]
    pub fn reset_camera(&mut self) {
        self.camera = Camera::default();
    }
}
