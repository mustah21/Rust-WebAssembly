//! Route search state: runs a search whenever both locations are set and any
//! input changes, and manages which results are drawn (at most five).

use std::{cell::RefCell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::services::{fetch_routes, RouteQuery};
use crate::types::{Location, Route};

const MAX_SELECTED_ROUTES: usize = 5;

#[derive(Clone, PartialEq, Default)]
struct Selection(Vec<usize>);

enum SelectionAction {
    Toggle(usize),
    Set(Vec<usize>),
}

impl Reducible for Selection {
    type Action = SelectionAction;

    fn reduce(self: Rc<Self>, action: SelectionAction) -> Rc<Self> {
        match action {
            SelectionAction::Set(indices) => Rc::new(Selection(indices)),
            SelectionAction::Toggle(index) => {
                if self.0.contains(&index) {
                    Rc::new(Selection(
                        self.0.iter().copied().filter(|i| *i != index).collect(),
                    ))
                } else if self.0.len() >= MAX_SELECTED_ROUTES {
                    self
                } else {
                    let mut next = self.0.clone();
                    next.push(index);
                    Rc::new(Selection(next))
                }
            }
        }
    }
}

#[derive(Clone)]
struct SearchHandles {
    routes: UseStateHandle<Vec<Route>>,
    selection: UseReducerDispatcher<Selection>,
    loading: UseStateHandle<bool>,
    error: UseStateHandle<Option<String>>,
    /// Id of the newest search; older responses are discarded.
    generation: Rc<RefCell<u64>>,
}

struct SearchParams {
    from: Location,
    to: Location,
    modes: Vec<String>,
    departure_time: String,
    arrive_by: bool,
    draw_all_routes: bool,
}

async fn search_routes(h: SearchHandles, p: SearchParams) {
    if [p.from.lat, p.from.lon, p.to.lat, p.to.lon]
        .iter()
        .any(|c| c.is_nan())
    {
        web_sys::console::error_1(&"Invalid location coordinates".into());
        h.error
            .set(Some("Invalid location coordinates".to_string()));
        return;
    }

    let generation = {
        let mut g = h.generation.borrow_mut();
        *g += 1;
        *g
    };
    h.loading.set(true);
    h.error.set(None);
    h.selection.dispatch(SelectionAction::Set(Vec::new()));

    let result = fetch_routes(&RouteQuery {
        from_lat: p.from.lat,
        from_lon: p.from.lon,
        to_lat: p.to.lat,
        to_lon: p.to.lon,
        transport_modes: &p.modes,
        departure_time: &p.departure_time,
        arrive_by: p.arrive_by,
    })
    .await;

    // A newer search started meanwhile; it will clear `loading` itself.
    if *h.generation.borrow() != generation {
        return;
    }

    match result {
        Ok(results) => {
            let count = results.len();
            h.routes.set(results);
            if count > 0 {
                let selected = if p.draw_all_routes {
                    (0..count).collect()
                } else {
                    vec![0]
                };
                h.selection.dispatch(SelectionAction::Set(selected));
            }
        }
        Err(err) => {
            web_sys::console::error_1(&format!("Route search error: {err}").into());
            let message = if err.is_empty() {
                "Failed to fetch routes".to_string()
            } else {
                err
            };
            h.error.set(Some(message));
        }
    }
    h.loading.set(false);
}

pub struct RouteSearch {
    pub routes: Vec<Route>,
    pub selected_route_indices: Vec<usize>,
    pub loading: bool,
    pub error: Option<String>,
    pub toggle_route_selection: Callback<usize>,
    pub clear_routes: Callback<()>,
    pub select_all_routes: Callback<()>,
}

#[hook]
pub fn use_route_search(
    from_loc: &Option<Location>,
    to_loc: &Option<Location>,
    transport_modes: &[String],
    departure_time: &str,
    arrive_by: bool,
    draw_all_routes: bool,
) -> RouteSearch {
    let routes = use_state(Vec::<Route>::new);
    let selection = use_reducer_eq(Selection::default);
    let loading = use_state(|| false);
    let error = use_state(|| None::<String>);
    let generation = use_mut_ref(|| 0_u64);

    let handles = SearchHandles {
        routes: routes.clone(),
        selection: selection.dispatcher(),
        loading: loading.clone(),
        error: error.clone(),
        generation,
    };

    // Re-runs on every input change, including `draw_all_routes` (as the React effect did).
    use_effect_with(
        (
            from_loc.clone(),
            to_loc.clone(),
            transport_modes.to_vec(),
            departure_time.to_string(),
            arrive_by,
            draw_all_routes,
        ),
        move |(from, to, modes, time, arrive_by, draw_all)| {
            if let (Some(from), Some(to)) = (from, to) {
                spawn_local(search_routes(
                    handles,
                    SearchParams {
                        from: from.clone(),
                        to: to.clone(),
                        modes: modes.clone(),
                        departure_time: time.clone(),
                        arrive_by: *arrive_by,
                        draw_all_routes: *draw_all,
                    },
                ));
            }
            || ()
        },
    );

    let toggle_route_selection = {
        let dispatcher = selection.dispatcher();
        use_callback((), move |index: usize, _| {
            dispatcher.dispatch(SelectionAction::Toggle(index));
        })
    };

    let clear_routes = {
        let routes = routes.clone();
        let dispatcher = selection.dispatcher();
        use_callback((), move |(): (), _| {
            routes.set(Vec::new());
            dispatcher.dispatch(SelectionAction::Set(Vec::new()));
        })
    };

    let select_all_routes = {
        let dispatcher = selection.dispatcher();
        use_callback(routes.len(), move |(): (), count: &usize| {
            dispatcher.dispatch(SelectionAction::Set((0..*count).collect()));
        })
    };

    RouteSearch {
        routes: (*routes).clone(),
        selected_route_indices: selection.0.clone(),
        loading: *loading,
        error: (*error).clone(),
        toggle_route_selection,
        clear_routes,
        select_all_routes,
    }
}
