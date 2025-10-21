use bevy::prelude::*;

// -- components

#[derive(Component, Clone)]
pub struct Color(pub bevy::color::Color);

#[derive(Component, Clone)]
pub struct Position(pub f32, pub f32);

#[derive(Component)]
pub struct Tile;

#[derive(Component)]
pub struct HighLight;

#[derive(Component)]
pub struct Piece;

// -- structs

#[derive(Clone)]
pub struct BoardTile {
    pub name: String,
    pub start_point: Position,
    pub color: Color,
}

pub type Board = Vec<BoardTile>;
