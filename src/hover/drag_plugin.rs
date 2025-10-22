use bevy::prelude::*;

use crate::{
    board::components::{Piece, Position, Tile},
    hover::hover_plugin::{Hover, HoverType},
};

#[derive(Component, Debug, Clone, Copy)]
struct DragOffset(Vec2);

pub struct DragPlugin;

impl Plugin for DragPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (cache_drag_offset, dragging, clear_drag_offset, clear_hover).chain(),
        );
    }
}
fn cache_drag_offset(
    mut reader: MessageReader<Pointer<DragStart>>,
    mut commands: Commands,
    pieces: Query<&GlobalTransform, With<Piece>>,
    camera_query: Single<(&Camera, &GlobalTransform)>,
) {
    let (camera, camera_transform) = *camera_query;
    for ev in reader.read() {
        let Ok(piece_gt) = pieces.get(ev.entity) else {
            return;
        };
        if let Ok(cursor_world) =
            camera.viewport_to_world_2d(camera_transform, ev.pointer_location.position)
        {
            let piece_world = piece_gt.translation().truncate();
            let offset = piece_world - cursor_world;
            commands.entity(ev.entity).insert(DragOffset(offset));
        }
    }
}

fn dragging(
    mut writer: MessageWriter<Hover>,
    mut reader: MessageReader<Pointer<Drag>>,
    mut pieces: Query<(&mut Transform, &DragOffset), (With<Piece>, Without<Tile>)>,
    tiles: Query<(&Name, &Position), (With<Tile>, Without<Piece>)>,
    camera_query: Single<(&Camera, &GlobalTransform)>,
) {
    for ev in reader.read() {
        let Ok((mut piece, DragOffset(offset))) = pieces.get_mut(ev.entity) else {
            return;
        };
        let (camera, camera_transform) = *camera_query;
        if let Ok(pos) = camera.viewport_to_world_2d(camera_transform, ev.pointer_location.position)
        {
            *piece = piece.with_translation(Vec3::new(pos.x + offset.x, pos.y + offset.y, 99.));
            for (name, tile_pos) in tiles {
                if pos.x > tile_pos.0 - 32.
                    && pos.y > tile_pos.1 - 32.
                    && pos.x < tile_pos.0 + 32.
                    && pos.y < tile_pos.1 + 32.
                {
                    writer.write(Hover(name.clone(), HoverType::Moving));
                }
            }
        }
    }
}

fn clear_hover(
    mut writer: MessageWriter<Hover>,
    mut reader: MessageReader<Pointer<DragEnd>>,
    mut pieces: Query<&Name, (With<Piece>, Without<Tile>)>,
) {
    for ev in reader.read() {
        if let Ok(name) = pieces.get_mut(ev.entity) {
            writer.write(Hover(name.clone(), HoverType::Normal));
        }
    }
}
fn clear_drag_offset(mut reader: MessageReader<Pointer<DragEnd>>, mut commands: Commands) {
    for ev in reader.read() {
        commands.entity(ev.entity).remove::<DragOffset>();
    }
}
