//! Blue marker for the start, red for the end. The map view is left unchanged.

use yew::prelude::*;

use crate::leaflet::{self, CircleMarkerOptions, LeafletMap};
use crate::types::Location;

#[hook]
pub fn use_from_to_markers(
    map: &Option<LeafletMap>,
    from_loc: Option<Location>,
    to_loc: Option<Location>,
) {
    use_effect_with((map.clone(), from_loc, to_loc), |(map, from, to)| {
        let mut markers = Vec::new();

        if let Some(map) = map {
            for (loc, color) in [(from.as_ref(), "#007bff"), (to.as_ref(), "#dc3545")] {
                if let Some(loc) = loc {
                    let marker = leaflet::circle_marker(
                        loc.lat,
                        loc.lon,
                        &CircleMarkerOptions {
                            radius: 16.0,
                            fill_color: color,
                            color: "#fff",
                            weight: 2.0,
                            opacity: 1.0,
                            fill_opacity: 0.8,
                            bubbling_mouse_events: false,
                        },
                    );
                    map.add(&marker);
                    markers.push(marker);
                }
            }
        }

        let map = map.clone();
        move || {
            if let Some(map) = map {
                for marker in &markers {
                    map.remove_layer(marker);
                }
            }
        }
    });
}
