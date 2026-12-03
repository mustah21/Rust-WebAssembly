//! Stop markers for the drawn routes, with popups listing the routes serving each
//! stop and permanent name tooltips at the start, transfers and end of each trip.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use yew::prelude::*;

use crate::constants::is_leg_included_by_selected_modes;
use crate::leaflet::{LeafletMap, StopMarker};
use crate::types::{Leg, RawStop, Route, Stop};
use crate::utils::map_helpers::{
    escape_html, get_extended_stops, get_intermediate_stops, get_route_display_label, get_stop_key,
    normalize_stop,
};
use crate::utils::map_markers::{leg_color, setup_tooltip_interaction_guards, TooltipGuard};

/// Route labels serving each stop, keyed by stop key, sorted.
type StopLabels = HashMap<String, BTreeSet<String>>;
type Guards = Rc<RefCell<Vec<TooltipGuard>>>;

#[derive(Clone, Copy, PartialEq)]
pub struct StopOptions {
    pub show_extended: bool,
    pub show_each: bool,
    pub show_all: bool,
}

/// With "all stops for selected transports", every result is used, not just selected ones.
fn route_indices(routes: &[Route], selected: &[usize], show_all: bool) -> Vec<usize> {
    if show_all {
        (0..routes.len()).collect()
    } else {
        selected.to_vec()
    }
}

/// Legs of unselected transport modes are skipped in "all stops" mode.
fn is_leg_skipped(leg: &Leg, opts: StopOptions, modes: &[String]) -> bool {
    opts.show_all && !is_leg_included_by_selected_modes(&leg.mode, modes)
}

/// First pass: which routes serve each stop.
fn collect_stop_labels(
    routes: &[Route],
    indices: &[usize],
    opts: StopOptions,
    modes: &[String],
) -> StopLabels {
    let mut labels = StopLabels::new();
    for route in indices.iter().filter_map(|&i| routes.get(i)) {
        for leg in &route.legs {
            if is_leg_skipped(leg, opts, modes) {
                continue;
            }
            let Some(label) = get_route_display_label(leg) else {
                continue;
            };
            let stops = leg
                .from
                .iter()
                .chain(get_intermediate_stops(leg))
                .chain(leg.to.iter());
            for stop in stops.filter_map(normalize_stop) {
                labels
                    .entry(get_stop_key(&stop))
                    .or_default()
                    .insert(label.clone());
            }
        }
    }
    labels
}

fn popup_html(stop: &Stop, labels: Option<&BTreeSet<String>>) -> String {
    let code = if stop.code.is_empty() {
        String::new()
    } else {
        format!("<br>Code: {}", escape_html(&stop.code))
    };
    let routes = match labels.filter(|l| !l.is_empty()) {
        Some(labels) => labels
            .iter()
            .map(|label| escape_html(label))
            .collect::<Vec<_>>()
            .join("<br>"),
        None => "Not available".to_string(),
    };
    format!(
        "<strong>{}</strong>{code}<br><strong>Routes at this stop:</strong><br>{routes}",
        escape_html(&stop.name)
    )
}

/// Second pass: one marker per distinct stop.
struct Builder<'a> {
    map: &'a LeafletMap,
    labels: &'a StopLabels,
    markers: HashMap<String, StopMarker>,
    sticky: HashSet<String>,
    guards: Guards,
}

impl Builder<'_> {
    fn add_stop(
        &mut self,
        stop: Option<&RawStop>,
        is_endpoint: bool,
        sticky_label: bool,
        color: &str,
    ) {
        let Some(stop) = stop.and_then(normalize_stop) else {
            return;
        };
        let key = get_stop_key(&stop);
        let radius = if is_endpoint { 14.0 } else { 10.0 };

        match self.markers.get(&key) {
            Some(marker) => marker.raise_radius(radius),
            None => {
                let popup = popup_html(&stop, self.labels.get(&key));
                let marker = StopMarker::new(stop.lat, stop.lon, radius, color, &popup);
                self.map.add(&marker.layer);
                self.markers.insert(key.clone(), marker);
            }
        }

        if sticky_label && !stop.name.is_empty() && !self.sticky.contains(&key) {
            let (map, guards) = (self.map.clone(), self.guards.clone());
            if let Some(marker) = self.markers.get_mut(&key) {
                marker.bind_sticky_tooltip(&escape_html(&stop.name), move |element| {
                    if let Some(guard) =
                        element.and_then(|el| setup_tooltip_interaction_guards(&el, &map))
                    {
                        guards.borrow_mut().push(guard);
                    }
                });
            }
            self.sticky.insert(key);
        }
    }
}

fn draw_stop_markers(
    map: &LeafletMap,
    routes: &[Route],
    selected: &[usize],
    opts: StopOptions,
    modes: &[String],
    guards: &Guards,
) -> Vec<StopMarker> {
    let indices = route_indices(routes, selected, opts.show_all);
    let labels = collect_stop_labels(routes, &indices, opts, modes);
    let mut builder = Builder {
        map,
        labels: &labels,
        markers: HashMap::new(),
        sticky: HashSet::new(),
        guards: guards.clone(),
    };

    for &index in &indices {
        let Some(route) = routes.get(index) else {
            continue;
        };
        for (leg_index, leg) in route.legs.iter().enumerate() {
            if is_leg_skipped(leg, opts, modes) {
                continue;
            }
            let color = leg_color(leg, index);

            builder.add_stop(leg.from.as_ref(), true, leg_index == 0, &color);
            if opts.show_each {
                for stop in get_intermediate_stops(leg) {
                    builder.add_stop(Some(stop), false, false, &color);
                }
            }
            if opts.show_extended {
                for stop in get_extended_stops(leg) {
                    builder.add_stop(Some(stop), false, false, &color);
                }
            }
            // The end of the trip and every transfer stop get a name label, which
            // covers all legs: each one is either the last or followed by another.
            builder.add_stop(leg.to.as_ref(), true, true, &color);
        }
    }
    builder.markers.into_values().collect()
}

#[hook]
pub fn use_route_stop_markers(
    map: &Option<LeafletMap>,
    routes: &[Route],
    selected_route_indices: &[usize],
    opts: StopOptions,
    transport_modes: &[String],
) {
    use_effect_with(
        (
            map.clone(),
            routes.to_vec(),
            selected_route_indices.to_vec(),
            opts,
            transport_modes.to_vec(),
        ),
        |(map, routes, selected, opts, modes)| {
            let opts = *opts;
            let guards: Guards = Rc::new(RefCell::new(Vec::new()));
            let markers = map
                .as_ref()
                .map(|map| draw_stop_markers(map, routes, selected, opts, modes, &guards))
                .unwrap_or_default();

            let map = map.clone();
            move || {
                if let Some(map) = map {
                    for marker in &markers {
                        map.remove_layer(&marker.layer);
                    }
                }
                drop(markers);
                drop(guards);
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::LegRoute;

    fn stop(lat: f64, name: &str, code: &str) -> RawStop {
        RawStop {
            lat: Some(lat),
            lon: Some(24.9),
            name: Some(name.into()),
            code: Some(code.into()),
            stop: None,
        }
    }

    fn leg(mode: &str, short: &str, from: RawStop, to: RawStop) -> Leg {
        Leg {
            mode: mode.into(),
            route: Some(LegRoute {
                short_name: Some(short.into()),
                ..LegRoute::default()
            }),
            from: Some(from),
            to: Some(to),
            ..Leg::default()
        }
    }

    fn route(legs: Vec<Leg>) -> Route {
        Route {
            start_time: 0.0,
            end_time: 0.0,
            duration: 0.0,
            walk_distance: 0.0,
            legs,
        }
    }

    const OPTS: StopOptions = StopOptions {
        show_extended: false,
        show_each: false,
        show_all: false,
    };

    #[test]
    fn labels_are_collected_per_stop_and_sorted() {
        let a = stop(60.1, "A", "A1");
        let b = stop(60.2, "B", "B1");
        let routes = vec![
            route(vec![leg("BUS", "55", a.clone(), b.clone())]),
            route(vec![leg("TRAM", "4", a, b)]),
        ];
        let labels = collect_stop_labels(&routes, &[0, 1], OPTS, &[]);
        let at_a: Vec<_> = labels["code:A1"].iter().cloned().collect();
        assert_eq!(at_a, vec!["4", "55"]);
        assert_eq!(labels.len(), 2);
    }

    #[test]
    fn all_stops_mode_skips_unselected_modes() {
        let routes = vec![route(vec![
            leg("BUS", "55", stop(60.1, "A", "A1"), stop(60.2, "B", "B1")),
            leg("TRAM", "4", stop(60.3, "C", "C1"), stop(60.4, "D", "D1")),
        ])];
        let opts = StopOptions {
            show_all: true,
            ..OPTS
        };
        let labels = collect_stop_labels(&routes, &[0], opts, &["TRAM".to_string()]);
        assert!(labels.contains_key("code:C1") && !labels.contains_key("code:A1"));
    }

    #[test]
    fn route_indices_follow_the_all_stops_setting() {
        let routes = vec![route(vec![]), route(vec![]), route(vec![])];
        assert_eq!(route_indices(&routes, &[1], false), vec![1]);
        assert_eq!(route_indices(&routes, &[1], true), vec![0, 1, 2]);
    }

    #[test]
    fn popup_escapes_and_lists_routes() {
        let s = normalize_stop(&stop(60.1, "<Kamppi>", "H1")).unwrap();
        let labels: BTreeSet<String> = ["55 - A".to_string(), "4".to_string()].into();
        let html = popup_html(&s, Some(&labels));
        assert!(html.starts_with("<strong>&lt;Kamppi&gt;</strong><br>Code: H1"));
        assert!(html.ends_with("<br><strong>Routes at this stop:</strong><br>4<br>55 - A"));
        assert!(popup_html(&s, None).ends_with("<br>Not available"));
    }
}
