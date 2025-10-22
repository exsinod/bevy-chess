use crate::board::components::{Board, BoardTile, Color, HighLight, Piece, Position, Tile};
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
) {
    commands.spawn((Camera2d, SpritePickingCamera));

    let board = board_iter();
    draw_board(
        &mut commands,
        &mut meshes,
        &mut materials,
        &asset_server,
        board,
    );
}

fn board_iter() -> Vec<BoardTile> {
    let mut board: Board = Board::new();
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
            };
            board.push(board_tile.clone());
        }
    }
    board
}

fn draw_board(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    asset_server: &Res<AssetServer>,
    board: Board,
) {
    let tile_dimension = Vec3::splat(64.);
    for tile in board {
        let x = tile.start_point.0;
        let y = tile.start_point.1;
        let tile_name = tile.name.to_string();
        let color = tile.color.0;
        let transform = Transform::from_xyz(x, y + 40., 5.);
        match tile_name.as_str() {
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
