use middle_korean_translate::{hangul_parse::hangul_parse, hangul_tokenize::hangul_tokenize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn parse(input: &str) -> Result<JsValue, JsError> {
    let tokens = hangul_tokenize(input).map_err(|e| JsError::new(&e))?;
    let result = hangul_parse(tokens).map_err(|e| JsError::new(&e))?;
    Ok(serde_wasm_bindgen::to_value(&result)?)
}
