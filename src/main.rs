mod board;
mod game;
mod hover;

use crate::board::board_plugin::BoardPlugin;
use crate::board::components::{Board, BoardTile, Color, Position};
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
        .insert_resource(GameState::init())
        .init_resource::<Messages<Hover>>()
        .run();
}
#[derive(Default, Resource)]
pub struct GameState {
    pub board: Board,
}

impl GameState {
    fn init() -> Self {
        let mut gamestate: GameState = GameState::default();
        let max_tiles = 8;
        let tile_dimension = Vec3::splat(64.);
        let total_width = tile_dimension.x * max_tiles as f32;
        let abs_start = -(total_width / 2.);
        for xi in 0..max_tiles {
            let x = abs_start + (xi as f32 * tile_dimension.x);
            for yi in 0..max_tiles {
                let y = abs_start + (yi as f32 * tile_dimension.y);
                let color = if (xi + yi) % 2 == 0 {
                    bevy::color::Color::BLACK
                } else {
                    bevy::color::Color::WHITE
                };
                let board_tile = BoardTile {
                    name: format!("{}{}", (b'A' + xi) as char, yi + 1),
                    start_point: Position(x, y),
                    color: Color(color),
                    occupied: false,
                };
                gamestate.board.push(board_tile);
            }
        }
        gamestate
    }
}
