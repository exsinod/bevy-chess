use bevy::prelude::*;

// -- components

#[derive(Component, Debug, Clone)]
pub struct Color(pub bevy::color::Color);

#[derive(Component, Debug, Clone, Copy)]
pub struct Position(pub f32, pub f32);

impl Position {
    pub fn contains(self, vec: &Vec2) -> bool {
        vec.x > self.0 - 32. && vec.y > self.1 - 32. && vec.x < self.0 + 32. && vec.y < self.1 + 32.
    }
}

#[derive(Component)]
pub struct Tile;

#[derive(Component)]
pub struct HighLight;

#[derive(Component)]
pub struct Piece;

#[derive(Component)]
pub struct Occupied(pub bool);

// -- structs

#[derive(Clone)]
pub struct BoardTile {
    pub name: String,
    pub start_point: Position,
    pub color: Color,
    pub occupied: bool,
}

pub type Board = Vec<BoardTile>;
