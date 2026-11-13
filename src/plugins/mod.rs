use bevy::prelude::*;

pub(crate) mod bird;
#[cfg(debug_assertions)]
pub(crate) mod debug;
pub(crate) mod physics;
pub(crate) mod pipe;
pub(crate) mod ui;

pub(crate) fn load_all(app: &mut App) {
    app.add_plugins((
        bird::plugin,
        physics::plugin,
        pipe::plugin,
        #[cfg(debug_assertions)]
        debug::plugin,
        ui::plugin,
    ));
}
