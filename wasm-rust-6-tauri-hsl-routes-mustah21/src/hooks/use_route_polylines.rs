//! Draws the selected routes as colored polylines with directional arrowheads.
//! Clicking a line toggles that route's selection.

use yew::prelude::*;

use crate::leaflet::{self, ClickLayer, Layer, LeafletMap, RouteLineOptions};
use crate::types::Route;
use crate::utils::map_helpers::{calculate_bearing, decode_polyline};
use crate::utils::map_markers::leg_color;

const ARROW_SIZE: u32 = 18;
const ARROW_ANCHOR: u32 = 9;

fn arrow_html(bearing: f64, color: &str) -> String {
    format!(
        r#"<svg class="route-arrow" style="transform:rotate({}deg);" viewBox="0 0 10 14" xmlns="http://www.w3.org/2000/svg"><polyline points="2,1 8,7 2,13" fill="none" stroke="{}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
        bearing - 90.0,
        color
    )
}

#[hook]
pub fn use_route_polylines(
    map: &Option<LeafletMap>,
    routes: &[Route],
    selected_route_indices: &[usize],
    on_route_click: &Callback<usize>,
) {
    use_effect_with(
        (
            map.clone(),
            routes.to_vec(),
            selected_route_indices.to_vec(),
            on_route_click.clone(),
        ),
        |(map, routes, selected, on_route_click)| {
            let mut polylines: Vec<ClickLayer> = Vec::new();
            let mut arrowheads: Vec<Layer> = Vec::new();

            if let Some(map) = map {
                for &index in selected {
                    let Some(route) = routes.get(index) else {
                        continue;
                    };

                    for leg in &route.legs {
                        let Some(encoded) = leg
                            .leg_geometry
                            .as_ref()
                            .and_then(|g| g.points.as_deref())
                            .filter(|p| !p.is_empty())
                        else {
                            continue;
                        };

                        let lat_lngs = decode_polyline(encoded);
                        let color = leg_color(leg, index);

                        let on_click = {
                            let cb = on_route_click.clone();
                            move || cb.emit(index)
                        };
                        let line = leaflet::clickable_polyline(
                            &lat_lngs,
                            &RouteLineOptions {
                                color: color.clone(),
                                weight: 5.0,
                                opacity: 0.7,
                                line_join: "round",
                                bubbling_mouse_events: false,
                            },
                            on_click,
                        );
                        map.add(&line.layer);
                        polylines.push(line);

                        // Directional arrowheads at regular intervals.
                        if lat_lngs.len() >= 2 {
                            let step = (lat_lngs.len() / 5).max(1);
                            for i in (step..lat_lngs.len() - 1).step_by(step) {
                                let bearing = calculate_bearing(&lat_lngs[i - 1], &lat_lngs[i]);
                                let marker = leaflet::div_icon_marker(
                                    lat_lngs[i].lat,
                                    lat_lngs[i].lng,
                                    "route-arrow-icon",
                                    &arrow_html(bearing, &color),
                                    ARROW_SIZE,
                                    ARROW_ANCHOR,
                                );
                                map.add(&marker);
                                arrowheads.push(marker);
                            }
                        }
                    }
                }
            }

            let map = map.clone();
            move || {
                if let Some(map) = map {
                    for line in &polylines {
                        map.remove_layer(&line.layer);
                    }
                    for arrow in &arrowheads {
                        map.remove_layer(arrow);
                    }
                }
            }
        },
    );
}
