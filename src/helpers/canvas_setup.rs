use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

pub struct CanvasConfig {
    pub width: u32,
    pub height: u32,
    pub id: String,
}

impl Default for CanvasConfig {
    fn default() -> Self {
        Self {
            width: 800,
            height: 600,
            id: "my-canvas".to_string(),
        }
    }
}

pub fn create_canvas(
    config: &CanvasConfig,
) -> Result<(HtmlCanvasElement, CanvasRenderingContext2d), JsValue> {
    let document = web_sys::window().unwrap().document().unwrap();
    let canvas = document
        .create_element("canvas")?
        .dyn_into::<HtmlCanvasElement>()?;

    canvas.set_width(config.width);
    canvas.set_height(config.height);
    canvas.set_id(&config.id);

    let styles = [
        ("display", "block"),
        ("margin", "20px auto"),
        ("padding", "5px 1rem"),
        ("box-sizing", "border-box"),
    ];

    for (property, value) in styles {
        canvas.style().set_property(property, value)?;
    }

    let ctx = canvas
        .get_context("2d")?
        .unwrap()
        .dyn_into::<CanvasRenderingContext2d>()?;

    Ok((canvas, ctx))
}
