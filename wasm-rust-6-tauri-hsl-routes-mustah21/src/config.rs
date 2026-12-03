//! Build-time configuration for the HSL Routes app.
//!
//! The Yew frontend always runs inside Tauri, so the API key, geocoding URL and
//! routing URL from the React config are no longer needed: the Rust backend
//! owns all of those. Optional overrides are read at compile time via `option_env!`.

/// The application always runs in the Tauri desktop environment.
pub const IS_TAURI: bool = true;

/// Map tile base URL, served by the local Tauri tile proxy.
pub const MAP_BASE_URL: &str = "http://tile.localhost";

/// Tile source identifier (`"local"` in Tauri).
pub const TILE_SOURCE: &str = "local";
pub const ROUTING_API_URL: &str = "https://api.digitransit.fi/routing/v2/hsl/gtfs/v1";

/// Default map center latitude (Helsinki).
pub fn default_lat() -> f64 {
    option_env!("DEFAULT_LAT")
        .and_then(|v| v.parse().ok())
        .unwrap_or(60.1699)
}

pub fn default_lng() -> f64 {
    option_env!("DEFAULT_LNG")
        .and_then(|v| v.parse().ok())
        .unwrap_or(24.9384)
}

/// Default map zoom level.
pub fn default_zoom() -> u8 {
    option_env!("DEFAULT_ZOOM")
        .and_then(|v| v.parse().ok())
        .unwrap_or(12)
}

pub fn enable_tile_debug() -> bool {
    option_env!("ENABLE_TILE_DEBUG") == Some("true")
}

pub fn hsl_api_key() -> &'static str {
    option_env!("VITE_HSL_API_KEY").unwrap_or("")
}
