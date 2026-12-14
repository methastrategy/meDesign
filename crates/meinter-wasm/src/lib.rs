use std::cell::OnceCell;

use meinter_core::{
    compute_layout, export_html_css, export_svg, export_tailwind, from_json, to_json, ComputedRect,
    Engine,
};
use meinter_render::{
    camera::Camera,
    interaction::{self, Layout},
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Default)]
pub struct MeInterEngine {
    engine: Engine,
    layout: OnceCell<Result<Layout, String>>,
    preview: Option<Layout>,
}

#[wasm_bindgen]
impl MeInterEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn dispatch_command(&mut self, command_json: &str) -> Result<String, JsValue> {
        let command = serde_json::from_str(command_json).map_err(js_error)?;
        self.engine.dispatch(command).map_err(js_error)?;
        self.layout.take();
        self.preview = None;
        Ok(self.get_state_json())
    }

    pub fn get_state_json(&self) -> String {
        serde_json::to_string(self.engine.document()).expect("engine state is validated")
    }

    pub fn compute_layout_json(&self) -> Result<String, JsValue> {
        json(self.layout()?)
    }

    pub fn preview_layout_json(&mut self, command_json: &str) -> Result<String, JsValue> {
        let command = serde_json::from_str(command_json).map_err(js_error)?;
        let doc = self.engine.preview_edit(command).map_err(js_error)?;
        let layout = compute_layout(&doc)
            .map_err(js_error)?
            .into_iter()
            .collect();
        let serialized = json(&layout)?;
        self.preview = Some(layout);
        Ok(serialized)
    }

    pub fn clear_preview(&mut self) {
        self.preview = None;
    }

    pub fn hit_test(&self, x: f32, y: f32) -> Result<Option<String>, JsValue> {
        Ok(interaction::hit_test_nodes(
            self.engine.document(),
            self.layout()?,
            x,
            y,
        ))
    }

    pub fn marquee_select(
        &self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> Result<String, JsValue> {
        let rect = ComputedRect {
            x,
            y,
            width,
            height,
        };
        json(&interaction::marquee_select(
            self.engine.document(),
            self.layout()?,
            rect,
        ))
    }

    pub fn hit_resize_handle(
        &self,
        id: &str,
        camera: &CanvasCamera,
        x: f32,
        y: f32,
    ) -> Result<Option<String>, JsValue> {
        self.layout()?
            .get(id)
            .and_then(|&rect| interaction::hit_test_resize_handle(rect, &camera.camera, x, y))
            .map(|handle| json(&handle))
            .transpose()
    }

    pub fn compute_snap(
        &self,
        ids_json: &str,
        rect_json: &str,
        threshold: f32,
    ) -> Result<String, JsValue> {
        let ids: Vec<String> = serde_json::from_str(ids_json).map_err(js_error)?;
        let rect = serde_json::from_str(rect_json).map_err(js_error)?;
        json(&interaction::compute_snap_guides(
            &ids,
            rect,
            self.engine.document(),
            self.layout()?,
            threshold,
        ))
    }

    pub fn compute_resize(
        &self,
        id: &str,
        handle_json: &str,
        dx: f32,
        dy: f32,
        threshold: f32,
    ) -> Result<String, JsValue> {
        let layout = self.layout()?;
        let rect = *layout
            .get(id)
            .ok_or_else(|| js_error("Missing resize node"))?;
        let handle = serde_json::from_str(handle_json).map_err(js_error)?;
        json(&interaction::compute_resize(
            &id.to_owned(),
            rect,
            handle,
            [dx, dy],
            self.engine.document(),
            layout,
            threshold,
        ))
    }

    pub fn export_meinter_json(&self) -> Result<String, JsValue> {
        to_json(self.engine.document()).map_err(js_error)
    }

    pub fn export_svg(&self) -> Result<String, JsValue> {
        export_svg(self.engine.document()).map_err(js_error)
    }

    pub fn export_html_css(&self) -> Result<String, JsValue> {
        export_html_css(self.engine.document()).map_err(js_error)
    }

    pub fn export_tailwind(&self) -> Result<String, JsValue> {
        export_tailwind(self.engine.document()).map_err(js_error)
    }

    pub fn load_meinter_json(&mut self, json: &str) -> Result<(), JsValue> {
        let document = from_json(json).map_err(js_error)?;
        self.engine.replace_document(document).map_err(js_error)?;
        self.layout.take();
        self.preview = None;
        Ok(())
    }
}

impl MeInterEngine {
    fn layout(&self) -> Result<&Layout, JsValue> {
        self.layout
            .get_or_init(|| {
                compute_layout(self.engine.document())
                    .map(|rects| rects.into_iter().collect())
                    .map_err(|error| error.to_string())
            })
            .as_ref()
            .map_err(js_error)
    }
}

#[wasm_bindgen]
#[derive(Default)]
pub struct CanvasCamera {
    camera: Camera,
}

#[wasm_bindgen]
impl CanvasCamera {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    #[wasm_bindgen(getter)]
    pub fn pan_x(&self) -> f32 {
        self.camera.pan_x
    }
    #[wasm_bindgen(getter)]
    pub fn pan_y(&self) -> f32 {
        self.camera.pan_y
    }
    #[wasm_bindgen(getter)]
    pub fn zoom(&self) -> f32 {
        self.camera.zoom
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.camera.pan(dx, dy);
    }
    pub fn zoom_at(&mut self, x: f32, y: f32, factor: f32) {
        self.camera.zoom_at(x, y, factor);
    }
    pub fn screen_to_world(&self, x: f32, y: f32) -> Vec<f32> {
        self.camera.screen_to_world(x, y).to_vec()
    }
    pub fn reset(&mut self) {
        self.camera = Camera::default();
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct MeInterRenderer {
    renderer: meinter_render::renderer::Renderer<'static>,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl MeInterRenderer {
    pub async fn create(canvas: web_sys::HtmlCanvasElement) -> Result<MeInterRenderer, JsValue> {
        use meinter_render::renderer::Renderer;
        let renderer = match Renderer::browser(canvas.clone(), false).await {
            Ok(renderer) => renderer,
            Err(webgpu) => Renderer::browser(canvas, true)
                .await
                .map_err(|webgl| js_error(format!("WebGPU: {webgpu}; WebGL2: {webgl}")))?,
        };
        Ok(Self { renderer })
    }

    pub async fn create_webgl(
        canvas: web_sys::HtmlCanvasElement,
    ) -> Result<MeInterRenderer, JsValue> {
        let renderer = meinter_render::renderer::Renderer::browser(canvas, true)
            .await
            .map_err(js_error)?;
        Ok(Self { renderer })
    }

    pub fn backend_name(&self) -> String {
        self.renderer.backend_name().into()
    }

    pub fn resize(&mut self, width: u32, height: u32, dpr: f32) {
        self.renderer.resize(width, height, dpr);
    }

    pub fn render(&mut self, engine: &MeInterEngine, overlay_json: &str) -> Result<(), JsValue> {
        let overlay = serde_json::from_str(overlay_json).map_err(js_error)?;
        let layout = match &engine.preview {
            Some(layout) => layout,
            None => engine.layout()?,
        };
        self.renderer
            .render(engine.engine.document(), layout, &overlay)
            .map_err(js_error)
    }
}

fn json<T: serde::Serialize + ?Sized>(value: &T) -> Result<String, JsValue> {
    serde_json::to_string(value).map_err(js_error)
}

fn js_error(error: impl std::fmt::Display) -> JsValue {
    JsError::new(&error.to_string()).into()
}
