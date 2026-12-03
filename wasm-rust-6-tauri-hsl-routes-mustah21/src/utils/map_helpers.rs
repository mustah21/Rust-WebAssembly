//! Pure helpers for map work: polyline decoding, bearings, colors, stop data.

use crate::leaflet::LatLng;
use crate::types::{Leg, RawStop, Stop};

/// Reads one zig-zag varint from an encoded polyline.
fn next_value(bytes: &[u8], index: &mut usize) -> Option<i64> {
    let (mut result, mut shift) = (0_i64, 0_u32);
    loop {
        let byte = i64::from(*bytes.get(*index)?) - 63;
        *index += 1;
        result |= (byte & 0x1f) << shift;
        shift += 5;
        if byte < 0x20 {
            break;
        }
        if shift > 60 {
            return None;
        }
    }
    Some(if result & 1 != 0 {
        !(result >> 1)
    } else {
        result >> 1
    })
}

/// Decodes a Google-encoded polyline (precision 5, as used by Digitransit).
/// Malformed trailing data is ignored.
pub fn decode_polyline(encoded: &str) -> Vec<LatLng> {
    let bytes = encoded.as_bytes();
    let (mut index, mut lat, mut lng) = (0_usize, 0_i64, 0_i64);
    let mut points = Vec::new();

    while index < bytes.len() {
        let Some(d_lat) = next_value(bytes, &mut index) else {
            break;
        };
        let Some(d_lng) = next_value(bytes, &mut index) else {
            break;
        };
        lat += d_lat;
        lng += d_lng;
        points.push(LatLng {
            lat: lat as f64 / 1e5,
            lng: lng as f64 / 1e5,
        });
    }
    points
}

/// Bearing from `from` to `to` in degrees: 0 = north, 90 = east, 180 = south, 270 = west.
pub fn calculate_bearing(from: &LatLng, to: &LatLng) -> f64 {
    let (lat1, lat2) = (from.lat.to_radians(), to.lat.to_radians());
    let d_lng = (to.lng - from.lng).to_radians();
    let y = d_lng.sin() * lat2.cos();
    let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * d_lng.cos();
    (y.atan2(x).to_degrees() + 360.0) % 360.0
}

/// Adds `amount` to each RGB channel of a `#rrggbb` color, clamped to 0..=255.
/// Used to darken/lighten colors when several routes share a stop.
pub fn adjust_brightness(hex: &str, amount: i32) -> String {
    let num = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    let channel = |shift: u32| (((num >> shift) & 0xff) as i32 + amount).clamp(0, 255) as u32;
    format!("#{:02x}{:02x}{:02x}", channel(16), channel(8), channel(0))
}

/// Unique key for a stop: its code, else its coordinates and name.
pub fn get_stop_key(stop: &Stop) -> String {
    if stop.code.is_empty() {
        format!("coord:{:.6}:{:.6}:{}", stop.lat, stop.lon, stop.name)
    } else {
        format!("code:{}", stop.code)
    }
}

/// Escapes the characters that are special in HTML.
pub fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Intermediate stops of a leg, trying the possible source fields in priority order.
pub fn get_intermediate_stops(leg: &Leg) -> &[RawStop] {
    if let Some(stops) = leg
        .dataset_intermediate_stops
        .as_deref()
        .filter(|s| !s.is_empty())
    {
        return stops;
    }
    if let Some(stops) = leg.intermediate_stops.as_deref() {
        return stops;
    }
    if let Some(stops) = leg.intermediate_places.as_deref() {
        return stops;
    }
    match leg.stops.as_deref() {
        Some(stops) if stops.len() >= 2 => &stops[1..stops.len() - 1],
        _ => &[],
    }
}

/// Extended stops of a leg (the stops just beyond its ends).
pub fn get_extended_stops(leg: &Leg) -> &[RawStop] {
    leg.dataset_extended_stops
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or(&[])
}

/// "short - long", whichever of the two exist, or `None`.
pub fn get_route_display_label(leg: &Leg) -> Option<String> {
    let route = leg.route.as_ref()?;
    let clean = |name: &Option<String>| {
        name.as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    match (clean(&route.short_name), clean(&route.long_name)) {
        (Some(short), Some(long)) => Some(format!("{short} - {long}")),
        (Some(name), None) | (None, Some(name)) => Some(name),
        (None, None) => None,
    }
}

/// Flattens a stop (fields may sit under a nested `stop`) and validates its coordinates.
pub fn normalize_stop(stop: &RawStop) -> Option<Stop> {
    let nested = stop.stop.as_deref();
    let lat = stop.lat.or_else(|| nested.and_then(|n| n.lat))?;
    let lon = stop.lon.or_else(|| nested.and_then(|n| n.lon))?;
    if !lat.is_finite() || !lon.is_finite() {
        return None;
    }
    Some(Stop {
        lat,
        lon,
        name: stop
            .name
            .clone()
            .or_else(|| nested.and_then(|n| n.name.clone()))
            .unwrap_or_default(),
        code: stop
            .code
            .clone()
            .or_else(|| nested.and_then(|n| n.code.clone()))
            .unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(lat: f64, lon: f64, name: &str, code: &str) -> RawStop {
        RawStop {
            lat: Some(lat),
            lon: Some(lon),
            name: Some(name.into()),
            code: Some(code.into()),
            stop: None,
        }
    }

    #[test]
    fn decodes_reference_polyline() {
        // Example from Google's polyline algorithm documentation.
        let points = decode_polyline("_p~iF~ps|U_ulLnnqC_mqNvxq`@");
        assert_eq!(points.len(), 3);
        assert!((points[0].lat - 38.5).abs() < 1e-9 && (points[0].lng + 120.2).abs() < 1e-9);
        assert!((points[2].lat - 43.252).abs() < 1e-9 && (points[2].lng + 126.453).abs() < 1e-9);
    }

    #[test]
    fn ignores_truncated_input() {
        assert!(decode_polyline("").is_empty());
        assert_eq!(decode_polyline("_p~iF~ps|U_ulL").len(), 1);
    }

    #[test]
    fn bearing_points_in_cardinal_directions() {
        let origin = LatLng { lat: 0.0, lng: 0.0 };
        let north = LatLng { lat: 1.0, lng: 0.0 };
        let east = LatLng { lat: 0.0, lng: 1.0 };
        let south = LatLng {
            lat: -1.0,
            lng: 0.0,
        };
        assert!(calculate_bearing(&origin, &north).abs() < 1e-9);
        assert!((calculate_bearing(&origin, &east) - 90.0).abs() < 1e-9);
        assert!((calculate_bearing(&origin, &south) - 180.0).abs() < 1e-9);
    }

    #[test]
    fn brightness_adjusts_and_clamps() {
        assert_eq!(adjust_brightness("#00985F", 10), "#0aa269");
        assert_eq!(adjust_brightness("#fffffe", 10), "#ffffff");
        assert_eq!(adjust_brightness("#000005", -10), "#000000");
    }

    #[test]
    fn stop_key_prefers_code() {
        let stop = normalize_stop(&raw(60.17, 24.94, "Kamppi", "H0301")).unwrap();
        assert_eq!(get_stop_key(&stop), "code:H0301");
        let no_code = normalize_stop(&raw(60.17, 24.94, "Kamppi", "")).unwrap();
        assert_eq!(get_stop_key(&no_code), "coord:60.170000:24.940000:Kamppi");
    }

    #[test]
    fn escapes_html() {
        assert_eq!(
            escape_html(r#"<a href="x">Tom & 'Jerry'</a>"#),
            "&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;"
        );
    }

    #[test]
    fn normalizes_nested_and_rejects_invalid_stops() {
        let nested = RawStop {
            stop: Some(Box::new(raw(60.1, 24.9, "Nested", "N1"))),
            ..RawStop::default()
        };
        let stop = normalize_stop(&nested).unwrap();
        assert_eq!(
            (stop.lat, stop.lon, stop.name.as_str(), stop.code.as_str()),
            (60.1, 24.9, "Nested", "N1")
        );

        assert!(normalize_stop(&RawStop::default()).is_none());
        assert!(normalize_stop(&raw(f64::NAN, 24.9, "x", "y")).is_none());
    }

    #[test]
    fn intermediate_stops_follow_source_priority() {
        let stops = vec![
            raw(1.0, 1.0, "a", ""),
            raw(2.0, 2.0, "b", ""),
            raw(3.0, 3.0, "c", ""),
        ];

        let from_stops = Leg {
            stops: Some(stops.clone()),
            ..Leg::default()
        };
        assert_eq!(get_intermediate_stops(&from_stops).len(), 1);

        let dataset = Leg {
            dataset_intermediate_stops: Some(vec![stops[0].clone(), stops[1].clone()]),
            stops: Some(stops),
            ..Leg::default()
        };
        assert_eq!(get_intermediate_stops(&dataset).len(), 2);
        assert!(get_intermediate_stops(&Leg::default()).is_empty());
        assert!(get_extended_stops(&Leg::default()).is_empty());
    }

    #[test]
    fn route_label_combines_names() {
        let leg = |short: Option<&str>, long: Option<&str>| Leg {
            route: Some(crate::types::LegRoute {
                short_name: short.map(Into::into),
                long_name: long.map(Into::into),
                color: None,
            }),
            ..Leg::default()
        };
        assert_eq!(
            get_route_display_label(&leg(Some(" 55 "), Some("Kamppi"))).as_deref(),
            Some("55 - Kamppi")
        );
        assert_eq!(
            get_route_display_label(&leg(Some("55"), Some("  "))).as_deref(),
            Some("55")
        );
        assert_eq!(
            get_route_display_label(&leg(None, Some("Kamppi"))).as_deref(),
            Some("Kamppi")
        );
        assert_eq!(get_route_display_label(&leg(None, None)), None);
        assert_eq!(get_route_display_label(&Leg::default()), None);
    }
}
