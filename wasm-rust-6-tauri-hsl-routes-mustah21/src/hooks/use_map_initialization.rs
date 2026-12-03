//! Creates the Leaflet map inside the mounted element, adds the tile layer and
//! tears everything down on unmount.

use js_sys::Reflect;
use wasm_bindgen::JsValue;
use web_sys::HtmlElement;
use yew::prelude::*;

use crate::config::{
    default_lat, default_lng, default_zoom, enable_tile_debug, hsl_api_key, IS_TAURI, MAP_BASE_URL,
};
use crate::leaflet::{self, LeafletMap, TileLayerOptions};

const DEBUG_ERROR_TILE: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

#[derive(Clone, PartialEq)]
pub struct MapInit {
    pub map: Option<LeafletMap>,
    pub is_ready: bool,
}

fn set_global_map(value: &JsValue) {
    let _ = Reflect::set(&js_sys::global(), &"__leafletMap".into(), value);
}

fn tile_base_url() -> String {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.body())
        .and_then(|b| b.get_attribute("data-map-tiles-base-url"))
        .unwrap_or_else(|| MAP_BASE_URL.to_string())
}

fn add_tile_layer(map: &LeafletMap) {
    let key = hsl_api_key();
    if !IS_TAURI && key.is_empty() {
        return;
    }
    let key_param = if key.is_empty() {
        String::new()
    } else {
        format!("?digitransit-subscription-key={key}")
    };
    let url = format!(
        "{}/hsl-map/{{z}}/{{x}}/{{y}}.png{key_param}",
        tile_base_url()
    );

    let debug = enable_tile_debug();
    let layer = leaflet::tile_layer(
        &url,
        &TileLayerOptions {
            attribution: "&copy; <a href=\"https://www.hsl.fi/hsl/kartta\">HSL</a>",
            max_zoom: 18,
            error_tile_url: debug.then_some(DEBUG_ERROR_TILE),
        },
    );
    if debug {
        leaflet::layer_on_forever(&layer, "tileerror", |err| {
            web_sys::console::error_2(&"[use_map_initialization] Tile loading error:".into(), &err);
        });
    }
    map.add(&layer);
}

fn create_map(element: &HtmlElement) -> Option<LeafletMap> {
    // Clear a stale Leaflet id left on the element by a previous map.
    let _ = Reflect::set(element, &"_leaflet_id".into(), &JsValue::UNDEFINED);

    match LeafletMap::create(element, default_lat(), default_lng(), default_zoom()) {
        Ok(map) => {
            // Exposed for the Playwright tests, same as the React version.
            set_global_map(&map.0);
            add_tile_layer(&map);
            Some(map)
        }
        Err(err) => {
            web_sys::console::error_2(
                &"[use_map_initialization] Failed to initialize map:".into(),
                &err,
            );
            None
        }
    }
}

fn destroy_map(map: &LeafletMap, element: Option<&HtmlElement>) {
    map.destroy();
    let current = Reflect::get(&js_sys::global(), &"__leafletMap".into()).ok();
    if current.as_ref() == Some(&map.0) {
        set_global_map(&JsValue::NULL);
    }
    if let Some(element) = element {
        let _ = Reflect::set(element, &"_leaflet_id".into(), &JsValue::UNDEFINED);
    }
}

#[hook]
pub fn use_map_initialization(map_ref: &NodeRef) -> MapInit {
    let map = use_state(|| None::<LeafletMap>);
    let is_ready = use_state(|| false);

    {
        let (map, is_ready) = (map.clone(), is_ready.clone());
        use_effect_with(map_ref.clone(), move |map_ref| {
            let element = map_ref.cast::<HtmlElement>();
            let created = element.as_ref().and_then(create_map);

            if let Some(created) = &created {
                map.set(Some(created.clone()));
                is_ready.set(true);
            }

            move || {
                is_ready.set(false);
                map.set(None);
                if let Some(created) = created {
                    destroy_map(&created, element.as_ref());
                }
            }
        });
    }

    MapInit {
        map: (*map).clone(),
        is_ready: *is_ready,
    }
}
