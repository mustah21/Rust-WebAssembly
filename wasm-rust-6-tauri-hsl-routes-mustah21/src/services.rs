//! Backend access: the local REST API (`/api/...`) and the `fetch_with_proxy`
//! Tauri command. Port of `hslService.js`.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};

use gloo_net::http::Request;
use gloo_timers::future::TimeoutFuture;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::json;

use crate::config::{hsl_api_key, ROUTING_API_URL};
use crate::constants::{is_leg_included_by_selected_modes, mode_to_gtfs_type};
use crate::leaflet::LatLng;
use crate::tauri::invoke_tauri;
use crate::types::{Location, RawStop, Route, RoutePath};
use crate::utils::map_helpers::decode_polyline;

const SELECTED_LOCATION_LABEL: &str = "Selected Location";

/// Stops farther than this from the drawn line are not on the route.
const MAX_STOP_DISTANCE_METERS: f64 = 120.0;
/// Stops this close to a leg's start/end are the boarding/alighting stops themselves.
const ENDPOINT_STOP_DISTANCE_METERS: f64 = 35.0;

thread_local! {
    static API_READY: Cell<bool> = const { Cell::new(false) };
}

/// Polls `/api/health` until the local server answers (gives up after about 10 s),
/// so no API call fires before the backend is up.
async fn wait_for_api() {
    if API_READY.with(Cell::get) {
        return;
    }
    for _ in 0..20 {
        if matches!(Request::get("/api/health").send().await, Ok(r) if r.ok()) {
            API_READY.with(|ready| ready.set(true));
            return;
        }
        TimeoutFuture::new(500).await;
    }
}

/// GET `path` and parse the JSON body. `Ok(None)` for a non-2xx status.
async fn get_json<T: DeserializeOwned>(
    path: &str,
    query: &[(&str, &str)],
) -> Result<Option<T>, String> {
    wait_for_api().await;
    let response = Request::get(path)
        .query(query.iter().copied())
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.ok() {
        return Ok(None);
    }
    response
        .json::<T>()
        .await
        .map(Some)
        .map_err(|e| e.to_string())
}

/// Address text -> location (`None` when nothing matches).
pub async fn forward_geocode(query: &str) -> Result<Option<Location>, String> {
    if query.trim().is_empty() {
        return Ok(None);
    }
    get_json("/api/geocode/forward", &[("query", query)]).await
}

/// Coordinates -> nearest address, or "Selected Location" when unavailable.
pub async fn reverse_geocode(lat: f64, lon: f64) -> Result<String, String> {
    if !lat.is_finite() || !lon.is_finite() {
        return Ok(SELECTED_LOCATION_LABEL.to_string());
    }
    let found: Option<String> = get_json(
        "/api/geocode/reverse",
        &[("lat", &lat.to_string()), ("lng", &lon.to_string())],
    )
    .await?;
    Ok(found.unwrap_or_else(|| SELECTED_LOCATION_LABEL.to_string()))
}

/// All route geometries for one transport mode. Unknown modes and failures give an empty list.
pub async fn fetch_all_route_paths_for_mode(mode: &str) -> Result<Vec<RoutePath>, String> {
    let Some(mode_type) = mode_to_gtfs_type(mode) else {
        return Ok(Vec::new());
    };
    match get_json::<Vec<RoutePath>>(
        "/api/routes/all-paths",
        &[("modeType", &mode_type.to_string())],
    )
    .await
    {
        Ok(paths) => Ok(paths.unwrap_or_default()),
        Err(err) => {
            web_sys::console::error_1(
                &format!("Failed to fetch all route paths for mode {mode}: {err}").into(),
            );
            Ok(Vec::new())
        }
    }
}

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

/// Straight-line distance in meters (haversine formula).
fn haversine_meters(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    const EARTH_RADIUS_METERS: f64 = 6_371_000.0;
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_METERS * a.sqrt().atan2((1.0 - a).sqrt())
}

/// Index and distance of the polyline point closest to `point`. The first minimum wins.
fn nearest_point(point: (f64, f64), polyline: &[LatLng]) -> Option<(usize, f64)> {
    let mut best: Option<(usize, f64)> = None;
    for (index, p) in polyline.iter().enumerate() {
        let distance = haversine_meters(point.0, point.1, p.lat, p.lng);
        if best.is_none_or(|(_, d)| distance < d) {
            best = Some((index, distance));
        }
    }
    best
}

fn is_near(stop: (f64, f64), point: Option<(f64, f64)>, max_meters: f64) -> bool {
    point.is_some_and(|(lat, lon)| haversine_meters(stop.0, stop.1, lat, lon) < max_meters)
}

fn stop_key(point: (f64, f64)) -> String {
    format!("{:.6}:{:.6}", point.0, point.1)
}

fn to_raw_stop(point: (f64, f64)) -> RawStop {
    RawStop {
        lat: Some(point.0),
        lon: Some(point.1),
        name: Some(String::new()),
        code: Some(String::new()),
        stop: None,
    }
}

struct Candidate {
    /// Index of the nearest polyline point.
    index: usize,
    point: (f64, f64),
}

/// The candidate just before (`before == true`) or after the given polyline index,
/// measured in the direction of travel.
fn adjacent(
    candidates: &[Candidate],
    index: usize,
    forward: bool,
    before: bool,
) -> Option<&Candidate> {
    if before == forward {
        candidates.iter().rev().find(|c| c.index < index)
    } else {
        candidates.iter().find(|c| c.index > index)
    }
}

/// Stops strictly between a leg's endpoints, and the stop just before and after it,
/// taken from the route's full stop list. `None` when the endpoints can't be placed
/// on the line.
fn compute_leg_stops(
    route_stops: &[(f64, f64)],
    decoded: &[LatLng],
    from: Option<(f64, f64)>,
    to: Option<(f64, f64)>,
) -> Option<(Vec<RawStop>, Vec<RawStop>)> {
    let (from_index, _) = nearest_point(from?, decoded)?;
    let (to_index, _) = nearest_point(to?, decoded)?;

    let forward = from_index <= to_index;
    let (segment_start, segment_end) = if forward {
        (from_index, to_index)
    } else {
        (to_index, from_index)
    };

    let mut seen = HashSet::new();
    let mut candidates = Vec::new();
    for &stop in route_stops {
        let Some((index, distance)) = nearest_point(stop, decoded) else {
            continue;
        };
        if distance > MAX_STOP_DISTANCE_METERS
            || is_near(stop, from, ENDPOINT_STOP_DISTANCE_METERS)
            || is_near(stop, to, ENDPOINT_STOP_DISTANCE_METERS)
            || !seen.insert(stop_key(stop))
        {
            continue;
        }
        candidates.push(Candidate { index, point: stop });
    }
    candidates.sort_by_key(|c| c.index);

    let intermediate = candidates
        .iter()
        .filter(|c| c.index > segment_start && c.index < segment_end)
        .map(|c| to_raw_stop(c.point))
        .collect();

    let before = adjacent(&candidates, from_index, forward, true);
    let after = adjacent(&candidates, to_index, forward, false);
    let mut extended = Vec::new();
    if let Some(b) = before {
        extended.push(to_raw_stop(b.point));
    }
    if let Some(a) = after {
        if before.is_none_or(|b| stop_key(b.point) != stop_key(a.point)) {
            extended.push(to_raw_stop(a.point));
        }
    }
    Some((intermediate, extended))
}

fn point_of(stop: &RawStop) -> Option<(f64, f64)> {
    let (lat, lon) = (stop.lat?, stop.lon?);
    (lat.is_finite() && lon.is_finite()).then_some((lat, lon))
}

// ---------------------------------------------------------------------------
// Route search
// ---------------------------------------------------------------------------

/// Stops of a route (by short name) from the local dataset, cached per search.
async fn fetch_stops_for_short_name(
    short_name: &str,
    cache: &mut HashMap<String, Vec<(f64, f64)>>,
) -> Vec<(f64, f64)> {
    if let Some(stops) = cache.get(short_name) {
        return stops.clone();
    }
    let stops =
        match get_json::<Vec<RawStop>>("/api/routes/stops", &[("shortName", short_name)]).await {
            Ok(found) => found
                .unwrap_or_default()
                .iter()
                .filter_map(point_of)
                .collect(),
            Err(err) => {
                web_sys::console::error_1(
                    &format!("Failed to fetch local route stops: {short_name} {err}").into(),
                );
                Vec::new()
            }
        };
    cache.insert(short_name.to_string(), stops.clone());
    stops
}

/// Adds intermediate and extended stops from the local dataset to every transit leg.
async fn enrich_with_local_stops(routes: &mut [Route]) {
    let mut cache = HashMap::new();

    for route in routes.iter_mut() {
        for leg in &mut route.legs {
            leg.dataset_intermediate_stops = Some(Vec::new());
            leg.dataset_extended_stops = Some(Vec::new());

            if leg.mode == "WALK" {
                continue;
            }
            let Some(points) = leg
                .leg_geometry
                .as_ref()
                .and_then(|g| g.points.clone())
                .filter(|p| !p.is_empty())
            else {
                continue;
            };
            let Some(short_name) = leg
                .route
                .as_ref()
                .and_then(|r| r.short_name.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
            else {
                continue;
            };

            let route_stops = fetch_stops_for_short_name(&short_name, &mut cache).await;
            if route_stops.is_empty() {
                continue;
            }
            let decoded = decode_polyline(&points);
            let from = leg.from.as_ref().and_then(point_of);
            let to = leg.to.as_ref().and_then(point_of);

            if let Some((intermediate, extended)) =
                compute_leg_stops(&route_stops, &decoded, from, to)
            {
                leg.dataset_intermediate_stops = Some(intermediate);
                leg.dataset_extended_stops = Some(extended);
            }
        }
    }
}

/// Routing-API mode for a selectable mode id.
fn plan_mode(id: &str) -> Option<&'static str> {
    match id {
        "REGIONAL_BUS" | "EXPRESS_BUS" | "LOCAL_BUS" | "COACH" => Some("BUS"),
        "TRAM" | "TRAM_SERVICE" => Some("TRAM"),
        "SUBURBAN_RAIL" => Some("RAIL"),
        "SUBWAY" => Some("SUBWAY"),
        "FERRY" => Some("FERRY"),
        "WALK" => Some("WALK"),
        _ => None,
    }
}

fn build_plan_transport_modes(selected: &[String]) -> Option<Vec<serde_json::Value>> {
    let mut modes: Vec<&str> = Vec::new();
    for mode in selected.iter().filter_map(|s| plan_mode(s)) {
        if !modes.contains(&mode) {
            modes.push(mode);
        }
    }
    (!modes.is_empty()).then(|| {
        modes
            .into_iter()
            .map(|mode| json!({ "mode": mode }))
            .collect()
    })
}

/// Keeps itineraries that only use the selected modes. Without walking selected, walking
/// legs are stripped and the trip's times and duration are recomputed from what remains.
fn filter_by_selected_modes(routes: Vec<Route>, selected: &[String]) -> Vec<Route> {
    if selected.is_empty() {
        return routes;
    }
    let include_walk = selected.iter().any(|m| m == "WALK");
    let distinct = selected.iter().collect::<HashSet<_>>().len();
    let walk_only = include_walk && distinct == 1;

    routes
        .into_iter()
        .filter_map(|route| {
            if route.legs.is_empty() {
                return None;
            }
            if walk_only {
                return route.legs.iter().all(|l| l.mode == "WALK").then_some(route);
            }
            let disallowed_transit = route
                .legs
                .iter()
                .any(|l| l.mode != "WALK" && !is_leg_included_by_selected_modes(&l.mode, selected));
            if disallowed_transit {
                return None;
            }
            if include_walk {
                return Some(route);
            }

            let transit_legs: Vec<_> = route
                .legs
                .iter()
                .filter(|l| l.mode != "WALK")
                .cloned()
                .collect();
            let first = transit_legs.first()?;
            let last = transit_legs.last()?;
            let start_time = first.start_time.unwrap_or(route.start_time);
            let end_time = last.end_time.unwrap_or(route.end_time);
            let duration = if start_time.is_finite() && end_time.is_finite() {
                ((end_time - start_time) / 1000.0).round().max(0.0)
            } else {
                route.duration
            };
            Some(Route {
                legs: transit_legs,
                walk_distance: 0.0,
                start_time,
                end_time,
                duration,
            })
        })
        .collect()
}

const PLAN_QUERY: &str = r"
  query plan(
    $fromPlace: String!
    $toPlace: String!
    $date: String
    $time: String
    $arriveBy: Boolean
    $transportModes: [TransportMode]
  ) {
    plan(
      fromPlace: $fromPlace
      toPlace: $toPlace
      walkSpeed: 1.3
      wheelchair: false
      date: $date
      time: $time
      arriveBy: $arriveBy
      transportModes: $transportModes
    ) {
      itineraries {
        startTime
        endTime
        duration
        walkDistance
        legs {
          mode
          startTime
          endTime
          route {
            shortName
            longName
            color
          }
          from {
            name
            lat
            lon
            stop {
              code
            }
          }
          to {
            name
            lat
            lon
            stop {
              code
            }
          }
          legGeometry {
            points
          }
          intermediateStops {
            name
            lat
            lon
            code
          }
        }
      }
    }
  }
";

#[derive(Serialize)]
struct ProxyRequest<'a> {
    url: &'a str,
    method: &'static str,
    headers: HashMap<&'static str, &'static str>,
    body: Option<String>,
}

#[derive(Serialize)]
struct ProxyArgs<'a> {
    request: ProxyRequest<'a>,
}

#[derive(Deserialize)]
struct ProxyResponse {
    status: u16,
    body: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct GraphQlResponse {
    data: Option<PlanData>,
    errors: Option<Vec<GraphQlError>>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct PlanData {
    plan: Option<Plan>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Plan {
    itineraries: Option<Vec<Route>>,
}

#[derive(Deserialize)]
struct GraphQlError {
    message: Option<String>,
}

/// Search parameters for [`fetch_routes`].
pub struct RouteQuery<'a> {
    pub from_lat: f64,
    pub from_lon: f64,
    pub to_lat: f64,
    pub to_lon: f64,
    pub transport_modes: &'a [String],
    /// `datetime-local` value (`YYYY-MM-DDTHH:mm`) in local time; empty = now.
    pub departure_time: &'a str,
    pub arrive_by: bool,
}

/// Plans multimodal routes, adds local stop data, and filters by the selected modes.
pub async fn fetch_routes(query: &RouteQuery<'_>) -> Result<Vec<Route>, String> {
    let key = hsl_api_key();
    if key.is_empty() {
        return Err("Route search unavailable: HSL API key is not configured.".to_string());
    }

    let mut variables = json!({
        "fromPlace": format!("{},{}", query.from_lat, query.from_lon),
        "toPlace": format!("{},{}", query.to_lat, query.to_lon),
        "arriveBy": query.arrive_by,
    });
    if let Some((date, time)) = query.departure_time.split_once('T') {
        if let Some(hh_mm) = time.get(..5) {
            variables["date"] = json!(date);
            variables["time"] = json!(format!("{hh_mm}:00"));
        }
    }
    if let Some(modes) = build_plan_transport_modes(query.transport_modes) {
        variables["transportModes"] = json!(modes);
    }
    let request_body = json!({ "query": PLAN_QUERY, "variables": variables });

    let url = format!("{ROUTING_API_URL}?digitransit-subscription-key={key}");
    let args = ProxyArgs {
        request: ProxyRequest {
            url: &url,
            method: "POST",
            headers: HashMap::from([("Content-Type", "application/json")]),
            body: Some(request_body.to_string()),
        },
    };
    let response: ProxyResponse = invoke_tauri("fetch_with_proxy", args)
        .await
        .map_err(|e| format!("Proxy Error: {e}"))?;
    if !(200..300).contains(&response.status) {
        return Err(format!("Proxy Error: HTTP Error: {}", response.status));
    }

    let result: GraphQlResponse =
        serde_json::from_str(&response.body).map_err(|e| e.to_string())?;
    if let Some(errors) = &result.errors {
        let message = errors
            .first()
            .and_then(|e| e.message.as_deref())
            .unwrap_or("Unknown error");
        return Err(format!("GraphQL Error: {message}"));
    }

    let mut itineraries = result
        .data
        .and_then(|d| d.plan)
        .and_then(|p| p.itineraries)
        .unwrap_or_default();
    enrich_with_local_stops(&mut itineraries).await;
    Ok(filter_by_selected_modes(itineraries, query.transport_modes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Leg;

    /// Points every 0.01 degrees of longitude along 60 N (about 550 m apart).
    fn line() -> Vec<LatLng> {
        (0..6)
            .map(|i| LatLng {
                lat: 60.0,
                lng: 24.0 + f64::from(i) * 0.01,
            })
            .collect()
    }

    fn stops() -> Vec<(f64, f64)> {
        [0, 1, 2, 3, 4, 5]
            .iter()
            .map(|i| (60.0, 24.0 + f64::from(*i) * 0.01))
            .collect()
    }

    #[test]
    fn haversine_matches_known_distance() {
        // One degree of latitude is about 111.2 km.
        let d = haversine_meters(60.0, 24.0, 61.0, 24.0);
        assert!((d - 111_195.0).abs() < 100.0);
        assert!(haversine_meters(60.0, 24.0, 60.0, 24.0).abs() < 1e-6);
    }

    #[test]
    fn forward_leg_gets_intermediate_and_extended_stops() {
        let (intermediate, extended) =
            compute_leg_stops(&stops(), &line(), Some((60.0, 24.01)), Some((60.0, 24.04))).unwrap();
        assert_eq!(intermediate.len(), 2);
        assert_eq!(extended.len(), 2);
        assert_eq!(extended[0].lon, Some(24.0));
        assert_eq!(extended[1].lon, Some(24.05));
    }

    #[test]
    fn reversed_leg_swaps_extended_order() {
        let (intermediate, extended) =
            compute_leg_stops(&stops(), &line(), Some((60.0, 24.04)), Some((60.0, 24.01))).unwrap();
        assert_eq!(intermediate.len(), 2);
        assert_eq!(extended[0].lon, Some(24.05));
        assert_eq!(extended[1].lon, Some(24.0));
    }

    #[test]
    fn missing_endpoint_yields_nothing() {
        assert!(compute_leg_stops(&stops(), &line(), None, Some((60.0, 24.04))).is_none());
        assert!(compute_leg_stops(&stops(), &[], Some((60.0, 24.0)), Some((60.0, 24.0))).is_none());
    }

    #[test]
    fn plan_modes_are_mapped_and_deduplicated() {
        let selected: Vec<String> = ["REGIONAL_BUS", "LOCAL_BUS", "TRAM", "NOPE"]
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        let modes = build_plan_transport_modes(&selected).unwrap();
        assert_eq!(modes, vec![json!({"mode": "BUS"}), json!({"mode": "TRAM"})]);
        assert!(build_plan_transport_modes(&[]).is_none());
    }

    fn route_with(legs: Vec<Leg>) -> Route {
        Route {
            start_time: 0.0,
            end_time: 3_600_000.0,
            duration: 3600.0,
            walk_distance: 500.0,
            legs,
        }
    }

    fn leg(mode: &str, start: f64, end: f64) -> Leg {
        Leg {
            mode: mode.to_string(),
            start_time: Some(start),
            end_time: Some(end),
            ..Leg::default()
        }
    }

    #[test]
    fn walking_is_stripped_when_not_selected() {
        let route = route_with(vec![
            leg("WALK", 0.0, 600_000.0),
            leg("BUS", 600_000.0, 1_800_000.0),
            leg("WALK", 1_800_000.0, 3_600_000.0),
        ]);
        let selected = vec!["REGIONAL_BUS".to_string()];
        let filtered = filter_by_selected_modes(vec![route], &selected);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].legs.len(), 1);
        assert!(filtered[0].walk_distance.abs() < f64::EPSILON);
        assert!((filtered[0].duration - 1200.0).abs() < f64::EPSILON);
    }

    #[test]
    fn walk_only_drops_transit_routes() {
        let transit = route_with(vec![leg("BUS", 0.0, 1.0)]);
        let walk = route_with(vec![leg("WALK", 0.0, 1.0)]);
        let selected = vec!["WALK".to_string()];
        assert_eq!(
            filter_by_selected_modes(vec![transit, walk], &selected).len(),
            1
        );
    }

    #[test]
    fn disallowed_transit_mode_drops_route() {
        let route = route_with(vec![leg("TRAM", 0.0, 1.0)]);
        let selected = vec!["REGIONAL_BUS".to_string(), "WALK".to_string()];
        assert!(filter_by_selected_modes(vec![route], &selected).is_empty());
    }
}
