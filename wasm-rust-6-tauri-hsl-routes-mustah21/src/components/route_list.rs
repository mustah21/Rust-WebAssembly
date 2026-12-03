use js_sys::{Array, Function, Object, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition};
use yew::prelude::*;

use crate::types::Route;

/// `toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })`
fn format_time(ms: f64) -> String {
    let date = js_sys::Date::new(&JsValue::from_f64(ms));
    let opts = Object::new();
    let _ = Reflect::set(&opts, &"hour".into(), &"2-digit".into());
    let _ = Reflect::set(&opts, &"minute".into(), &"2-digit".into());
    Reflect::get(&date, &"toLocaleTimeString".into())
        .ok()
        .and_then(|f| f.dyn_into::<Function>().ok())
        .and_then(|f| f.call2(&date, &Array::new(), &opts).ok())
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

fn format_duration(seconds: f64) -> String {
    let h = (seconds / 3600.0).floor() as u64;
    let m = ((seconds % 3600.0) / 60.0).floor() as u64;
    if h > 0 {
        format!("{h}h {m}m")
    } else {
        format!("{m}m")
    }
}

#[derive(Properties, PartialEq)]
pub struct RouteListProps {
    pub routes: Vec<Route>,
    pub selected_ids: Vec<usize>,
    pub on_toggle_route: Callback<usize>,
}

#[function_component(RouteList)]
pub fn route_list(props: &RouteListProps) -> Html {
    let route_count = props.routes.len();
    let card_refs = use_memo(route_count, |n| {
        (0..*n).map(|_| NodeRef::default()).collect::<Vec<_>>()
    });
    let prev_selected = use_mut_ref(Vec::<usize>::new);

    // Scroll the first newly selected card into view.
    {
        let card_refs = card_refs.clone();
        use_effect_with(props.selected_ids.clone(), move |selected| {
            let newly = selected
                .iter()
                .find(|id| !prev_selected.borrow().contains(id))
                .copied();
            if let Some(idx) = newly {
                if let Some(el) = card_refs.get(idx).and_then(|r| r.cast::<Element>()) {
                    let opts = ScrollIntoViewOptions::new();
                    opts.set_behavior(ScrollBehavior::Smooth);
                    opts.set_block(ScrollLogicalPosition::Nearest);
                    el.scroll_into_view_with_scroll_into_view_options(&opts);
                }
            }
            *prev_selected.borrow_mut() = selected.clone();
            || ()
        });
    }

    if props.routes.is_empty() {
        return html! { <div class="route-empty">{ "No routes found. Try searching." }</div> };
    }

    html! {
        <div class="route-list" role="list" aria-label="Route suggestions">
            { for props.routes.iter().enumerate().map(|(index, route)| {
                let is_selected = props.selected_ids.contains(&index);
                let checkbox_id = format!("route-toggle-{index}");
                let onchange = {
                    let cb = props.on_toggle_route.clone();
                    Callback::from(move |_: Event| cb.emit(index))
                };
                let last = route.legs.len().saturating_sub(1);

                html! {
                    <div
                        key={index}
                        ref={card_refs[index].clone()}
                        class={classes!("route-card", is_selected.then_some("selected"))}
                        role="listitem"
                    >
                        <label class="route-card-label" for={checkbox_id.clone()}>
                            <div class="route-card-content">
                                <div class="route-header">
                                    <span>
                                        { format!("{} - {}", format_time(route.start_time), format_time(route.end_time)) }
                                    </span>
                                    <span>{ format_duration(route.duration) }</span>
                                </div>
                                <div class="route-details">
                                    { for route.legs.iter().enumerate().map(|(i, leg)| {
                                        let name = if leg.mode == "WALK" {
                                            "Walk".to_string()
                                        } else {
                                            leg.route
                                                .as_ref()
                                                .and_then(|r| r.short_name.clone())
                                                .filter(|s| !s.is_empty())
                                                .unwrap_or_else(|| "Transit".to_string())
                                        };
                                        html! {
                                            <span key={i}>
                                                { name }
                                                { if i < last { " → " } else { "" } }
                                            </span>
                                        }
                                    }) }
                                    <div class="route-walking-distance">
                                        { format!("{}m walking", route.walk_distance.round() as i64) }
                                    </div>
                                </div>
                            </div>
                            <input
                                id={checkbox_id}
                                type="checkbox"
                                class="route-card-checkbox"
                                checked={is_selected}
                                {onchange}
                                aria-label={format!("Show route {} on map", index + 1)}
                            />
                        </label>
                    </div>
                }
            }) }
        </div>
    }
}
