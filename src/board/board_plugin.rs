use crate::{
    GameState,
    board::components::{Board, BoardTile, Color, HighLight, Occupied, Piece, Position, Tile},
};
use bevy::prelude::*;

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    asset_server: Res<AssetServer>,
    gamestate: ResMut<GameState>,
) {
    commands.spawn((Camera2d, SpritePickingCamera));

    draw_board(
        &mut commands,
        &mut meshes,
        &mut materials,
        &asset_server,
        gamestate,
    );
}

fn draw_board(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    asset_server: &Res<AssetServer>,
    mut gamestate: ResMut<GameState>,
) {
    let tile_dimension = Vec3::splat(64.);
    for tile in &mut gamestate.board {
        let x = tile.start_point.0;
        let y = tile.start_point.1;
        let color = tile.color.0;
        let transform = Transform::from_xyz(x, y + 40., 5.);
        let tile_name = tile.name.to_string();
        let tile_name_str = tile_name.as_str();
        if tile_name_str.ends_with("1") || tile_name_str.ends_with("2") {
            tile.occupied = true;
        }
        match tile_name_str {
            "A2" | "B2" | "C2" | "D2" | "E2" | "F2" | "G2" | "H2" => {
                commands.spawn((
                    Name::new(tile_name),
                    Pickable::default(),
                    Piece,
                    Sprite::from_image(asset_server.load("pawn.png")),
                    Transform::from_xyz(x, y + 40., 4.),
                ));
            }
            "A1" | "H1" => {
                commands.spawn((
                    Name::new(tile_name),
                    Pickable::default(),
                    Piece,
                    Sprite::from_image(asset_server.load("tower.png")),
                    transform,
                ));
            }
            "B1" | "G1" => {
                commands.spawn((
                    Name::new(tile_name),
                    Pickable::default(),
                    Piece,
                    Sprite::from_image(asset_server.load("horse.png")),
                    transform,
                ));
            }
            "C1" | "F1" => {
                commands.spawn((
                    Name::new(tile_name),
                    Pickable::default(),
                    Piece,
                    Sprite::from_image(asset_server.load("runner.png")),
                    transform,
                ));
            }
            "D1" => {
                commands.spawn((
                    Name::new(tile_name),
                    Pickable::default(),
                    Piece,
                    Sprite::from_image(asset_server.load("king.png")),
                    transform,
                ));
            }
            "E1" => {
                commands.spawn((
                    Name::new(tile_name),
                    Pickable::default(),
                    Piece,
                    Sprite::from_image(asset_server.load("queen.png")),
                    transform,
                ));
            }
            _ => {}
        }
        let name = tile.name.to_string();
        commands.spawn((
            Tile,
            Pickable::default(),
            Name::new(name.to_string()),
            Position(x, y),
            Mesh2d(meshes.add(Rectangle::default())),
            MeshMaterial2d(materials.add(color)),
            Transform::default()
                .with_translation(Vec3::from_array([x, y, 0.]))
                .with_scale(tile_dimension),
        ));
        commands.spawn((
            Name::new(name.to_string()),
            HighLight,
            Pickable::default(),
            Visibility::Hidden,
            Position(x, y),
            Mesh2d(meshes.add(Rectangle::default())),
            MeshMaterial2d(materials.add(bevy::color::Color::linear_rgb(0., 1., 0.))),
            Transform::default()
                .with_translation(Vec3::from_array([x, y, 1.]))
                .with_scale(Vec3::splat(70.)),
        ));
    }
}
