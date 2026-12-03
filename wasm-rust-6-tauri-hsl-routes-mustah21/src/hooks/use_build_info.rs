use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::tauri::invoke_tauri;
use crate::types::BuildInfo;

#[derive(Clone, PartialEq, Debug)]
pub struct BuildInfoState {
    pub data: Option<BuildInfo>,
    pub error: Option<String>,
    pub loading: bool,
}

/// Loads dataset stats the first time the About tab becomes active.
#[hook]
pub fn use_build_info(about_active: bool) -> BuildInfoState {
    let data = use_state(|| None::<BuildInfo>);
    let error = use_state(|| None::<String>);
    let loading = use_state(|| false);

    {
        let (data, error, loading) = (data.clone(), error.clone(), loading.clone());
        use_effect_with(about_active, move |&active| {
            if active && data.is_none() && !*loading {
                loading.set(true);
                error.set(None);
                spawn_local(async move {
                    match invoke_tauri::<BuildInfo>("get_dataset_stats", ()).await {
                        Ok(info) => data.set(Some(info)),
                        Err(err) => error.set(Some(format!("Failed to load dataset stats: {err}"))),
                    }
                    loading.set(false);
                });
            }
            || ()
        });
    }

    BuildInfoState {
        data: (*data).clone(),
        error: (*error).clone(),
        loading: *loading,
    }
}
