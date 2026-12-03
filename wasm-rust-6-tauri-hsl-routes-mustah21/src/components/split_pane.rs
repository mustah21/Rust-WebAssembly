use gloo_events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{Element, MouseEvent as WebMouseEvent};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SplitPaneProps {
    pub left: Html,
    pub right: Html,
    #[prop_or(AttrValue::Static("splitRatio"))]
    pub storage_key: AttrValue,
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[function_component(SplitPane)]
pub fn split_pane(props: &SplitPaneProps) -> Html {
    let left_width = use_state(|| 50.0_f64);
    let is_dragging = use_state(|| false);
    let container_ref = use_node_ref();
    // Always holds the latest width so mouse-up can persist it.
    let latest = use_mut_ref(|| 50.0_f64);

    // Restore the saved ratio.
    {
        let left_width = left_width.clone();
        let latest = latest.clone();
        use_effect_with(props.storage_key.clone(), move |key| {
            let saved = local_storage()
                .and_then(|s| s.get_item(key).ok().flatten())
                .and_then(|v| v.parse::<f64>().ok());
            if let Some(w) = saved {
                left_width.set(w);
                *latest.borrow_mut() = w;
            }
            || ()
        });
    }

    // Window listeners exist only while dragging.
    {
        let container_ref = container_ref.clone();
        let left_width = left_width.clone();
        let is_dragging_handle = is_dragging.clone();
        let storage_key = props.storage_key.clone();
        use_effect_with(*is_dragging, move |&dragging| {
            let mut listeners = Vec::new();
            if dragging {
                if let Some(window) = web_sys::window() {
                    let latest_move = latest.clone();
                    listeners.push(EventListener::new(&window, "mousemove", move |e| {
                        let Some(e) = e.dyn_ref::<WebMouseEvent>() else {
                            return;
                        };
                        let Some(container) = container_ref.cast::<Element>() else {
                            return;
                        };
                        let rect = container.get_bounding_client_rect();
                        let new_width =
                            (f64::from(e.client_x()) - rect.left()) / rect.width() * 100.0;
                        if new_width > 20.0 && new_width < 80.0 {
                            left_width.set(new_width);
                            *latest_move.borrow_mut() = new_width;
                        }
                    }));
                    listeners.push(EventListener::new(&window, "mouseup", move |_| {
                        is_dragging_handle.set(false);
                        if let Some(storage) = local_storage() {
                            let _ = storage.set_item(&storage_key, &latest.borrow().to_string());
                        }
                    }));
                }
            }
            move || drop(listeners)
        });
    }

    let on_mouse_down = {
        let is_dragging = is_dragging.clone();
        Callback::from(move |_: MouseEvent| is_dragging.set(true))
    };

    html! {
        <div class="app-container" ref={container_ref}>
            <div class="sidebar" style={format!("width: {}%;", *left_width)}>
                { props.left.clone() }
            </div>

            <div
                class={classes!("resizer", (*is_dragging).then_some("active"))}
                onmousedown={on_mouse_down}
                role="separator"
                aria-valuenow={(left_width.round() as i64).to_string()}
                aria-label="Resize panel"
                tabindex="0"
            />

            <div class="map-container" style={format!("width: {}%;", 100.0 - *left_width)}>
                { props.right.clone() }
            </div>
        </div>
    }
}
