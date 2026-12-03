//! Data shapes exchanged with the Tauri backend.

use serde::{Deserialize, Deserializer, Serialize};

/// Accepts a number, a numeric string, or null/missing (-> `None`), so one odd
/// coordinate can't make the whole route list fail to deserialize.
fn lenient_f64<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => s.trim().parse().ok(),
        _ => None,
    })
}

/// A resolved place: `{ lat, lon, name }`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Location {
    pub lat: f64,
    pub lon: f64,
    pub name: String,
}

#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
pub struct Coord {
    pub lat: f64,
    pub lon: f64,
}

/// One route's geometry as returned for the "all lines" overlay.
#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct RoutePath {
    #[serde(default)]
    pub shape_paths: Vec<Vec<Coord>>,
}

/// Result of `get_dataset_stats`.
#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct BuildInfo {
    pub stops: u64,
    pub routes: u64,
    pub shapes: u64,
    pub stop_routes: u64,
}

#[derive(Clone, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Route {
    /// Epoch milliseconds.
    pub start_time: f64,
    pub end_time: f64,
    /// Seconds.
    pub duration: f64,
    pub walk_distance: f64,
    pub legs: Vec<Leg>,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
pub struct LegGeometry {
    /// Google-encoded polyline.
    pub points: Option<String>,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Leg {
    pub mode: String,
    /// Epoch milliseconds.
    pub start_time: Option<f64>,
    pub end_time: Option<f64>,
    pub route: Option<LegRoute>,
    pub from: Option<RawStop>,
    pub to: Option<RawStop>,
    pub leg_geometry: Option<LegGeometry>,
    pub dataset_intermediate_stops: Option<Vec<RawStop>>,
    pub dataset_extended_stops: Option<Vec<RawStop>>,
    pub intermediate_stops: Option<Vec<RawStop>>,
    pub intermediate_places: Option<Vec<RawStop>>,
    pub stops: Option<Vec<RawStop>>,
}

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LegRoute {
    pub short_name: Option<String>,
    pub long_name: Option<String>,
    /// Hex without the leading `#`.
    pub color: Option<String>,
}

/// A stop as it arrives: fields may sit at the top level or under a nested `stop`.
#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawStop {
    #[serde(deserialize_with = "lenient_f64")]
    pub lat: Option<f64>,
    #[serde(deserialize_with = "lenient_f64")]
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub code: Option<String>,
    pub stop: Option<Box<RawStop>>,
}

/// A stop after `normalize_stop`: valid coordinates, no missing fields.
#[derive(Clone, PartialEq, Debug)]
pub struct Stop {
    pub lat: f64,
    pub lon: f64,
    pub name: String,
    pub code: String,
}
