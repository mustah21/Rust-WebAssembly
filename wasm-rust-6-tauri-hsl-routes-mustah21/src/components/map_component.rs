//! Main map component: orchestrates the Leaflet hooks and the sub-components.

use crate::hooks::use_route_stop_markers::StopOptions;
use wasm_bindgen::{JsCast, JsValue};
use yew::prelude::*;

use super::{ClickPopupMenu, MapContainer};
use crate::hooks::{
    use_all_transport_lines, use_from_to_markers, use_map_click_handler, use_map_initialization,
    use_route_polylines, use_route_stop_markers, MapInit,
};
use crate::types::{Location, Route};

/// Port of `delete L.Icon.Default.prototype._getIconUrl; L.Icon.Default.mergeOptions({...})`,
/// done with `js_sys::Reflect` against the global `L`.
fn configure_default_icons() -> Result<(), JsValue> {
    use js_sys::{Function, Object, Reflect};

    let get = |target: &JsValue, key: &str| Reflect::get(target, &JsValue::from_str(key));

    let leaflet = get(&js_sys::global(), "L")?;
    let default_icon = get(&get(&leaflet, "Icon")?, "Default")?;

    let proto = get(&default_icon, "prototype")?;
    Reflect::delete_property(
        proto.unchecked_ref::<Object>(),
        &JsValue::from_str("_getIconUrl"),
    )?;

    let options = Object::new();
    for (key, url) in [
        ("iconRetinaUrl", "/images/marker-icon-2x.png"),
        ("iconUrl", "/images/marker-icon.png"),
        ("shadowUrl", "/images/marker-shadow.png"),
    ] {
        Reflect::set(&options, &JsValue::from_str(key), &JsValue::from_str(url))?;
    }

    get(&default_icon, "mergeOptions")?
        .dyn_into::<Function>()?
        .call1(&default_icon, &options)?;
    Ok(())
}

#[derive(Properties, PartialEq)]
pub struct MapComponentProps {
    pub from_loc: Option<Location>,
    pub to_loc: Option<Location>,
    pub routes: Vec<Route>,
    pub selected_route_indices: Vec<usize>,
    pub show_extended_stops: bool,
    pub show_each_stop_on_route: bool,
    pub show_all_stops_for_selected_transports: bool,
    pub transport_modes: Vec<String>,
    pub modes_show_all_lines: Vec<String>,
    pub on_set_from: Callback<(f64, f64)>,
    pub on_set_to: Callback<(f64, f64)>,
    pub on_route_click: Callback<usize>,
}

#[function_component(MapComponent)]
pub fn map_component(props: &MapComponentProps) -> Html {
    // Declared first so it runs before any marker-creating effect below.
    use_effect_with((), |_| {
        if let Err(err) = configure_default_icons() {
            web_sys::console::error_2(&"Failed to configure Leaflet icons:".into(), &err);
        }
        || ()
    });

    let map_ref = use_node_ref();

    let MapInit { map, is_ready } = use_map_initialization(&map_ref);

    let click = use_map_click_handler(&map, is_ready);

    use_from_to_markers(&map, props.from_loc.clone(), props.to_loc.clone());

    use_route_polylines(
        &map,
        &props.routes,
        &props.selected_route_indices,
        &props.on_route_click,
    );

    use_all_transport_lines(&map, &props.modes_show_all_lines, is_ready);

    use_route_stop_markers(
        &map,
        &props.routes,
        &props.selected_route_indices,
        StopOptions {
            show_extended: props.show_extended_stops,
            show_each: props.show_each_stop_on_route,
            show_all: props.show_all_stops_for_selected_transports,
        },
        &props.transport_modes,
    );

    html! {
        <div class="map-component-wrapper">
            <MapContainer node_ref={map_ref} />
            <ClickPopupMenu
                click_menu={click.menu}
                on_set_from={props.on_set_from.clone()}
                on_set_to={props.on_set_to.clone()}
                on_close={click.close.clone()}
            />
        </div>
    }
}
