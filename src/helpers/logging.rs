// lifted from the `console_log` example

use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
unsafe extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    pub unsafe fn log(a: &str);
}

#[macro_export]
macro_rules! console_log {
    ($($t:tt)*) => {
        unsafe {
            crate::helpers::logging::log(&format_args!($($t)*).to_string())
        }
    }
}
