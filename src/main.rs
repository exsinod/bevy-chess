mod board;
mod game;
mod hover;

use crate::board::board_plugin::BoardPlugin;
use crate::game::relocator_plugin::RelocatorPlugin;
use crate::hover::drag_plugin::DragPlugin;
use crate::hover::hover_plugin::{Hover, HoverPlugin};
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            BoardPlugin,
            HoverPlugin,
            DragPlugin,
            MeshPickingPlugin,
            RelocatorPlugin,
        ))
        .init_resource::<Messages<Hover>>()
        .run();
}
