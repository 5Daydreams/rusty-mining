use crate::helpers::canvas_shapes::CanvasRenderingContext2dExt;

use wasm_bindgen::{prelude::Closure, JsCast, JsValue};
use web_sys::{window, CanvasRenderingContext2d};

pub fn start_draw_loop(
    ctx: CanvasRenderingContext2d,
    canvas_width: u32,
    canvas_height: u32,
) -> Result<(), JsValue> {
    // Animation state
    let mut frame_count = 0;
    let mut x_position = 0.0;

    let f = std::rc::Rc::new(std::cell::RefCell::new(None));
    let g = f.clone();

    *g.borrow_mut() = Some(Closure::wrap(Box::new(move || {
        frame_count += 1;

        ctx.draw_grid(canvas_width, canvas_height, 20);

        let radius: f64 = 11.0;
        ctx.set_fill_style_str("#19A151FF");
        let _ = ctx.draw_circle(650.0, 450.0, radius);

        let radius: f64 = 9.5;
        let _ = ctx.draw_circle(670.0, 450.0, radius);

        let radius: f64 = 9.5;
        let _ = ctx.draw_circle(690.0, 450.0, radius);

        // === THIS IS YOUR draw() EQUIVALENT ===
        // Clear canvas
        // ctx.set_fill_style_str("#232e0d");
        // ctx.fill_rect(0.0, 0.0, 800.0, 600.0);

        // // Animate something (like in p5.js draw())
        // x_position = (x_position + 2.0) % 800.0;
        // ctx.set_fill_style_str("#C56161FF");
        // ctx.fill_rect(x_position, 100.0, 50.0, 50.0);

        // // Log every second (like frameRate in p5.js)
        // if frame_count % 60 == 0 {
        //     console_log!("Frame: {}", frame_count);
        // }
        // === END OF draw() EQUIVALENT ===

        // Schedule next frame (this makes it a loop)
        request_animation_frame(f.borrow().as_ref().unwrap());
    }) as Box<dyn FnMut()>));

    // Start the loop
    request_animation_frame(g.borrow().as_ref().unwrap());
    Ok(())
}

pub fn request_animation_frame(f: &Closure<dyn FnMut()>) {
    window()
        .unwrap()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .expect("should register `requestAnimationFrame` OK");
}
