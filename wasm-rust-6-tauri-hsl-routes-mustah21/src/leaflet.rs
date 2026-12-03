//! Minimal typed surface over Leaflet. All raw `JsValue` handling stays here.

use js_sys::{Function, Reflect};
use serde::Serialize;
use wasm_bindgen::prelude::*;
use web_sys::HtmlElement;

#[wasm_bindgen]
extern "C" {
    /// Any Leaflet layer (`L.CircleMarker`, `L.Polyline`, `L.TileLayer`, ...).
    pub type Layer;
    #[wasm_bindgen(method, js_name = addTo)]
    fn add_to(this: &Layer, map: &JsValue) -> Layer;
    #[wasm_bindgen(method, js_name = on)]
    fn layer_on(this: &Layer, event: &str, handler: &Function);

    type MapJs;
    #[wasm_bindgen(method, js_name = setView)]
    fn set_view_js(this: &MapJs, center: &JsValue, zoom: u8) -> MapJs;
    #[wasm_bindgen(method, js_name = remove)]
    fn remove_js(this: &MapJs);
    #[wasm_bindgen(method, js_name = removeLayer)]
    fn remove_layer_js(this: &MapJs, layer: &Layer);
    #[wasm_bindgen(method, js_name = hasLayer)]
    fn has_layer_js(this: &MapJs, layer: &Layer) -> bool;
    #[wasm_bindgen(method, js_name = getPane)]
    fn get_pane_js(this: &MapJs, name: &str) -> Option<HtmlElement>;
    #[wasm_bindgen(method, js_name = createPane)]
    fn create_pane_js(this: &MapJs, name: &str) -> HtmlElement;
    #[wasm_bindgen(method, js_name = on)]
    fn on_js(this: &MapJs, event: &str, handler: &Function);
    #[wasm_bindgen(method, js_name = off)]
    fn off_js(this: &MapJs, event: &str, handler: &Function);
    #[wasm_bindgen(method, js_name = latLngToContainerPoint)]
    fn lat_lng_to_container_point_js(this: &MapJs, latlng: &JsValue) -> JsValue;

    /// A Leaflet handler such as `map.dragging`.
    type Handler;
    #[wasm_bindgen(method, js_name = enabled)]
    fn handler_enabled_js(this: &Handler) -> bool;
    #[wasm_bindgen(method, catch, js_name = enable)]
    fn handler_enable_js(this: &Handler) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch, js_name = disable)]
    fn handler_disable_js(this: &Handler) -> Result<(), JsValue>;

    #[wasm_bindgen(js_namespace = L, js_name = map, catch)]
    fn map_js(element: &HtmlElement) -> Result<MapJs, JsValue>;
    #[wasm_bindgen(js_namespace = L, js_name = tileLayer)]
    fn tile_layer_js(url: &str, options: &JsValue) -> Layer;
    #[wasm_bindgen(js_namespace = L, js_name = circleMarker)]
    fn circle_marker_js(latlng: &JsValue, options: &JsValue) -> Layer;
    #[wasm_bindgen(js_namespace = L, js_name = polyline)]
    fn polyline_js(latlngs: &JsValue, options: &JsValue) -> Layer;
    #[wasm_bindgen(js_namespace = L, js_name = divIcon)]
    fn div_icon_js(options: &JsValue) -> JsValue;
    #[wasm_bindgen(js_namespace = L, js_name = marker)]
    fn marker_js(latlng: &JsValue, options: &JsValue) -> Layer;

    #[wasm_bindgen(js_namespace = ["L", "DomEvent"], js_name = stopPropagation)]
    fn dom_event_stop_propagation_js(event: &JsValue);
    #[wasm_bindgen(js_namespace = ["L", "DomEvent"], js_name = disableClickPropagation)]
    fn dom_disable_click_propagation_js(element: &web_sys::Element);
    #[wasm_bindgen(js_namespace = ["L", "DomEvent"], js_name = disableScrollPropagation)]
    fn dom_disable_scroll_propagation_js(element: &web_sys::Element);

    #[wasm_bindgen(method, js_name = bindPopup)]
    fn bind_popup_js(this: &Layer, content: &str) -> Layer;
    #[wasm_bindgen(method, js_name = bindTooltip)]
    fn bind_tooltip_js(this: &Layer, content: &str, options: &JsValue) -> Layer;
    #[wasm_bindgen(method, js_name = setRadius)]
    fn set_radius_js(this: &Layer, radius: f64) -> Layer;
    #[wasm_bindgen(method, js_name = getRadius)]
    fn get_radius_js(this: &Layer) -> f64;

}

fn to_js(value: &impl Serialize) -> JsValue {
    serde_wasm_bindgen::to_value(value).unwrap_or(JsValue::UNDEFINED)
}

fn get_f64(target: &JsValue, key: &str) -> Option<f64> {
    Reflect::get(target, &JsValue::from_str(key)).ok()?.as_f64()
}

/// Handle to a live `L.Map`. Compared by JS identity so it can be an effect dependency.
#[derive(Clone, PartialEq, Debug)]
pub struct LeafletMap(pub JsValue);

impl LeafletMap {
    fn js(&self) -> &MapJs {
        self.0.unchecked_ref()
    }

    /// `map.dragging`, or `None` when the map has no dragging handler.
    fn dragging(&self) -> Option<Handler> {
        let value = Reflect::get(&self.0, &JsValue::from_str("dragging")).ok()?;
        if value.is_undefined() || value.is_null() {
            None
        } else {
            Some(value.unchecked_into())
        }
    }

    /// `new L.Map(element).setView([lat, lng], zoom)`
    pub fn create(element: &HtmlElement, lat: f64, lng: f64, zoom: u8) -> Result<Self, JsValue> {
        let map = map_js(element)?;
        let map = map.set_view_js(&to_js(&[lat, lng]), zoom);
        Ok(Self(map.into()))
    }

    /// `map.remove()`
    pub fn destroy(&self) {
        self.js().remove_js();
    }

    /// `layer.addTo(map)`
    pub fn add(&self, layer: &Layer) {
        layer.add_to(&self.0);
    }

    /// `map.removeLayer(layer)` if it is still on the map.
    pub fn remove_layer(&self, layer: &Layer) {
        if self.js().has_layer_js(layer) {
            self.js().remove_layer_js(layer);
        }
    }

    /// Create a custom pane once (`map.getPane(..) ?? map.createPane(..)`).
    pub fn ensure_pane(&self, name: &str, z_index: u32, pointer_events_none: bool) {
        if self.js().get_pane_js(name).is_some() {
            return;
        }
        let pane = self.js().create_pane_js(name);
        let style = pane.style();
        let _ = style.set_property("z-index", &z_index.to_string());
        if pointer_events_none {
            let _ = style.set_property("pointer-events", "none");
        }
    }

    /// `map.latLngToContainerPoint([lat, lng])` as `(x, y)` pixels.
    pub fn container_point(&self, lat: f64, lng: f64) -> Option<(f64, f64)> {
        let point = self.js().lat_lng_to_container_point_js(&to_js(&[lat, lng]));
        Some((get_f64(&point, "x")?, get_f64(&point, "y")?))
    }

    /// `map.dragging?.enabled()`; `None` when the map has no dragging handler.
    pub fn dragging_enabled(&self) -> Option<bool> {
        self.dragging().map(|h| h.handler_enabled_js())
    }

    /// `map.dragging.enable()` / `.disable()`. Errors (e.g. on a removed map) are ignored.
    pub fn set_dragging_enabled(&self, enabled: bool) {
        if let Some(handler) = self.dragging() {
            let _ = if enabled {
                handler.handler_enable_js()
            } else {
                handler.handler_disable_js()
            };
        }
    }

    /// Subscribe to a map event. The listener is removed when the returned guard drops.
    pub fn on(&self, event: &'static str, handler: impl FnMut(JsValue) + 'static) -> MapListener {
        let closure = Closure::<dyn FnMut(JsValue)>::new(handler);
        self.js().on_js(event, closure.as_ref().unchecked_ref());
        MapListener {
            map: self.clone(),
            event,
            closure,
        }
    }
}

/// RAII guard for `map.on(event, handler)`; dropping it calls `map.off(event, handler)`.
pub struct MapListener {
    map: LeafletMap,
    event: &'static str,
    closure: Closure<dyn FnMut(JsValue)>,
}

impl Drop for MapListener {
    fn drop(&mut self) {
        self.map
            .js()
            .off_js(self.event, self.closure.as_ref().unchecked_ref());
    }
}

/// Latitude/longitude of a Leaflet mouse event (`e.latlng`).
pub fn event_latlng(event: &JsValue) -> Option<(f64, f64)> {
    let latlng = Reflect::get(event, &JsValue::from_str("latlng")).ok()?;
    Some((get_f64(&latlng, "lat")?, get_f64(&latlng, "lng")?))
}

/// Attach a handler to a layer for the lifetime of the page (debug use only).
pub fn layer_on_forever(layer: &Layer, event: &str, handler: impl FnMut(JsValue) + 'static) {
    let closure = Closure::<dyn FnMut(JsValue)>::new(handler);
    layer.layer_on(event, closure.as_ref().unchecked_ref());
    closure.forget();
}

/// `L.DomEvent.stopPropagation(event)`
pub fn stop_propagation(event: &JsValue) {
    dom_event_stop_propagation_js(event);
}

/// `L.DomEvent.disableClickPropagation(element)`
pub fn disable_click_propagation(element: &HtmlElement) {
    dom_disable_click_propagation_js(element);
}

/// `L.DomEvent.disableScrollPropagation(element)`
pub fn disable_scroll_propagation(element: &HtmlElement) {
    dom_disable_scroll_propagation_js(element);
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TileLayerOptions {
    pub attribution: &'static str,
    pub max_zoom: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_tile_url: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircleMarkerOptions {
    pub radius: f64,
    pub fill_color: &'static str,
    pub color: &'static str,
    pub weight: f64,
    pub opacity: f64,
    pub fill_opacity: f64,
    pub bubbling_mouse_events: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PolylineOptions {
    pub color: &'static str,
    pub weight: f64,
    pub opacity: f64,
    pub line_join: &'static str,
    pub interactive: bool,
    pub pane: &'static str,
}

/// Options for a clickable route line (the color is computed per leg).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteLineOptions {
    pub color: String,
    pub weight: f64,
    pub opacity: f64,
    pub line_join: &'static str,
    pub bubbling_mouse_events: bool,
}

#[derive(Serialize)]
pub struct LatLng {
    pub lat: f64,
    pub lng: f64,
}

/// `L.tileLayer(url, options)`
pub fn tile_layer(url: &str, options: &TileLayerOptions) -> Layer {
    tile_layer_js(url, &to_js(options))
}

/// `L.circleMarker([lat, lon], options)`
pub fn circle_marker(lat: f64, lon: f64, options: &CircleMarkerOptions) -> Layer {
    circle_marker_js(&to_js(&[lat, lon]), &to_js(options))
}

/// `L.polyline(latLngs, options)`
pub fn polyline(points: &[LatLng], options: &PolylineOptions) -> Layer {
    polyline_js(&to_js(&points), &to_js(options))
}

/// A polyline plus its click handler. Dropping it frees the handler, so remove
/// the layer from the map first.
pub struct ClickLayer {
    pub layer: Layer,
    _handler: Closure<dyn FnMut(JsValue)>,
}

/// `L.polyline(points, options).on("click", e => { L.DomEvent.stopPropagation(e); on_click(); })`
pub fn clickable_polyline(
    points: &[LatLng],
    options: &RouteLineOptions,
    mut on_click: impl FnMut() + 'static,
) -> ClickLayer {
    let layer = polyline_js(&to_js(&points), &to_js(options));
    let handler = Closure::<dyn FnMut(JsValue)>::new(move |event: JsValue| {
        dom_event_stop_propagation_js(&event);
        on_click();
    });
    layer.layer_on("click", handler.as_ref().unchecked_ref());
    ClickLayer {
        layer,
        _handler: handler,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DivIconOptions<'a> {
    class_name: &'a str,
    html: &'a str,
    icon_size: [u32; 2],
    icon_anchor: [u32; 2],
}

#[derive(Serialize)]
struct StaticMarkerOptions {
    interactive: bool,
    keyboard: bool,
}

/// Non-interactive `L.marker` with an `L.divIcon` (used for route arrowheads).
pub fn div_icon_marker(
    lat: f64,
    lng: f64,
    class_name: &str,
    html: &str,
    size: u32,
    anchor: u32,
) -> Layer {
    let icon = div_icon_js(&to_js(&DivIconOptions {
        class_name,
        html,
        icon_size: [size, size],
        icon_anchor: [anchor, anchor],
    }));
    let options = to_js(&StaticMarkerOptions {
        interactive: false,
        keyboard: false,
    });
    let _ = Reflect::set(&options, &JsValue::from_str("icon"), &icon);
    marker_js(&to_js(&[lat, lng]), &options)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopMarkerOptions<'a> {
    radius: f64,
    fill_color: &'a str,
    color: &'static str,
    weight: f64,
    opacity: f64,
    fill_opacity: f64,
    bubbling_mouse_events: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TooltipOptions {
    permanent: bool,
    interactive: bool,
    direction: &'static str,
    offset: [i32; 2],
    class_name: &'static str,
}

/// `event.tooltip.getElement()` of a `tooltipopen` event.
fn event_tooltip_element(event: &JsValue) -> Option<HtmlElement> {
    let tooltip = Reflect::get(event, &JsValue::from_str("tooltip")).ok()?;
    let get_element: Function = Reflect::get(&tooltip, &JsValue::from_str("getElement"))
        .ok()?
        .dyn_into()
        .ok()?;
    get_element.call0(&tooltip).ok()?.dyn_into().ok()
}

/// A circle marker for a stop, with a popup and an optional permanent name tooltip.
/// Remove `layer` from the map before dropping this, since dropping frees the handlers.
pub struct StopMarker {
    pub layer: Layer,
    _handlers: Vec<Closure<dyn FnMut(JsValue)>>,
}

impl StopMarker {
    /// `L.circleMarker([lat, lon], {...}).bindPopup(popup_html)`; not yet added to a map.
    pub fn new(lat: f64, lon: f64, radius: f64, fill_color: &str, popup_html: &str) -> Self {
        let options = StopMarkerOptions {
            radius,
            fill_color,
            color: "#fff",
            weight: 1.0,
            opacity: 1.0,
            fill_opacity: 0.9,
            bubbling_mouse_events: false,
        };
        let layer = circle_marker_js(&to_js(&[lat, lon]), &to_js(&options));
        layer.bind_popup_js(popup_html);
        Self {
            layer,
            _handlers: Vec::new(),
        }
    }

    /// `marker.setRadius(Math.max(marker.getRadius(), radius))`
    pub fn raise_radius(&self, radius: f64) {
        let current = self.layer.get_radius_js();
        self.layer.set_radius_js(current.max(radius));
    }

    /// Permanent, interactive tooltip above the marker. `on_open` receives the tooltip
    /// element each time the tooltip opens.
    pub fn bind_sticky_tooltip(
        &mut self,
        text_html: &str,
        mut on_open: impl FnMut(Option<HtmlElement>) + 'static,
    ) {
        // Registered before binding so the first (immediate) open is not missed.
        let handler = Closure::<dyn FnMut(JsValue)>::new(move |event: JsValue| {
            on_open(event_tooltip_element(&event));
        });
        self.layer
            .layer_on("tooltipopen", handler.as_ref().unchecked_ref());
        self._handlers.push(handler);

        let options = TooltipOptions {
            permanent: true,
            interactive: true,
            direction: "top",
            offset: [0, -8],
            class_name: "stop-sticky-tooltip",
        };
        self.layer.bind_tooltip_js(text_html, &to_js(&options));
    }
}
