use app_gpui::run_app;

#[cfg(not(target_family = "wasm"))]
fn main() {
    env_logger::init();

    run_app();
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    env_logger::init();

    gpui_platform::web_init();

    run_app();
}
