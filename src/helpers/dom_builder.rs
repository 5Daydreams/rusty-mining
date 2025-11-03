use wasm_bindgen::prelude::*;

pub struct ElementBuilder {
    element: web_sys::Element,
}

impl ElementBuilder {
    pub fn new(tag: &str) -> Result<Self, JsValue> {
        let document = web_sys::window().unwrap().document().unwrap();
        let element = document.create_element(tag)?;
        Ok(ElementBuilder { element })
    }
    
    pub fn text(self, text: &str) -> Self {
        self.element.set_text_content(Some(text));
        self
    }
    
    pub fn style(self, property: &str, value: &str) -> Self {
        let _ = self.element.dyn_ref::<web_sys::HtmlElement>()
            .unwrap()
            .style()
            .set_property(property, value);
        self
    }
    
    pub fn build(self) -> web_sys::Element {
        self.element
    }
    
    pub fn build_html(self) -> Result<web_sys::HtmlElement, JsValue> {
        Ok(self.element.dyn_into()?)
    }

}

// Convenience functions
pub fn heading1(text: &str) -> Result<web_sys::HtmlElement, JsValue> {
    ElementBuilder::new("h1")?
        .text(text)
        .build_html()
}

pub fn paragraph(text: &str) -> Result<web_sys::HtmlElement, JsValue> {
    ElementBuilder::new("p")?
        .text(text)
        .build_html()
}

pub fn button(text: &str) -> Result<web_sys::HtmlElement, JsValue> {
    ElementBuilder::new("button")?
        .text(text)
        .build_html()
}

pub fn flex_container() -> Result<web_sys::HtmlElement, JsValue> {
    ElementBuilder::new("div")?
        .style("display", "flex")
        .style("flex-direction", "row")
        .style("justify-content", "center")
        .style("align-items", "center")
        .style("gap", "20px")
        .style("margin", "20px 0")
        .build_html()
}