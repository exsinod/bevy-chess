use bevy::{
    app::{App, Plugin, Update},
    camera::Camera,
    ecs::{
        message::MessageReader,
        name::Name,
        query::{With, Without},
        system::{Query, Res, ResMut, Single},
    },
    log::info,
    math::Vec3,
    picking::events::{DragEnd, Pointer},
    transform::components::{GlobalTransform, Transform},
};

use crate::{
    GameState,
    board::components::{Occupied, Piece, Position, Tile},
};

pub struct RelocatorPlugin;

impl Plugin for RelocatorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, relocate);
    }
}

fn relocate(
    mut reader: MessageReader<Pointer<DragEnd>>,
    mut pieces: Query<&mut Transform, (With<Piece>, Without<Tile>)>,
    mut tiles: Query<(&Name, &Position), (With<Tile>, Without<Piece>)>,
    mut names: Query<&mut Name, With<Piece>>,
    mut gamestate: ResMut<GameState>,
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
        let mut reset_piece = false;
        let mut clear_tile = false;
        let mut new_name = Name::new("A4");
        if let Ok(pos) = camera.viewport_to_world_2d(camera_transform, ev.pointer_location.position)
        {
            for (tile_name, tile_pos) in &mut tiles {
                if tile_pos.contains(&pos) {
                    if is_valid(&gamestate, tile_name) {
                        *piece =
                            piece.with_translation(Vec3::new(tile_pos.0, tile_pos.1 + 40., 99.));
                        new_name = tile_name.clone();
                        for tile in &mut gamestate.board {
                            info!(
                                "{:?}: {:?} : {:?} : {}",
                                tile.name, tile.start_point, tile.color, tile.occupied
                            );
                            if tile.name.as_str().eq(tile_name.as_str()) {
                                tile.occupied = true;
                                clear_tile = true;
                            }
                        }
                    } else {
                        reset_piece = true;
                    }
                    break;
                }
            }
        }
        if reset_piece {
            for (tile_name, tile_pos) in &mut tiles {
                if tile_name.eq(&piece_name) {
                    *piece = piece.with_translation(Vec3::new(tile_pos.0, tile_pos.1 + 40., 99.));
                }
            }
        }
        if clear_tile {
            for (tile_name, _) in &mut tiles {
                for tile in &mut gamestate.board {
                    if tile_name.eq(&piece_name) {
                        *piece_name = new_name.clone();
                        tile.occupied = false;
                    }
                }
            }
        }
    }
}

fn is_valid(state: &ResMut<GameState>, drop_at: &str) -> bool {
    let mut valid = false;
    for tile in &state.board {
        if tile.name.eq(drop_at) {
            valid = !tile.occupied;
        }
    }
    valid
}
