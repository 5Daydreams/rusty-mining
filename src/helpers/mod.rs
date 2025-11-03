pub mod canvas_setup;
pub mod canvas_shapes;
pub mod dom_builder;
pub mod logging;

use wasm_bindgen::prelude::*;
use web_sys::wasm_bindgen::JsCast;

pub fn get_body() -> Result<web_sys::HtmlElement, JsValue> {
    let window = web_sys::window().expect("no global window");
    let document = window.document().expect("no document");
    Ok(document.body().expect("Error maybe"))
}
