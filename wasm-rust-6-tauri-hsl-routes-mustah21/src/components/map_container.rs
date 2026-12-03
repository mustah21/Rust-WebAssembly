//! Presentational element that Leaflet mounts into.
//! `forwardRef` becomes a `NodeRef` prop in Yew.

use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MapContainerProps {
    pub node_ref: NodeRef,
}

#[function_component(MapContainer)]
pub fn map_container(props: &MapContainerProps) -> Html {
    html! { <div ref={props.node_ref.clone()} class="leaflet-mount" /> }
}
