use std::rc::Rc;

use gloo_storage::{LocalStorage, Storage};
use web_sys::{HtmlElement, HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::components::{MapComponent, RouteList, SplitPane, StatsPanel, TransportModeControl};
use crate::config::IS_TAURI;
use crate::hooks::{
    use_build_info, use_geocoding, use_local_settings, use_route_search, SettingKey,
};

// ---------------------------------------------------------------------------
// Tab navigation (inlined `use_tab_navigation`)
// ---------------------------------------------------------------------------

const TAB_STORAGE_KEY: &str = "hslActiveTab";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Routes,
    Settings,
    About,
}

impl Tab {
    const ALL: [Tab; 3] = [Tab::Routes, Tab::Settings, Tab::About];

    fn from_key(value: &str) -> Self {
        match value {
            "settings" => Tab::Settings,
            "about" => Tab::About,
            _ => Tab::Routes,
        }
    }

    fn index(self) -> usize {
        match self {
            Tab::Routes => 0,
            Tab::Settings => 1,
            Tab::About => 2,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Tab::Routes => "routes",
            Tab::Settings => "settings",
            Tab::About => "about",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Tab::Routes => "Addresses & Routes",
            Tab::Settings => "Settings",
            Tab::About => "About",
        }
    }
}

fn stored_tab() -> Tab {
    LocalStorage::get::<String>(TAB_STORAGE_KEY)
        .map(|value| Tab::from_key(&value))
        .unwrap_or(Tab::Routes)
}

struct TabNav {
    active: UseStateHandle<Tab>,
    focused: UseStateHandle<Tab>,
    refs: Rc<[NodeRef; 3]>,
    on_keydown: Callback<(KeyboardEvent, Tab)>,
}

#[hook]
fn use_tab_navigation() -> TabNav {
    // Read the persisted tab once, on first render.
    let active = use_state(stored_tab);
    let initial = *active;
    let focused = use_state(move || initial);
    let refs = use_memo((), |_| {
        [NodeRef::default(), NodeRef::default(), NodeRef::default()]
    });

    // Persist the active tab whenever it changes (clicks and arrow-key nav).
    use_effect_with(*active, |tab| {
        let _ = LocalStorage::set(TAB_STORAGE_KEY, tab.key());
        || ()
    });

    let on_keydown = {
        let active = active.clone();
        let focused = focused.clone();
        let refs = refs.clone();
        Callback::from(move |(e, current): (KeyboardEvent, Tab)| {
            let idx = current.index();
            let next = match e.key().as_str() {
                "ArrowRight" => (idx + 1) % 3,
                "ArrowLeft" => (idx + 2) % 3,
                "Home" => 0,
                "End" => 2,
                _ => return,
            };
            e.prevent_default();
            let tab = Tab::ALL[next];
            focused.set(tab);
            active.set(tab);
            if let Some(el) = refs[next].cast::<HtmlElement>() {
                let _ = el.focus();
            }
        })
    };

    TabNav {
        active,
        focused,
        refs,
        on_keydown,
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// `new Date()` with seconds zeroed, as `YYYY-MM-DDTHH:mm` (same as the React version).
fn default_departure_time() -> String {
    let now = js_sys::Date::new_0();
    now.set_seconds(0);
    now.set_milliseconds(0);
    String::from(now.to_iso_string()).chars().take(16).collect()
}

fn setting_option(
    label: &'static str,
    checked: bool,
    key: SettingKey,
    on_toggle: &Callback<SettingKey>,
) -> Html {
    let onchange = {
        let on_toggle = on_toggle.clone();
        Callback::from(move |_| on_toggle.emit(key))
    };
    html! {
        <label class="feature-option">
            <input type="checkbox" {checked} {onchange} />
            <span class="feature-label">{ label }</span>
        </label>
    }
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

#[function_component(App)]
pub fn app() -> Html {
    let nav = use_tab_navigation();
    let local = use_local_settings();
    let geo = use_geocoding();

    let departure_time = use_state(default_departure_time);
    let arrive_by = use_state(|| false);

    let search = use_route_search(
        &geo.from_loc,
        &geo.to_loc,
        &local.transport_modes,
        &departure_time,
        *arrive_by,
        local.settings.draw_all_routes,
    );

    let build_info = use_build_info(*nav.active == Tab::About);

    // Wrap map-click "from" handler so stale routes are cleared immediately.
    let on_set_from = {
        let clear_routes = search.clear_routes.clone();
        let handle_set_from = geo.handle_set_from.clone();
        Callback::from(move |coords: (f64, f64)| {
            clear_routes.emit(());
            handle_set_from.emit(coords);
        })
    };

    let on_setting_toggle = {
        let settings = local.settings.clone();
        let update_setting = local.update_setting.clone();
        let select_all_routes = search.select_all_routes.clone();
        Callback::from(move |key: SettingKey| {
            let will_enable = !settings.get(key);
            update_setting.emit(key);
            if key == SettingKey::DrawAllRoutes && will_enable {
                select_all_routes.emit(());
            }
        })
    };

    // ---- tab buttons ------------------------------------------------------
    let tab_buttons: Vec<Html> = Tab::ALL
        .iter()
        .copied()
        .map(|tab| {
            let is_active = *nav.active == tab;
            let onfocus = {
                let focused = nav.focused.clone();
                Callback::from(move |_: FocusEvent| focused.set(tab))
            };
            let onkeydown = {
                let cb = nav.on_keydown.clone();
                Callback::from(move |e: KeyboardEvent| cb.emit((e, tab)))
            };
            let onclick = {
                let focused = nav.focused.clone();
                let active = nav.active.clone();
                Callback::from(move |_: MouseEvent| {
                    focused.set(tab);
                    active.set(tab);
                })
            };
            html! {
                <button
                    key={tab.key()}
                    type="button"
                    class={classes!("left-tab-btn", is_active.then_some("active"))}
                    role="tab"
                    aria-selected={is_active.to_string()}
                    aria-controls={format!("panel-{}", tab.key())}
                    id={format!("tab-{}", tab.key())}
                    tabindex={if *nav.focused == tab { "0" } else { "-1" }}
                    ref={nav.refs[tab.index()].clone()}
                    {onfocus}
                    {onkeydown}
                    {onclick}
                >
                    { tab.label() }
                </button>
            }
        })
        .collect();

    // ---- routes panel -----------------------------------------------------
    let routes_panel = {
        let on_from_input = {
            let input = geo.from_input.clone();
            let err = geo.from_error.clone();
            Callback::from(move |e: InputEvent| {
                input.set(e.target_unchecked_into::<HtmlInputElement>().value());
                err.set(false);
            })
        };
        let on_to_input = {
            let input = geo.to_input.clone();
            let err = geo.to_error.clone();
            Callback::from(move |e: InputEvent| {
                input.set(e.target_unchecked_into::<HtmlInputElement>().value());
                err.set(false);
            })
        };
        let on_swap = {
            let clear_routes = search.clear_routes.clone();
            let swap = geo.swap_locations.clone();
            Callback::from(move |_: MouseEvent| {
                clear_routes.emit(());
                swap.emit(());
            })
        };
        let on_time_type = {
            let arrive_by = arrive_by.clone();
            Callback::from(move |e: Event| {
                let v = e.target_unchecked_into::<HtmlSelectElement>().value();
                arrive_by.set(v == "arrive");
            })
        };
        let on_time = {
            let departure_time = departure_time.clone();
            Callback::from(move |e: InputEvent| {
                departure_time.set(e.target_unchecked_into::<HtmlInputElement>().value());
            })
        };

        html! {
            <div
                id="panel-routes"
                role="tabpanel"
                aria-labelledby="tab-routes"
                class="left-tab-panel routes-tab-panel"
            >
                <div class="search-container">
                    <h1 class="search-title">{ "HSL Route Planner" }</h1>

                    <div class="input-group">
                        <label for="from-input">{ "From" }</label>
                        <input
                            id="from-input"
                            type="text"
                            value={(*geo.from_input).clone()}
                            oninput={on_from_input}
                            placeholder="Enter address or click map"
                            aria-label="From location address"
                            class={classes!((*geo.from_error).then_some("input-error"))}
                        />
                    </div>

                    <div class="swap-locations-row">
                        <button
                            type="button"
                            class="swap-locations-btn"
                            aria-label="Swap from and to locations"
                            onclick={on_swap}
                        >
                            { "⇅" }
                        </button>
                    </div>

                    <div class="input-group">
                        <label for="to-input">{ "To" }</label>
                        <input
                            id="to-input"
                            type="text"
                            value={(*geo.to_input).clone()}
                            oninput={on_to_input}
                            placeholder="Enter address or click map"
                            aria-label="To location address"
                            class={classes!((*geo.to_error).then_some("input-error"))}
                        />
                    </div>

                    <div class="input-group">
                        <label for="time-type-select">{ "Time" }</label>
                        <div class="time-row">
                            <select
                                id="time-type-select"
                                aria-label="Journey time type"
                                onchange={on_time_type}
                            >
                                <option value="depart" selected={!*arrive_by}>{ "Depart at" }</option>
                                <option value="arrive" selected={*arrive_by}>{ "Arrive by" }</option>
                            </select>
                            <input
                                id="departure-time"
                                type="datetime-local"
                                value={(*departure_time).clone()}
                                oninput={on_time}
                                aria-label="Departure or arrival time"
                            />
                        </div>
                    </div>

                    if let Some(err) = &search.error {
                        <p class="search-error" role="alert">{ err.clone() }</p>
                    }
                    if search.loading {
                        <p class="search-loading">{ "Loading routes..." }</p>
                    }

                    <p class="search-tip">
                        { "Click map to set start/end points, or type an address." }
                    </p>
                </div>

                <RouteList
                    routes={search.routes.clone()}
                    selected_ids={search.selected_route_indices.clone()}
                    on_toggle_route={search.toggle_route_selection.clone()}
                />
            </div>
        }
    };

    // ---- settings panel ---------------------------------------------------
    let settings_panel = {
        let s = &local.settings;
        html! {
            <div
                id="panel-settings"
                role="tabpanel"
                aria-labelledby="tab-settings"
                class="left-tab-panel"
            >
                <section class="settings-section">
                    <h2 class="left-panel-title">{ "Transport Types" }</h2>
                    <TransportModeControl
                        selected_modes={local.transport_modes.clone()}
                        on_mode_toggle={local.handle_mode_toggle.clone()}
                        modes_show_all_lines={local.modes_show_all_lines.clone()}
                        on_toggle_show_all_lines={local.handle_toggle_show_all_lines.clone()}
                        is_tauri={IS_TAURI}
                    />
                </section>

                <section class="settings-section">
                    <h2 class="left-panel-title">{ "Route Display" }</h2>
                    <div class="feature-list">
                        { setting_option(
                            "Show extended stops (one before and one after each transit leg)",
                            s.show_extended_stops,
                            SettingKey::ShowExtendedStops,
                            &on_setting_toggle,
                        ) }
                        { setting_option(
                            "Show each stop on the route",
                            s.show_each_stop_on_route,
                            SettingKey::ShowEachStopOnRoute,
                            &on_setting_toggle,
                        ) }
                        { setting_option(
                            "Draw full route lines for all results",
                            s.draw_all_routes,
                            SettingKey::DrawAllRoutes,
                            &on_setting_toggle,
                        ) }
                        { setting_option(
                            "Show all stops for selected transport types",
                            s.show_all_stops_for_selected_transports,
                            SettingKey::ShowAllStopsForSelectedTransports,
                            &on_setting_toggle,
                        ) }
                    </div>
                </section>
            </div>
        }
    };

    // ---- about panel ------------------------------------------------------
    let about_panel = html! {
        <div
            id="panel-about"
            role="tabpanel"
            aria-labelledby="tab-about"
            class="left-tab-panel"
        >
            <section class="settings-section">
                <h2 class="left-panel-title">{ "Dataset Metadata" }</h2>
                if let Some(err) = &build_info.error {
                    <p class="search-error" role="alert">{ err.clone() }</p>
                }
                if build_info.loading {
                    <p class="search-loading">{ "Loading dataset stats..." }</p>
                }
                if let Some(info) = &build_info.data {
                    <dl class="stats-list about-list">
                        <div class="stats-row"><dt>{ "Stops" }</dt><dd>{ info.stops }</dd></div>
                        <div class="stats-row"><dt>{ "Routes" }</dt><dd>{ info.routes }</dd></div>
                        <div class="stats-row"><dt>{ "Shapes" }</dt><dd>{ info.shapes }</dd></div>
                        <div class="stats-row">
                            <dt>{ "Stop-route links" }</dt><dd>{ info.stop_routes }</dd>
                        </div>
                    </dl>
                }
            </section>

            <section class="settings-section">
                <h2 class="left-panel-title">{ "Cache, Memory & Runtime" }</h2>
                <StatsPanel is_active={*nav.active == Tab::About} />
            </section>
        </div>
    };

    // ---- layout -----------------------------------------------------------
    let left = html! {
        <div class="left-pane-content">
            <div
                class="left-tabs"
                role="tablist"
                aria-label="Route planner sections"
                aria-orientation="horizontal"
            >
                { for tab_buttons }
            </div>
            { match *nav.active {
                Tab::Routes => routes_panel,
                Tab::Settings => settings_panel,
                Tab::About => about_panel,
            } }
        </div>
    };

    let right = html! {
        <MapComponent
            from_loc={geo.from_loc.clone()}
            to_loc={geo.to_loc.clone()}
            routes={search.routes.clone()}
            selected_route_indices={search.selected_route_indices.clone()}
            show_extended_stops={local.settings.show_extended_stops}
            show_each_stop_on_route={local.settings.show_each_stop_on_route}
            show_all_stops_for_selected_transports={local.settings.show_all_stops_for_selected_transports}
            transport_modes={local.transport_modes.clone()}
            modes_show_all_lines={local.modes_show_all_lines.clone()}
            on_set_from={on_set_from}
            on_set_to={geo.handle_set_to.clone()}
            on_route_click={search.toggle_route_selection.clone()}
        />
    };

    html! { <SplitPane {left} {right} /> }
}
