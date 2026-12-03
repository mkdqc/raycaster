use std::fs;

use anyhow::Context;
use sdl3::pixels::Color;

use crate::vec2::Vec2;

#[derive(Debug)]
pub enum Tile {
    Air,
    White,
    Red,
    Green,
    Blue,
    Spawn,
    Goal,
}

pub enum TileSides {
    V,
    H,
}

pub struct TileMap {
    tiles: Vec<Tile>,
    dimensions: (u32, u32),
}

impl Tile {
    #[allow(dead_code)]
    fn is_walkable(&self) -> bool {
        use Tile::*;
        match self {
            Air => true,
            White => false,
            Red => false,
            Blue => false,
            Green => false,
            Spawn => true,
            Goal => true,
        }
    }
}

impl std::convert::From<Color> for Tile {
    fn from(c: Color) -> Self {
        match c {
            Color::BLACK => Tile::Air,
            Color::WHITE => Tile::White,
            Color::RED => Tile::Red,
            Color::GREEN => Tile::Green,
            Color::BLUE => Tile::Blue,
            Color::YELLOW => Tile::Spawn,
            Color::CYAN => Tile::Goal,
            _ => panic!("panic!!!"),
        }
    }
}

impl TileMap {
    pub const TILE_SIZE: f32 = 50.0; // TODO: Different tilemaps should be able to have different sides

    pub fn new(tiles: Vec<Tile>, dimensions: (u32, u32)) -> Self {
        assert!(dimensions.0 != 0 && dimensions.1 != 0);

        Self { tiles, dimensions }
    }

    // TODO: Now that we're using SDL, we should accept any image file... Better yet, have a level editor (as gamestate?)
    // WARN: This code might be hot garbage dont ever use it outside of this project
    pub fn load_from_file(file_path: &str) -> anyhow::Result<TileMap> {
        let lines = fs::read_to_string(file_path).context("Could not read from file")?;
        let mut lines = lines.lines().filter(|line| !line.starts_with("#"));

        // #-th Line --> "How it is formatted in the file"

        // First line --> "P3"
        {
            let first_line = lines.next().context("Empty ppm file")?;
            assert_eq!(first_line, "P3");
        }

        // Second line : Dimensions --> "width, height"
        let second_line = lines.next().context("Empty p3 file")?;
        let (width, height) = second_line
            .split_once(" ")
            .context("Malformatted second line in p3 file")?;
        let width: u32 = width.parse().context("Invalid width in p3 file")?;
        let height: u32 = height.parse().context("Invalid height in p3 file")?;

        // Third line : Maximum color value -> "max"
        let maximum_color_value = lines
            .next()
            .context("Unexpected EOF on third line of p3 file")?
            .parse::<f32>()
            .context("Invalid maximum color value in p3 file")?;

        // Everything else : Pixels --> RGB RGB RGB ...
        let lines: Vec<&str> = lines.collect();

        let mut tiles: Vec<Tile> = vec![];
        for pixel_i in (0..width * height * 3).step_by(3) {
            let i = pixel_i as usize;

            let r = lines
                .get(i)
                .context("Corrupted ppm file: Fewer RGB pixels than what file header said")?
                .parse::<f32>()
                .context("Invalid R")?
                / maximum_color_value;
            let g = lines
            .get(i + 1)
            .context("Corrupted ppm file: Fewer RGB pixels than what file header said.. It is also misaligned by 1 pixel")?
            .parse::<f32>()
            .context("Invalid G value")?
            / maximum_color_value;
            let b = lines
            .get(i + 2)
            .context("Corrupted ppm file: Fewer RGB pixels than what file header said.. It is also misaligned by 2 pixels")?
            .parse::<f32>()
            .context("Invalid B value")?
            / maximum_color_value;

            tiles.push(Tile::from(Color::RGB(
                (r * 255.0) as u8,
                (g * 255.0) as u8,
                (b * 255.0) as u8,
            )));
        }

        Ok(TileMap::new(tiles, (width, height)))
    }

    /// NOTE: <ROOM FOR OPTIMIZATION> We're already looping over everything when loading the file
    pub fn find_player_spawn(&self) -> Option<Vec2> {
        let index = self
            .iter()
            .enumerate()
            .find(|(_, tile)| matches!(tile, Tile::Spawn))?
            .0;

        Some(
            self.get_tile_pos(index)
                + Vec2::new(TileMap::TILE_SIZE / 2.0, TileMap::TILE_SIZE / 2.0),
        )
    }

    pub fn dimensions(&self) -> (u32, u32) {
        self.dimensions
    }

    pub fn iter(&self) -> impl Iterator<Item = &Tile> {
        self.tiles.iter()
    }

    pub fn get(&self, index: usize) -> Option<&Tile> {
        self.tiles.get(index)
    }

    pub fn get_tile_from_world_coords(&self, coords: (u32, u32)) -> Option<&Tile> {
        let x = coords.0;
        let y = self.dimensions().1 - coords.1;

        let index = y * self.dimensions().0 + x;
        self.get(index as usize)
    }

    pub fn get_tile_pos(&self, index: usize) -> Vec2 {
        let dimensions = self.dimensions();

        let x = (index as u32 % dimensions.0) as f32;
        let y = (self.dimensions().1 - index as u32 / dimensions.0) as f32;
        Vec2::new(x * TileMap::TILE_SIZE, y * TileMap::TILE_SIZE)
    }
}
