mod app;
mod components;
mod config;
mod constants;
mod hooks;
mod leaflet;
mod services;
mod tauri;
mod types;
mod utils;

use app::App;

/// Mirrors the React entry point: expose build-time config as `data-*`
/// attributes on `<body>` (the Playwright tests rely on these), then mount.
fn set_body_data_attributes() {
    let Some(body) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.body())
    else {
        return;
    };
    let _ = body.set_attribute("data-runtime", "tauri");
    let _ = body.set_attribute("data-map-tiles-source", config::TILE_SOURCE);
    let _ = body.set_attribute("data-map-tiles-base-url", config::MAP_BASE_URL);
}

fn main() {
    set_body_data_attributes();

    let root = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("root"))
        .expect("#root missing in index.html");

    yew::Renderer::<App>::with_root(root).render();
}
