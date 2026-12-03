//! From/to address state: map-click reverse geocoding, a 2 s debounced forward
//! geocode while typing, and swapping.

use std::{cell::RefCell, rc::Rc};

use gloo_timers::callback::Timeout;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::services::{forward_geocode, reverse_geocode};
use crate::types::Location;

const DEBOUNCE_MS: u32 = 2000;

/// The non-rendering refs of one side (`lastGeocoded*`, `isGeocoding*`, `*LocRef`).
#[derive(Default)]
struct Refs {
    last_geocoded: String,
    is_geocoding: bool,
    loc: Option<Location>,
}

/// Everything one side (from or to) owns.
#[derive(Clone)]
struct Side {
    loc: UseStateHandle<Option<Location>>,
    input: UseStateHandle<String>,
    error: UseStateHandle<bool>,
    refs: Rc<RefCell<Refs>>,
}

impl Side {
    /// Set (or clear) the location and mirror its name into the input.
    fn apply(&self, loc: Option<Location>) {
        let name = loc.as_ref().map(|l| l.name.clone()).unwrap_or_default();
        {
            let mut refs = self.refs.borrow_mut();
            refs.loc = loc.clone();
            refs.last_geocoded = name.clone();
        }
        self.loc.set(loc);
        self.input.set(name);
        self.error.set(false);
    }

    /// Map click: reverse geocode, fall back to "Selected Location".
    async fn set_from_coords(self, lat: f64, lon: f64) {
        if lat.is_nan() || lon.is_nan() {
            web_sys::console::error_1(&format!("Invalid coordinates: {lat}, {lon}").into());
            return;
        }
        let name = reverse_geocode(lat, lon).await.unwrap_or_else(|err| {
            web_sys::console::error_1(&format!("Reverse geocoding failed: {err}").into());
            "Selected Location".to_string()
        });
        self.apply(Some(Location { lat, lon, name }));
    }
}

#[hook]
fn use_side() -> Side {
    Side {
        loc: use_state(|| None),
        input: use_state(String::new),
        error: use_state(|| false),
        refs: use_mut_ref(Refs::default),
    }
}

async fn geocode_address(address: &str) -> Option<Location> {
    match forward_geocode(address).await {
        Ok(found) => found,
        Err(err) => {
            web_sys::console::error_1(&format!("Geocoding failed: {err}").into());
            None
        }
    }
}

/// Forward-geocode a side's input 2 s after the user stops typing.
#[hook]
fn use_debounced_forward_geocode(side: &Side) {
    let side = side.clone();
    use_effect_with((*side.input).clone(), move |search_term| {
        let search_term = search_term.clone();
        let trimmed = search_term.trim();
        let skip = trimmed.is_empty() || trimmed == side.refs.borrow().last_geocoded;

        let timer = (!skip).then(|| {
            Timeout::new(DEBOUNCE_MS, move || {
                if side.refs.borrow().is_geocoding {
                    return;
                }
                side.refs.borrow_mut().is_geocoding = true;

                spawn_local(async move {
                    let result = geocode_address(&search_term).await;
                    side.refs.borrow_mut().is_geocoding = false;

                    match result {
                        Some(found) => side.apply(Some(found)),
                        None => {
                            side.error.set(true);
                            web_sys::console::warn_1(
                                &format!("Address not found: {search_term}").into(),
                            );
                        }
                    }
                });
            })
        });

        // Dropping the Timeout cancels it (`clearTimeout`).
        move || drop(timer)
    });
}

pub struct GeocodingHandle {
    pub from_loc: Option<Location>,
    pub to_loc: Option<Location>,
    pub from_input: UseStateHandle<String>,
    pub to_input: UseStateHandle<String>,
    pub from_error: UseStateHandle<bool>,
    pub to_error: UseStateHandle<bool>,
    pub handle_set_from: Callback<(f64, f64)>,
    pub handle_set_to: Callback<(f64, f64)>,
    pub swap_locations: Callback<()>,
}

#[hook]
pub fn use_geocoding() -> GeocodingHandle {
    let from = use_side();
    let to = use_side();

    use_debounced_forward_geocode(&from);
    use_debounced_forward_geocode(&to);

    let handle_set_from = {
        let from = from.clone();
        Callback::from(move |(lat, lon): (f64, f64)| {
            spawn_local(from.clone().set_from_coords(lat, lon));
        })
    };
    let handle_set_to = {
        let to = to.clone();
        Callback::from(move |(lat, lon): (f64, f64)| {
            spawn_local(to.clone().set_from_coords(lat, lon));
        })
    };
    let swap_locations = {
        let (from, to) = (from.clone(), to.clone());
        Callback::from(move |()| {
            let prev_from = from.refs.borrow().loc.clone();
            let prev_to = to.refs.borrow().loc.clone();
            from.apply(prev_to);
            to.apply(prev_from);
        })
    };

    GeocodingHandle {
        from_loc: (*from.loc).clone(),
        to_loc: (*to.loc).clone(),
        from_input: from.input,
        to_input: to.input,
        from_error: from.error,
        to_error: to.error,
        handle_set_from,
        handle_set_to,
        swap_locations,
    }
}
