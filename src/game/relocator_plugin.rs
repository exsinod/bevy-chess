use bevy::prelude::*;

use crate::board::components::{HighLight, Piece, Position, Tile};

pub struct RelocatorPlugin;

impl Plugin for RelocatorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, relocate);
    }
}

fn relocate(
    mut reader: MessageReader<Pointer<DragEnd>>,
    mut pieces: Query<&mut Transform, (With<Piece>, Without<Tile>)>,
    tiles: Query<(&Name, &Position), (With<Tile>, Without<Piece>)>,
    mut names: Query<&mut Name, With<Piece>>,
    camera_query: Single<(&Camera, &GlobalTransform)>,
) {
    for ev in reader.read() {
        let Ok(mut piece) = pieces.get_mut(ev.entity) else {
            return;
        };
        let Ok(mut piece_name) = names.get_mut(ev.entity) else {
            return;
        };
        let (camera, camera_transform) = *camera_query;
        if let Ok(pos) = camera.viewport_to_world_2d(camera_transform, ev.pointer_location.position)
        {
            for (tile_name, tile_pos) in tiles {
                if pos.x > tile_pos.0 - 32.
                    && pos.y > tile_pos.1 - 32.
                    && pos.x < tile_pos.0 + 32.
                    && pos.y < tile_pos.1 + 32.
                {
                    *piece = piece.with_translation(Vec3::new(tile_pos.0, tile_pos.1 + 40., 99.));
                    *piece_name = tile_name.clone();
                }
            }
        }
    }
}
