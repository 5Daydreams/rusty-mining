use wasm_bindgen::prelude::*;

use crate::helpers::dom_builder;

pub struct HeaderSection;

impl HeaderSection {
    pub fn create(title: &str) -> Result<web_sys::HtmlElement, JsValue> {

        let title_el = dom_builder::heading1(title)?;
        title_el.style().set_property("color", "#CCCCCC")?;

        Ok(title_el)
    }
}