//! Click-to-popup interaction: opens the Start/End menu at the clicked point and
//! keeps it anchored to that location while the map pans or zooms.

use std::rc::Rc;

use yew::prelude::*;

use crate::components::ClickMenu;
use crate::leaflet::{event_latlng, LeafletMap, MapListener};

#[derive(Clone, PartialEq, Default)]
struct MenuState(Option<ClickMenu>);

enum Action {
    Open(ClickMenu),
    /// Recompute the pixel position of the open menu from its lat/lng.
    Reproject(LeafletMap),
    Close,
}

impl Reducible for MenuState {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        match action {
            Action::Open(menu) => Rc::new(MenuState(Some(menu))),
            Action::Close => Rc::new(MenuState(None)),
            Action::Reproject(map) => match self.0 {
                Some(prev) => match map.container_point(prev.lat, prev.lng) {
                    Some((x, y)) => Rc::new(MenuState(Some(ClickMenu { x, y, ..prev }))),
                    None => self,
                },
                None => self,
            },
        }
    }
}

pub struct ClickMenuHandle {
    pub menu: Option<ClickMenu>,
    pub close: Callback<()>,
}

#[hook]
pub fn use_map_click_handler(map: &Option<LeafletMap>, is_ready: bool) -> ClickMenuHandle {
    // `_eq` variant: skip re-rendering when a `move` event leaves the state unchanged.
    let state = use_reducer_eq(MenuState::default);

    {
        let dispatcher = state.dispatcher();
        use_effect_with((map.clone(), is_ready), move |(map, is_ready)| {
            let mut listeners: Vec<MapListener> = Vec::new();

            if let Some(map) = map.as_ref().filter(|_| *is_ready) {
                let on_click = {
                    let (map, dispatcher) = (map.clone(), dispatcher.clone());
                    map.clone().on("click", move |event| {
                        let Some((lat, lng)) = event_latlng(&event) else {
                            return;
                        };
                        if let Some((x, y)) = map.container_point(lat, lng) {
                            dispatcher.dispatch(Action::Open(ClickMenu { x, y, lat, lng }));
                        }
                    })
                };
                let on_move = {
                    let (map, dispatcher) = (map.clone(), dispatcher);
                    map.clone().on("move", move |_| {
                        dispatcher.dispatch(Action::Reproject(map.clone()))
                    })
                };
                listeners.push(on_click);
                listeners.push(on_move);
            }

            move || drop(listeners)
        });
    }

    let close = {
        let dispatcher = state.dispatcher();
        Callback::from(move |()| dispatcher.dispatch(Action::Close))
    };

    ClickMenuHandle {
        menu: state.0,
        close,
    }
}
