//! WASM bindings for web frontend

use wasm_bindgen::prelude::*;
use pensine_core::PensineCore;

#[wasm_bindgen]
pub struct PensineWasm {
    core: PensineCore,
}

#[wasm_bindgen]
impl PensineWasm {
    #[wasm_bindgen(constructor)]
    pub fn new(path: &str) -> Result<PensineWasm, JsValue> {
        let core = PensineCore::new(path)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(Self { core })
    }

    pub fn search(&self, query: &str) -> Result<JsValue, JsValue> {
        let results = self.core.search(query)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        serde_wasm_bindgen::to_value(&results)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
}
