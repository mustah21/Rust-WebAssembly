use yew::prelude::*;

use crate::constants::TRANSPORT_MODES;

#[derive(Properties, PartialEq)]
pub struct TransportModeControlProps {
    pub selected_modes: Vec<String>,
    pub on_mode_toggle: Callback<String>,
    pub modes_show_all_lines: Vec<String>,
    pub on_toggle_show_all_lines: Callback<String>,
    pub is_tauri: bool,
}

#[function_component(TransportModeControl)]
pub fn transport_mode_control(props: &TransportModeControlProps) -> Html {
    html! {
        <div class="transport-mode-list">
            { for TRANSPORT_MODES.iter().map(|mode| {
                let id = mode.id;
                let on_toggle = {
                    let cb = props.on_mode_toggle.clone();
                    Callback::from(move |_: Event| cb.emit(id.to_string()))
                };
                let on_toggle_all = {
                    let cb = props.on_toggle_show_all_lines.clone();
                    let is_tauri = props.is_tauri;
                    Callback::from(move |_: Event| {
                        if is_tauri {
                            cb.emit(id.to_string());
                        }
                    })
                };
                let title = if props.is_tauri {
                    format!("Show all {} lines on map", mode.label)
                } else {
                    format!("Available only in desktop app (Tauri) for {}", mode.label)
                };
                let aria = if props.is_tauri {
                    format!("Show all {} lines on map", mode.label)
                } else {
                    format!("Show all {} lines is available only in desktop app", mode.label)
                };

                html! {
                    <div key={id} class="transport-mode-row">
                        <label class="transport-mode-option">
                            <input
                                type="checkbox"
                                checked={props.selected_modes.iter().any(|m| m == id)}
                                onchange={on_toggle}
                                aria-label={format!("Toggle {}", mode.label)}
                            />
                            <span class="mode-icon" role="img" aria-hidden="true">{ mode.icon }</span>
                            <span class="mode-label">{ mode.label }</span>
                        </label>
                        if id != "WALK" {
                            <label class="mode-show-all-label" {title}>
                                <input
                                    type="checkbox"
                                    class="mode-show-all-checkbox"
                                    checked={props.is_tauri && props.modes_show_all_lines.iter().any(|m| m == id)}
                                    onchange={on_toggle_all}
                                    disabled={!props.is_tauri}
                                    aria-label={aria}
                                />
                                <span class="mode-show-all-text">{ "All lines" }</span>
                            </label>
                        }
                    </div>
                }
            }) }
        </div>
    }
}
