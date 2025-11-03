mod anim_loop;
mod components;
#[macro_use]
mod helpers;

use wasm_bindgen::prelude::*;
// use web_sys::wasm_bindgen::JsCast;

#[wasm_bindgen(start)]
pub fn run() -> Result<(), JsValue> {
    console_log!("Hello Web World");

    let body = helpers::get_body().unwrap();

    let header = components::layouts::HeaderSection::create("Titulo da Página")
        .expect("Error trying to extract html header");
    body.append_child(&header)?;

    let random_widget = components::RandomNumberWidget::create();
    body.append_child(&random_widget)?;

    // // Canvas
    // let config = helpers::canvas_setup::CanvasConfig::default();
    // let (canvas, ctx) = helpers::canvas_setup::create_canvas(&config)?;
    // body.append_child(&canvas)?;

    // // Start animation loop
    // anim_loop::start_draw_loop(ctx, config.width, config.height)?;

    Ok(())
}
