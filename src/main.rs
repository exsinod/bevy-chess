mod board;
mod mouse;

use crate::board::board_plugin::BoardPlugin;
use crate::mouse::drag_plugin::DragPlugin;
use crate::mouse::hover_plugin::HoverPlugin;
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, BoardPlugin, HoverPlugin, DragPlugin))
        .run();
}
