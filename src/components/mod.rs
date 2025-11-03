pub mod layouts;

use fastrand;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement, Node};

pub struct RandomNumberWidget;

impl RandomNumberWidget {
    pub fn create() -> Node {
        let document = web_sys::window()
            .expect("no global `window` exists")
            .document()
            .expect("should have a document on window");

        // Create container div with flex styling
        let container = document
            .create_element("div")
            .expect("should create div element")
            .dyn_into::<HtmlElement>()
            .expect("should be HtmlElement");

        Self::apply_container_styles(&container);

        // Generate initial random number
        let initial_number = Self::generate_random_number();
        let text_content = format!("Gerado um rand: {}", initial_number);

        // Create and style the paragraph
        let number_display = Self::create_number_display(&document, &text_content);
        container
            .append_child(&number_display)
            .expect("should append display");

        // Create and style the button
        let button = Self::create_button(&document, &number_display);
        container
            .append_child(&button)
            .expect("should append button");

        container.into()
    }

    fn apply_container_styles(container: &HtmlElement) {
        let styles = [
            ("display", "flex"),
            ("flex-direction", "row"),
            ("justify-content", "center"),
            ("align-items", "center"),
            ("gap", "20px"),
            ("margin", "20px 0"),
        ];

        for (property, value) in styles {
            let _ = container.style().set_property(property, value);
        }
    }

    fn create_number_display(document: &Document, text: &str) -> HtmlElement {
        let display = document
            .create_element("p")
            .expect("should create p element")
            .dyn_into::<HtmlElement>()
            .expect("should be HtmlElement");

        display.set_text_content(Some(text));

        let styles = [
            ("width", "200px"),
            ("text-align", "center"),
            ("margin", "0"),
            ("padding", "8px"),
            ("border", "1px solid #ccc"),
        ];

        for (property, value) in styles {
            let _ = display.style().set_property(property, value);
        }

        display
    }

    fn create_button(document: &Document, number_display: &HtmlElement) -> HtmlElement {
        let button = document
            .create_element("button")
            .expect("should create button element")
            .dyn_into::<HtmlElement>()
            .expect("should be HtmlElement");

        button.set_text_content(Some("Press me sempai"));

        let style = button.style();
        style
            .set_property("width", "200px")
            .expect("should set width");
        style
            .set_property("padding", "8px 16px")
            .expect("should set padding");
        style
            .set_property("text-align", "center")
            .expect("should set text-align");

        // Set up click handler
        let display_clone = number_display.clone();
        let closure = Closure::wrap(Box::new(move || {
            let new_number = Self::generate_random_number();
            let new_text = format!("Gerado um rand: {}", new_number);
            display_clone.set_text_content(Some(&new_text));
        }) as Box<dyn FnMut()>);

        button
            .add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())
            .expect("should add event listener");
        closure.forget();

        button
    }

    fn generate_random_number() -> i32 {
        let window = web_sys::window().unwrap();
        let performance = window.performance().unwrap();
        let time_seed = (performance.now() * 1000.0) as u64;

        let mut rng = fastrand::Rng::new();
        rng.seed(time_seed);
        rng.i32(0..100)
    }
}
