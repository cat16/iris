use iris::prelude::*;

fn main() {
    DefaultApp::<State>::run();
}

#[derive(DefaultUiState)]
struct State {
    ui_state: DefaultUiState,
}

impl DefaultAppState for State {
    fn new(
        mut ui_state: DefaultUiState,
        rsc: &mut DefaultRsc<Self>,
        _: Proxy<Self::Event>,
    ) -> Self {
        rect(Color::RED).set_root(rsc, &mut ui_state);
        Self { ui_state }
    }
}
