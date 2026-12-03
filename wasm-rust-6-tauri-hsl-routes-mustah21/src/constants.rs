//! Transport mode definitions shared by the settings UI, the route search and the map.

/// One selectable transport mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TransportMode {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub color: &'static str,
    /// GTFS route type. `None` for walking, which has no GTFS route.
    pub gtfs_type: Option<u16>,
    pub default_selected: bool,
}

const fn mode(
    id: &'static str,
    label: &'static str,
    icon: &'static str,
    color: &'static str,
    gtfs_type: Option<u16>,
    default_selected: bool,
) -> TransportMode {
    TransportMode {
        id,
        label,
        icon,
        color,
        gtfs_type,
        default_selected,
    }
}

pub const TRANSPORT_MODES: &[TransportMode] = &[
    mode(
        "REGIONAL_BUS",
        "Regional bus",
        "🚌",
        "#007AC9",
        Some(701),
        true,
    ),
    mode(
        "EXPRESS_BUS",
        "Express bus",
        "🚍",
        "#005EA8",
        Some(702),
        false,
    ),
    mode("LOCAL_BUS", "Local bus", "🚐", "#26A65B", Some(704), true),
    mode("TRAM", "Tram", "🚊", "#00985F", Some(0), true),
    mode(
        "TRAM_SERVICE",
        "Tram service",
        "🚋",
        "#1B9E77",
        Some(900),
        false,
    ),
    mode(
        "SUBURBAN_RAIL",
        "Suburban rail",
        "🚆",
        "#8C4799",
        Some(109),
        true,
    ),
    mode("COACH", "Coach", "🚎", "#6C3F99", Some(700), false),
    mode("SUBWAY", "Metro", "🚇", "#FF6319", Some(1), true),
    mode("FERRY", "Ferry", "⛴️", "#00B9E4", Some(4), true),
    mode("WALK", "Walk", "🚶", "#888888", None, true),
];

/// Ids of every mode, in display order (`TRANSPORT_MODE_IDS`).
pub fn transport_mode_ids() -> Vec<String> {
    TRANSPORT_MODES.iter().map(|m| m.id.to_string()).collect()
}

/// Modes that are enabled on first launch (`DEFAULT_SELECTED_TRANSPORT_MODES`).
///
/// ```
/// let defaults = hsl_routes_yew::constants::default_selected_transport_modes();
/// assert!(defaults.contains(&"WALK".to_string()));
/// assert!(!defaults.contains(&"COACH".to_string()));
/// ```
pub fn default_selected_transport_modes() -> Vec<String> {
    TRANSPORT_MODES
        .iter()
        .filter(|m| m.default_selected)
        .map(|m| m.id.to_string())
        .collect()
}

/// Line color for a mode id (`MODE_COLORS[id]`).
pub fn mode_color(id: &str) -> Option<&'static str> {
    TRANSPORT_MODES.iter().find(|m| m.id == id).map(|m| m.color)
}

/// GTFS route type for a mode id (`MODE_TO_GTFS_TYPE[id]`).
pub fn mode_to_gtfs_type(id: &str) -> Option<u16> {
    TRANSPORT_MODES
        .iter()
        .find(|m| m.id == id)
        .and_then(|m| m.gtfs_type)
}

/// Selectable modes that a routing-API leg mode corresponds to
/// (`LEG_MODE_TO_SELECTED_MODES[leg_mode]`).
pub fn leg_mode_to_selected_modes(leg_mode: &str) -> &'static [&'static str] {
    match leg_mode {
        "WALK" => &["WALK"],
        "BUS" => &["REGIONAL_BUS", "EXPRESS_BUS", "LOCAL_BUS", "COACH"],
        "TRAM" => &["TRAM", "TRAM_SERVICE"],
        "RAIL" => &["SUBURBAN_RAIL"],
        "SUBWAY" => &["SUBWAY"],
        "FERRY" => &["FERRY"],
        _ => &[],
    }
}

/// Whether a leg is shown given the currently selected modes.
///
/// ```
/// use hsl_routes_yew::constants::is_leg_included_by_selected_modes;
///
/// let selected = vec!["TRAM".to_string()];
/// assert!(is_leg_included_by_selected_modes("TRAM", &selected));
/// assert!(!is_leg_included_by_selected_modes("BUS", &selected));
/// assert!(!is_leg_included_by_selected_modes("UNKNOWN", &selected));
/// ```
pub fn is_leg_included_by_selected_modes(leg_mode: &str, selected_modes: &[String]) -> bool {
    leg_mode_to_selected_modes(leg_mode)
        .iter()
        .any(|m| selected_modes.iter().any(|s| s == m))
}
