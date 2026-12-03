mod app;
mod minimax;

use app::App;

fn main() {
    yew::Renderer::<App>::new().render();
}
