//! Browser entry point. Trunk compiles this binary to WASM and calls `main`
//! once the module is instantiated.

fn main() {
    console_error_panic_hook::set_once();
    if let Err(err) = app::start() {
        web_sys::console::error_1(&err);
    }
}
