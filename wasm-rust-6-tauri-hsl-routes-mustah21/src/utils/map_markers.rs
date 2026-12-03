//! Marker-specific utilities: leg colors and tooltip interaction guards.

use gloo_events::{EventListener, EventListenerOptions};
use web_sys::{Event, EventTarget, HtmlElement};

use crate::constants::mode_color;
use crate::leaflet::{self, LeafletMap};
use crate::types::Leg;
use crate::utils::map_helpers::adjust_brightness;

/// Polyline color for a leg: the route's own color, else its mode color (darkened
/// for later routes so overlapping routes stay distinguishable).
pub fn leg_color(leg: &Leg, route_index: usize) -> String {
    if let Some(color) = leg
        .route
        .as_ref()
        .and_then(|r| r.color.as_deref())
        .filter(|c| !c.is_empty())
    {
        return format!("#{color}");
    }
    let base = mode_color(&leg.mode).unwrap_or("#666666");
    if route_index > 0 {
        adjust_brightness(base, (route_index * 10) as i32)
    } else {
        base.to_string()
    }
}

const APPLIED_ATTR: &str = "data-drag-guard-applied";

/// Keeps the listeners installed by [`setup_tooltip_interaction_guards`] alive.
/// Dropping it removes them and re-enables map dragging if a tooltip left it off.
pub struct TooltipGuard {
    map: LeafletMap,
    _listeners: Vec<EventListener>,
}

impl Drop for TooltipGuard {
    fn drop(&mut self) {
        if self.map.dragging_enabled() == Some(false) {
            self.map.set_dragging_enabled(true);
        }
    }
}

/// Stops pointer, mouse and touch interaction on a tooltip from dragging the map.
///
/// Idempotent per element: returns `None` if the element is already guarded.
/// Otherwise, the caller must keep the returned guard until the tooltip goes away.
pub fn setup_tooltip_interaction_guards(
    tooltip: &HtmlElement,
    map: &LeafletMap,
) -> Option<TooltipGuard> {
    if tooltip.get_attribute(APPLIED_ATTR).as_deref() == Some("true") {
        return None;
    }
    let _ = tooltip.set_attribute(APPLIED_ATTR, "true");

    leaflet::disable_click_propagation(tooltip);
    leaflet::disable_scroll_propagation(tooltip);

    let disable_drag = {
        let map = map.clone();
        move |event: &Event| {
            leaflet::stop_propagation(event.as_ref());
            if map.dragging_enabled() == Some(true) {
                map.set_dragging_enabled(false);
            }
        }
    };
    let enable_drag = {
        let map = map.clone();
        move |_: &Event| {
            if map.dragging_enabled() == Some(false) {
                map.set_dragging_enabled(true);
            }
        }
    };

    let target: &EventTarget = tooltip.as_ref();
    let mut listeners = Vec::new();

    for name in ["pointerdown", "mousedown"] {
        listeners.push(EventListener::new(target, name, disable_drag.clone()));
    }
    // Not passive, matching `{ passive: false }` in the original.
    listeners.push(EventListener::new_with_options(
        target,
        "touchstart",
        EventListenerOptions::enable_prevent_default(),
        disable_drag,
    ));

    for name in [
        "pointerup",
        "mouseup",
        "touchend",
        "pointercancel",
        "pointerleave",
        "mouseleave",
    ] {
        listeners.push(EventListener::new(target, name, enable_drag.clone()));
    }
    if let Some(window) = web_sys::window() {
        listeners.push(EventListener::new(&window, "pointerup", enable_drag));
    }

    Some(TooltipGuard {
        map: map.clone(),
        _listeners: listeners,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::LegRoute;

    fn leg(mode: &str, color: Option<&str>) -> Leg {
        Leg {
            mode: mode.into(),
            route: Some(LegRoute {
                color: color.map(Into::into),
                ..LegRoute::default()
            }),
            ..Leg::default()
        }
    }

    #[test]
    fn route_color_wins() {
        assert_eq!(leg_color(&leg("TRAM", Some("FF0000")), 3), "#FF0000");
    }

    #[test]
    fn mode_color_is_darkened_per_route_index() {
        assert_eq!(leg_color(&leg("TRAM", None), 0), "#00985F");
        assert_eq!(leg_color(&leg("TRAM", None), 1), "#0aa269");
    }

    #[test]
    fn unknown_mode_falls_back_to_grey() {
        assert_eq!(leg_color(&leg("CABLE_CAR", Some("")), 0), "#666666");
    }
}
