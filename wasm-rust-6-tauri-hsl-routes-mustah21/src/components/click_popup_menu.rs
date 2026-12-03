//! Popup menu shown when clicking the map: positioned at the click point with
//! "Start" and "End" buttons.

use yew::prelude::*;

/// Click position in container pixels (`x`, `y`) and map coordinates (`lat`, `lng`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ClickMenu {
    pub x: f64,
    pub y: f64,
    pub lat: f64,
    pub lng: f64,
}

#[derive(Properties, PartialEq)]
pub struct ClickPopupMenuProps {
    pub click_menu: Option<ClickMenu>,
    pub on_set_from: Callback<(f64, f64)>,
    pub on_set_to: Callback<(f64, f64)>,
    pub on_close: Callback<()>,
}

#[function_component(ClickPopupMenu)]
pub fn click_popup_menu(props: &ClickPopupMenuProps) -> Html {
    let Some(menu) = props.click_menu else {
        return html! {};
    };

    let stop_mouse = Callback::from(|e: MouseEvent| e.stop_propagation());

    let on_close = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };
    let on_start = {
        let (set_from, close) = (props.on_set_from.clone(), props.on_close.clone());
        Callback::from(move |_: MouseEvent| {
            set_from.emit((menu.lat, menu.lng));
            close.emit(());
        })
    };
    let on_end = {
        let (set_to, close) = (props.on_set_to.clone(), props.on_close.clone());
        Callback::from(move |_: MouseEvent| {
            set_to.emit((menu.lat, menu.lng));
            close.emit(());
        })
    };

    html! {
        <div
            class="map-click-menu-anchor"
            style={format!("left: {}px; top: {}px;", menu.x, menu.y)}
            onmousedown={stop_mouse.clone()}
            onclick={stop_mouse}
        >
            <div class="map-click-popup">
                <button
                    type="button"
                    class="leaflet-popup-close-button map-click-popup-close"
                    aria-label="Close"
                    onclick={on_close}
                >
                    <span aria-hidden="true">{ "x" }</span>
                </button>
                <button type="button" class="map-popup-btn" onclick={on_start}>
                    { "Start" }
                </button>
                <button type="button" class="map-popup-btn" onclick={on_end}>
                    { "End" }
                </button>
            </div>
        </div>
    }
}
