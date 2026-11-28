//! Browser entry point. This crate is the only one that knows about the DOM;
//! all cube logic lives in the pure crates it depends on.

use wasm_bindgen::prelude::*;
use web_sys::{Document, Element};

/// Trunk compiles this binary to WASM and calls `main` once the module is
/// instantiated.
fn main() {
    console_error_panic_hook::set_once();
    if let Err(err) = start() {
        web_sys::console::error_1(&err);
    }
}

fn start() -> Result<(), JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| JsValue::from_str("no document available"))?;

    // Rust -> JS: every call below crosses the boundary into the DOM.
    let status = element_by_id(&document, "status")?;
    status.set_text_content(Some(&format!("WASM loaded: {}", cube_core::wiring_check())));

    // JS -> Rust: the browser calls back into WASM on every click.
    let button = element_by_id(&document, "click-me")?;
    let output = element_by_id(&document, "output")?;
    let mut clicks = 0u32;
    let on_click = Closure::<dyn FnMut()>::new(move || {
        clicks += 1;
        output.set_text_content(Some(&format!("Rust handled {clicks} click(s)")));
    });
    button.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())?;

    // The closure owns `clicks` and `output` on the Rust side; JS only holds
    // a handle to it. Dropping it here would leave the listener dangling, so
    // it is leaked on purpose: it has to live as long as the page does.
    on_click.forget();

    Ok(())
}

fn element_by_id(document: &Document, id: &str) -> Result<Element, JsValue> {
    document
        .get_element_by_id(id)
        .ok_or_else(|| JsValue::from_str(&format!("missing element #{id}")))
}
