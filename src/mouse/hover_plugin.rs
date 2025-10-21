use bevy::prelude::*;

use crate::board::components::{HighLight, Piece, Tile};

pub struct HoverPlugin;

impl Plugin for HoverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, hover_border);
    }
}

fn hover_border(
    mut reader: MessageReader<Pointer<Over>>,
    query: Query<(&mut Transform, &Name), With<Tile>>,
    query_piece: Query<&Name, With<Piece>>,
    mut query_border: Query<(&mut Visibility, &Name), With<HighLight>>,
) {
    let mut read = reader.read();
    let Some(next) = read.next() else { return };
    for (mut vis, _) in &mut query_border {
        *vis = Visibility::Hidden;
    }
    let tile_name = query_piece.get(next.entity);
    if let Ok(tile_name) = tile_name {
        for (mut transform, name) in query {
            if name.as_str() == tile_name.as_str() {
                let translation = transform.translation.with_z(2.);
                *transform = transform.with_translation(translation);
            } else {
                let translation = transform.translation.with_z(0.);
                *transform = transform.with_translation(translation);
            }
        }
        for (mut vis, name) in query_border {
            if name.as_str() == tile_name.as_str() {
                if vis.eq(&Visibility::Hidden) {
                    *vis = Visibility::Visible;
                }
            } else if vis.eq(&Visibility::Visible) {
                *vis = Visibility::Hidden;
            }
        }
    }
}
