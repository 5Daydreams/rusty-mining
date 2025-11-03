use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

pub trait CanvasRenderingContext2dExt {
    fn draw_circle(&self, x: f64, y: f64, radius: f64) -> Result<(), JsValue>;
    fn draw_grid(&self, width: u32, height: u32, element_size: u32);
}

impl CanvasRenderingContext2dExt for CanvasRenderingContext2d {
    fn draw_circle(&self, x: f64, y: f64, radius: f64) -> Result<(), JsValue> {
        self.begin_path();
        self.arc(x, y, radius, 0.0, 2.0 * std::f64::consts::PI)?;
        self.stroke();
        self.fill();
        Ok(())
    }

    fn draw_grid(&self, width: u32, height: u32, element_size: u32) {
        // ctx.set_fill_style_str(value);
        self.set_fill_style_str("#131d38");
        self.fill_rect(0.0, 0.0, width as f64, height as f64);

        for x in 0..(width / element_size) {
            for y in 0..(height / element_size) {
                let iter_sum = x + y;

                if iter_sum % 2 == 0 {
                    self.set_fill_style_str("#777777");
                } else {
                    self.set_fill_style_str("#383838");
                }
                let padding = 1;

                let x = element_size * x + padding;
                let y = element_size * y + padding;

                let element_size = element_size - 2 * padding;

                self.fill_rect(x as f64, y as f64, element_size as f64, element_size as f64);
            }
        }
    }
}
