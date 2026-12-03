use std::{cell::Cell, rc::Rc};

use gloo_timers::callback::Interval;
use js_sys::Reflect;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::config::IS_TAURI;
use crate::tauri::invoke_tauri;

#[derive(Clone, PartialEq, Deserialize)]
struct HttpStats {
    estimated_bytes: f64,
    entries: u64,
}

#[derive(Clone, PartialEq, Deserialize)]
struct TileStats {
    hits: u64,
    misses: u64,
    total_entries: u64,
    total_bytes: f64,
    evictions: u64,
}

fn format_bytes(bytes: f64) -> String {
    if bytes <= 0.0 {
        return "0 B".into();
    }
    const SIZES: [&str; 4] = ["B", "KB", "MB", "GB"];
    let i = ((bytes.ln() / 1024_f64.ln()).floor().max(0.0) as usize).min(SIZES.len() - 1);
    let value = (bytes / 1024_f64.powi(i as i32) * 100.0).round() / 100.0;
    format!("{value} {}", SIZES[i])
}

/// `performance.memory.usedJSHeapSize` (non-standard; absent in some webviews).
fn used_js_heap() -> Option<f64> {
    let perf = web_sys::window()?.performance()?;
    let memory = Reflect::get(&perf, &"memory".into()).ok()?;
    if memory.is_undefined() {
        return None;
    }
    Reflect::get(&memory, &"usedJSHeapSize".into())
        .ok()?
        .as_f64()
}

#[derive(Clone)]
struct StatsHandles {
    http: UseStateHandle<Option<HttpStats>>,
    tile: UseStateHandle<Option<TileStats>>,
    memory: UseStateHandle<f64>,
    error: UseStateHandle<Option<String>>,
}

async fn refresh_tile_stats(h: &StatsHandles) {
    match invoke_tauri::<TileStats>("get_tile_cache_stats", ()).await {
        Ok(stats) => h.tile.set(Some(stats)),
        Err(e) => h.error.set(Some(format!("Failed to load tile stats: {e}"))),
    }
}

async fn refresh_all(h: StatsHandles, cancelled: Rc<Cell<bool>>) {
    if cancelled.get() {
        return;
    }
    let http = invoke_tauri::<HttpStats>("get_cache_stats", ()).await;
    let tile = invoke_tauri::<TileStats>("get_tile_cache_stats", ()).await;
    if cancelled.get() {
        return;
    }
    match http.and_then(|s| tile.map(|t| (s, t))) {
        Ok((s, t)) => {
            h.http.set(Some(s));
            h.tile.set(Some(t));
        }
        Err(e) => h.error.set(Some(format!("Failed to refresh stats: {e}"))),
    }
    if let Some(bytes) = used_js_heap() {
        h.memory.set(bytes);
    }
}

#[derive(Properties, PartialEq)]
pub struct StatsPanelProps {
    #[prop_or(true)]
    pub is_active: bool,
}

#[function_component(StatsPanel)]
pub fn stats_panel(props: &StatsPanelProps) -> Html {
    let handles = StatsHandles {
        http: use_state(|| None),
        tile: use_state(|| None),
        memory: use_state(|| 0.0),
        error: use_state(|| None),
    };
    let tile_loading = use_state(|| false);

    // Poll every 2 s while the tab is active; reset transient state otherwise.
    {
        let h = handles.clone();
        let tile_loading = tile_loading.clone();
        use_effect_with(props.is_active, move |&active| {
            let cancelled = Rc::new(Cell::new(false));
            let mut interval = None;
            if active {
                let tick = {
                    let h = h.clone();
                    let cancelled = cancelled.clone();
                    move || spawn_local(refresh_all(h.clone(), cancelled.clone()))
                };
                tick();
                interval = Some(Interval::new(2000, tick));
            } else {
                tile_loading.set(false);
                h.error.set(None);
            }
            move || {
                cancelled.set(true);
                drop(interval);
            }
        });
    }

    let clear_http = {
        let error = handles.error.clone();
        Callback::from(move |_: MouseEvent| {
            let error = error.clone();
            error.set(None);
            spawn_local(async move {
                if let Err(e) = invoke_tauri::<()>("clear_cache", ()).await {
                    error.set(Some(format!("Failed to clear HTTP cache: {e}")));
                }
            });
        })
    };

    let clear_tile = {
        let h = handles.clone();
        let tile_loading = tile_loading.clone();
        Callback::from(move |_: MouseEvent| {
            let (h, tile_loading) = (h.clone(), tile_loading.clone());
            tile_loading.set(true);
            h.error.set(None);
            spawn_local(async move {
                match invoke_tauri::<()>("clear_tile_cache", ()).await {
                    Ok(()) => refresh_tile_stats(&h).await,
                    Err(e) => h
                        .error
                        .set(Some(format!("Failed to clear tile cache: {e}"))),
                }
                tile_loading.set(false);
            });
        })
    };

    let clear_all = {
        let h = handles.clone();
        let tile_loading = tile_loading.clone();
        Callback::from(move |_: MouseEvent| {
            let (h, tile_loading) = (h.clone(), tile_loading.clone());
            tile_loading.set(true);
            h.error.set(None);
            spawn_local(async move {
                let cleared = async {
                    invoke_tauri::<()>("clear_tile_cache", ()).await?;
                    invoke_tauri::<()>("clear_cache", ()).await
                }
                .await;
                match cleared {
                    Ok(()) => refresh_tile_stats(&h).await,
                    Err(e) => h.error.set(Some(format!("Failed to clear caches: {e}"))),
                }
                tile_loading.set(false);
            });
        })
    };

    let hit_rate = handles.tile.as_ref().map(|t| {
        let total = (t.hits + t.misses).max(1) as f64;
        (t.hits as f64 / total * 100.0).round() as u64
    });

    let map_tiles_source = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.body())
        .and_then(|b| b.get_attribute("data-map-tiles-source"))
        .unwrap_or_else(|| "Unknown".to_string());

    html! {
        <div class="stats-panel">
            if let Some(err) = &*handles.error {
                <p class="stats-error" role="alert">{ err.clone() }</p>
            }

            <section class="stats-section">
                <h4 class="stats-section-title">{ "Runtime" }</h4>
                <dl class="stats-list">
                    <div class="stats-row">
                        <dt>{ "Mode" }</dt>
                        <dd>{ if IS_TAURI { "Tauri desktop" } else { "Web browser" } }</dd>
                    </div>
                    <div class="stats-row">
                        <dt>{ "Map tiles" }</dt>
                        <dd>{ map_tiles_source }</dd>
                    </div>
                </dl>
            </section>

            <section class="stats-section">
                <h4 class="stats-section-title">{ "Memory" }</h4>
                <dl class="stats-list">
                    <div class="stats-row">
                        <dt>{ "App" }</dt>
                        <dd>{ format_bytes(*handles.memory) }</dd>
                    </div>
                    if let Some(http) = &*handles.http {
                        <div class="stats-row">
                            <dt>{ "HTTP cache" }</dt>
                            <dd>{ format_bytes(http.estimated_bytes) }</dd>
                        </div>
                        <div class="stats-row">
                            <dt>{ "HTTP entries" }</dt>
                            <dd>{ http.entries }</dd>
                        </div>
                        <div class="stats-row stats-total">
                            <dt>{ "Total" }</dt>
                            <dd>{ format_bytes(*handles.memory + http.estimated_bytes) }</dd>
                        </div>
                    }
                </dl>
                <button class="stats-btn" onclick={clear_http}>{ "Clear HTTP Cache" }</button>
            </section>

            <section class="stats-section">
                <h4 class="stats-section-title">{ "Tile Cache" }</h4>
                if let Some(tile) = &*handles.tile {
                    <dl class="stats-list">
                        <div class="stats-row">
                            <dt>{ "Entries" }</dt><dd>{ tile.total_entries }</dd>
                        </div>
                        <div class="stats-row">
                            <dt>{ "Size" }</dt><dd>{ format_bytes(tile.total_bytes) }</dd>
                        </div>
                        <div class="stats-row">
                            <dt>{ "Hit rate" }</dt><dd>{ format!("{}%", hit_rate.unwrap_or(0)) }</dd>
                        </div>
                        <div class="stats-row">
                            <dt>{ "Evictions" }</dt><dd>{ tile.evictions }</dd>
                        </div>
                    </dl>
                    <button class="stats-btn" onclick={clear_tile} disabled={*tile_loading}>
                        { "Clear Tile Cache" }
                    </button>
                } else {
                    <p class="search-loading">{ "Loading tile stats…" }</p>
                }
            </section>

            <button
                class="stats-btn stats-btn-danger"
                onclick={clear_all}
                disabled={*tile_loading}
            >
                { "Clear All Caches" }
            </button>
        </div>
    }
}
