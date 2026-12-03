//! Dimmed "all lines" overlay for the selected transport modes.
//! Lines go into a low pane so route-specific lines draw on top.

use std::{cell::Cell, cell::RefCell, rc::Rc};

use yew::prelude::*;

use crate::constants::mode_color;
use crate::leaflet::{self, LatLng, Layer, LeafletMap, PolylineOptions};
use crate::services::fetch_all_route_paths_for_mode;

const PANE: &str = "all-lines-pane";

async fn fetch_and_draw(
    map: LeafletMap,
    modes: Vec<String>,
    lines: Rc<RefCell<Vec<Layer>>>,
    cancelled: Rc<Cell<bool>>,
) {
    for mode in modes {
        let color = mode_color(&mode).unwrap_or("#888888");
        let paths = match fetch_all_route_paths_for_mode(&mode).await {
            Ok(paths) => paths,
            Err(err) => {
                web_sys::console::error_1(
                    &format!("[use_all_transport_lines] Failed to render transport lines: {err}")
                        .into(),
                );
                return;
            }
        };
        if cancelled.get() {
            return;
        }

        for route_path in paths {
            for shape in route_path.shape_paths {
                if shape.len() < 2 {
                    continue;
                }
                let points: Vec<LatLng> = shape
                    .iter()
                    .map(|c| LatLng {
                        lat: c.lat,
                        lng: c.lon,
                    })
                    .collect();
                let line = leaflet::polyline(
                    &points,
                    &PolylineOptions {
                        color,
                        weight: 2.0,
                        opacity: 0.25,
                        line_join: "round",
                        interactive: false,
                        pane: PANE,
                    },
                );
                map.add(&line);
                lines.borrow_mut().push(line);
            }
        }
    }
}

#[hook]
pub fn use_all_transport_lines(
    map: &Option<LeafletMap>,
    modes_show_all_lines: &[String],
    is_ready: bool,
) {
    use_effect_with(
        (map.clone(), modes_show_all_lines.to_vec(), is_ready),
        |(map, modes, is_ready)| {
            let lines = Rc::new(RefCell::new(Vec::<Layer>::new()));
            let cancelled = Rc::new(Cell::new(false));

            let active_map = map.clone().filter(|_| *is_ready && !modes.is_empty());

            if let Some(map) = &active_map {
                map.ensure_pane(PANE, 350, true);
                wasm_bindgen_futures::spawn_local(fetch_and_draw(
                    map.clone(),
                    modes.clone(),
                    lines.clone(),
                    cancelled.clone(),
                ));
            }

            // Cleanup also covers React's "remove previous lines" step at effect start.
            move || {
                cancelled.set(true);
                if let Some(map) = active_map {
                    for line in lines.borrow_mut().drain(..) {
                        map.remove_layer(&line);
                    }
                }
            }
        },
    );
}
