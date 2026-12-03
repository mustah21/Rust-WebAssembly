//! UI preferences persisted in localStorage. Storage keys and JSON shapes match the
//! React version, so existing saved settings keep working.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use yew::prelude::*;

use crate::constants::{default_selected_transport_modes, transport_mode_ids};

const SETTINGS_STORAGE_KEY: &str = "hslUiSettings";
const MODES_STORAGE_KEY: &str = "hslTransportModes";
const SHOW_ALL_LINES_STORAGE_KEY: &str = "hslShowAllLines";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingKey {
    ShowExtendedStops,
    ShowEachStopOnRoute,
    DrawAllRoutes,
    ShowAllStopsForSelectedTransports,
}

/// Missing fields fall back to the defaults, like `{ ...DEFAULT_SETTINGS, ...stored }`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub show_extended_stops: bool,
    pub show_each_stop_on_route: bool,
    pub draw_all_routes: bool,
    pub show_all_stops_for_selected_transports: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_extended_stops: true,
            show_each_stop_on_route: false,
            draw_all_routes: false,
            show_all_stops_for_selected_transports: false,
        }
    }
}

impl Settings {
    pub fn get(&self, key: SettingKey) -> bool {
        match key {
            SettingKey::ShowExtendedStops => self.show_extended_stops,
            SettingKey::ShowEachStopOnRoute => self.show_each_stop_on_route,
            SettingKey::DrawAllRoutes => self.draw_all_routes,
            SettingKey::ShowAllStopsForSelectedTransports => {
                self.show_all_stops_for_selected_transports
            }
        }
    }

    fn toggled(&self, key: SettingKey) -> Self {
        let mut next = self.clone();
        let value = !self.get(key);
        match key {
            SettingKey::ShowExtendedStops => next.show_extended_stops = value,
            SettingKey::ShowEachStopOnRoute => next.show_each_stop_on_route = value,
            SettingKey::DrawAllRoutes => next.draw_all_routes = value,
            SettingKey::ShowAllStopsForSelectedTransports => {
                next.show_all_stops_for_selected_transports = value;
            }
        }
        next
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn load<T: DeserializeOwned>(key: &str) -> Option<T> {
    let raw = storage()?.get_item(key).ok()??;
    serde_json::from_str(&raw).ok()
}

fn save<T: Serialize>(key: &str, value: &T) {
    if let (Some(storage), Ok(json)) = (storage(), serde_json::to_string(value)) {
        let _ = storage.set_item(key, &json);
    }
}

/// Drop duplicates and unknown ids; fall back to the defaults when nothing is left.
fn normalize_mode_ids(modes: Vec<String>) -> Vec<String> {
    let valid_ids = transport_mode_ids();
    let mut unique: Vec<String> = Vec::new();
    for mode in modes {
        if valid_ids.contains(&mode) && !unique.contains(&mode) {
            unique.push(mode);
        }
    }
    if unique.is_empty() {
        default_selected_transport_modes()
    } else {
        unique
    }
}

pub struct LocalSettings {
    pub settings: Settings,
    pub transport_modes: Vec<String>,
    pub modes_show_all_lines: Vec<String>,
    pub update_setting: Callback<SettingKey>,
    pub handle_mode_toggle: Callback<String>,
    pub handle_toggle_show_all_lines: Callback<String>,
}

#[hook]
pub fn use_local_settings() -> LocalSettings {
    let settings = use_state(|| load::<Settings>(SETTINGS_STORAGE_KEY).unwrap_or_default());

    let transport_modes = use_state(|| {
        normalize_mode_ids(
            load::<Vec<String>>(MODES_STORAGE_KEY).unwrap_or_else(default_selected_transport_modes),
        )
    });

    let modes_show_all_lines = use_state(|| {
        normalize_mode_ids(load::<Vec<String>>(SHOW_ALL_LINES_STORAGE_KEY).unwrap_or_default())
    });

    use_effect_with((*settings).clone(), |s| {
        save(SETTINGS_STORAGE_KEY, s);
        || ()
    });
    use_effect_with((*transport_modes).clone(), |m| {
        save(MODES_STORAGE_KEY, m);
        || ()
    });
    use_effect_with((*modes_show_all_lines).clone(), |m| {
        save(SHOW_ALL_LINES_STORAGE_KEY, m);
        || ()
    });

    let update_setting = {
        let handle = settings.clone();
        use_callback((*settings).clone(), move |key: SettingKey, current| {
            handle.set(current.toggled(key));
        })
    };

    let handle_mode_toggle = {
        let handle = transport_modes.clone();
        use_callback(
            (*transport_modes).clone(),
            move |mode_id: String, current: &Vec<String>| {
                if current.contains(&mode_id) {
                    // At least one mode must stay selected.
                    if current.len() > 1 {
                        handle.set(current.iter().filter(|m| **m != mode_id).cloned().collect());
                    }
                } else {
                    let mut next = current.clone();
                    next.push(mode_id);
                    handle.set(next);
                }
            },
        )
    };

    let handle_toggle_show_all_lines = {
        let handle = modes_show_all_lines.clone();
        use_callback(
            (*modes_show_all_lines).clone(),
            move |mode_id: String, current: &Vec<String>| {
                if current.contains(&mode_id) {
                    handle.set(current.iter().filter(|m| **m != mode_id).cloned().collect());
                } else {
                    let mut next = current.clone();
                    next.push(mode_id);
                    handle.set(next);
                }
            },
        )
    };

    LocalSettings {
        settings: (*settings).clone(),
        transport_modes: (*transport_modes).clone(),
        modes_show_all_lines: (*modes_show_all_lines).clone(),
        update_setting,
        handle_mode_toggle,
        handle_toggle_show_all_lines,
    }
}
