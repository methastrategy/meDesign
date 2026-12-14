use std::collections::BTreeMap;

use meinter_core::{compute_layout, from_json, to_json, Engine};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Default)]
pub struct MeInterEngine {
    engine: Engine,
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
        Ok(self.get_state_json())
    }

    pub fn get_state_json(&self) -> String {
        serde_json::to_string(self.engine.document()).expect("engine state is validated")
    }

    pub fn compute_layout_json(&self) -> Result<String, JsValue> {
        let rects = compute_layout(self.engine.document()).map_err(js_error)?;
        let ordered: BTreeMap<_, _> = rects.into_iter().collect();
        serde_json::to_string(&ordered).map_err(js_error)
    }

    pub fn export_meinter_json(&self) -> Result<String, JsValue> {
        to_json(self.engine.document()).map_err(js_error)
    }

    pub fn load_meinter_json(&mut self, json: &str) -> Result<(), JsValue> {
        let document = from_json(json).map_err(js_error)?;
        self.engine.replace_document(document).map_err(js_error)
    }
}

fn js_error(error: impl std::fmt::Display) -> JsValue {
    JsError::new(&error.to_string()).into()
}
