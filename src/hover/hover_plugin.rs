use bevy::prelude::*;

use crate::board::components::{HighLight, Piece, Tile};

pub struct HoverPlugin;

impl Plugin for HoverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (listen_to_hover, hover_tile, hover_piece).chain());
    }
}

fn hover_piece(
    mut writer: MessageWriter<Hover>,
    mut reader: MessageReader<Pointer<Over>>,
    tiles: Query<&Name, With<Tile>>,
    pieces: Query<&Name, With<Piece>>,
) {
    let mut read = reader.read();
    let Some(next) = read.next() else { return };
    let tile_name = pieces.get(next.entity);
    if let Ok(tile_name) = tile_name {
        for name in tiles.iter() {
            if name.as_str() == tile_name.as_str() {
                writer.write(Hover(name.clone(), HoverType::Normal));
            }
        }
    }
}

fn hover_tile(
    mut writer: MessageWriter<Hover>,
    mut reader: MessageReader<Pointer<Over>>,
    tiles: Query<&Name, With<Tile>>,
) {
    for ev in reader.read() {
        let Ok(name) = tiles.get(ev.entity) else {
            return;
        };
        for tile_name in tiles {
            if name.eq(tile_name) {
                writer.write(Hover(tile_name.clone(), HoverType::Normal));
            }
        }
    }
}

#[derive(PartialEq)]
pub enum HoverType {
    Normal,
    Moving,
}
#[derive(Message)]
pub struct Hover(pub Name, pub HoverType);

fn listen_to_hover(
    mut ev_reader: MessageReader<Hover>,
    mut tiles: Query<(&mut Transform, &Name), (With<Tile>, Without<HighLight>)>,
    mut highlights: Query<
        (&mut Visibility, &Name, &MeshMaterial2d<ColorMaterial>),
        With<HighLight>,
    >,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for ev in ev_reader.read() {
        for (mut transform, _) in tiles.iter_mut() {
            let translation = transform.translation.with_z(0.);
            *transform = transform.with_translation(translation);
        }
        for (mut vis, _, _) in highlights.iter_mut() {
            *vis = Visibility::Hidden;
        }
        let Some((mut transform, _)) = tiles.iter_mut().find(|tile| tile.1.eq(&ev.0)) else {
            return;
        };
        let Some((mut vis, _, mat)) = highlights
            .iter_mut()
            .find(|highlight| highlight.1.eq(&ev.0))
        else {
            return;
        };
        let Some(mat) = materials.get_mut(mat) else {
            return;
        };
        match ev.1 {
            HoverType::Moving => {
                *vis = Visibility::Visible;
                mat.color = Color::linear_rgb(0., 0.5, 0.5);
                let translation = transform.translation.with_z(2.);
                *transform = transform.with_translation(translation);
            }
            HoverType::Normal => {
                *vis = Visibility::Visible;
                mat.color = Color::linear_rgb(0., 1., 0.);
                let translation = transform.translation.with_z(2.);
                *transform = transform.with_translation(translation);
            }
        }
    }
}
