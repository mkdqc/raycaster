use std::fs;

use anyhow::Context;
use speedy2d::{color::Color, dimen::Vector2};

use crate::vec2::Vec2;

#[derive(Debug)]
pub enum Tile {
    Air,
    White,
    Red,
    Greem,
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
    dimensions: Vector2<u32>,
}

impl std::convert::From<Color> for Tile {
    fn from(c: Color) -> Self {
        match c {
            Color::BLACK => Tile::Air,
            Color::WHITE => Tile::White,
            Color::RED => Tile::Red,
            Color::GREEN => Tile::Greem,
            Color::BLUE => Tile::Blue,
            Color::YELLOW => Tile::Spawn,
            Color::CYAN => Tile::Goal,
            _ => panic!("panic!!!"),
        }
    }
}

impl TileMap {
    pub const TILE_SIZE: f32 = 10.0;

    pub fn new(tiles: Vec<Tile>, dimensions: Vector2<u32>) -> Self {
        assert!(dimensions.x != 0 && dimensions.y != 0);

        Self { tiles, dimensions }
    }

    pub fn load_from_file(file_path: &str) -> anyhow::Result<TileMap> {
        let lines = fs::read_to_string(file_path).context("Could not read from file")?;
        let mut lines = lines.lines().filter(|line| !line.starts_with("#"));

        // First line --> "P3"
        {
            let first_line = lines.next().context("Empty ppm file")?;
            assert_eq!(first_line, "P3");
        }

        // Second line : Dimensions --> width, heighth
        let second_line = lines.next().context("Empty p3 file")?;
        let (width, height) = second_line
            .split_once(" ")
            .context("Malformatted second line in p3 file")?;
        let width: u32 = width.parse().context("Invalid width in p3 file")?;
        let height: u32 = height.parse().context("Invalid height in p3 file")?;

        // Third line : Maximum color value -> max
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

            tiles.push(Tile::from(Color::from_rgb(r, g, b)));
        }

        Ok(TileMap::new(tiles, Vector2::new(width, height)))
    }

    /// SLOWWW
    pub fn find_player_spawn(&self) -> Option<Vec2> {
        let index = self
            .iter()
            .enumerate()
            .find(|(_, tile)| matches!(tile, Tile::Spawn))?
            .0;

        let map_x = index % self.dimensions().x as usize;
        let map_y = index / self.dimensions().x as usize;

        let x = map_x as f32 * TileMap::TILE_SIZE;
        let y = map_y as f32 * TileMap::TILE_SIZE;
        Some(Vec2::new(x, y))
    }

    pub fn dimensions(&self) -> &Vector2<u32> {
        &self.dimensions
    }

    pub fn iter(&self) -> impl Iterator<Item = &Tile> {
        self.tiles.iter()
    }

    pub fn get(&self, index: usize) -> Option<&Tile> {
        self.tiles.get(index)
    }

    pub fn coords_from_pos(&self, pos: Vec2) -> (u32, u32) {
        (
            (pos.x % Self::TILE_SIZE) as u32,
            (pos.y % Self::TILE_SIZE) as u32,
        )
    }

    fn calculate_index_from_pos(&self, pos: Vec2) -> Option<usize> {
        if pos.x.is_sign_negative() || pos.y.is_sign_negative() {
            return None;
        }

        let coords = (pos / TileMap::TILE_SIZE).into_u32();
        self.calculate_index_from_coordinates((coords.x, coords.y))
    }

    fn calculate_index_from_coordinates(&self, coords: (u32, u32)) -> Option<usize> {
        if coords.0 >= self.dimensions.x {
            return None;
        }
        if coords.1 >= self.dimensions.y {
            return None;
        }

        Some((coords.1 * self.dimensions.x + coords.0) as usize)
    }

    pub fn get_tile_from_pos(&self, pos: Vec2) -> Option<&Tile> {
        self.tiles.get(self.calculate_index_from_pos(pos)?)
    }
    pub fn get_tile_from_coords(&self, coords: (u32, u32)) -> Option<&Tile> {
        self.tiles
            .get(self.calculate_index_from_coordinates(coords)?)
    }

    // pub fn cast_angle<'a>(
    //     &'a self,
    //     origin: Vec2,
    //     camera_dir: Vec2,
    //     tile_predicate: impl Fn(&Tile) -> bool,
    // ) -> Option<RayHitAngle<'a>> {
    //     const NEVER_VECTOR: Vec2 = Vec2::new(f32::INFINITY, f32::INFINITY);

    //     let direction = camera_dir
    //         .normalized()
    //         .expect("Tried casting with a Nil direction  vector");

    //     let tile_x = (origin.x / TileMap::TILE_SIZE).floor() * TileMap::TILE_SIZE;
    //     let tile_y = (origin.y / TileMap::TILE_SIZE).floor() * TileMap::TILE_SIZE;

    //     let slope = direction.y / direction.x;

    //     let (side_intersect_pos_h, step_h) = if direction.y != 0.0 {
    //         let side_intersect_y = if direction.y > 0.0 {
    //             tile_y + TileMap::TILE_SIZE
    //         } else {
    //             tile_y
    //         };
    //         let side_intersect_x = origin.x + (side_intersect_y - origin.y) / slope;

    //         // slope = dy / dx
    //         let dy = TileMap::TILE_SIZE * direction.y.signum();
    //         (
    //             Vec2::new(side_intersect_x, side_intersect_y),
    //             Vec2::new(dy / slope, dy),
    //         )
    //     } else {
    //         (NEVER_VECTOR, Vec2::new(0.0, 0.0))
    //     };

    //     let (side_intersect_pos_v, step_v) = if direction.x != 0.0 {
    //         let side_intersect_x = if direction.x > 0.0 {
    //             tile_x + TileMap::TILE_SIZE
    //         } else {
    //             tile_x
    //         };
    //         let side_intersect_y = origin.y + (side_intersect_x - origin.x) * slope;

    //         // slope = dy / dx
    //         let dx = TileMap::TILE_SIZE * direction.x.signum();
    //         (
    //             Vec2::new(side_intersect_x, side_intersect_y),
    //             Vec2::new(dx, dx * slope),
    //         )
    //     } else {
    //         (NEVER_VECTOR, Vec2::new(0.0, 0.0))
    //     };

    //     let mut current_h = side_intersect_pos_h;
    //     let mut current_v = side_intersect_pos_v;
    //     loop {
    //         let dist_h = (current_h - origin).mag();
    //         let dist_v = (current_v - origin).mag();

    //         let (hit, probe, dist, side) = if dist_h < dist_v {
    //             let hit = current_h;
    //             current_h += step_h;
    //             (
    //                 hit,
    //                 Vec2::new(hit.x, hit.y + direction.y.signum() * 0.01),
    //                 dist_h,
    //                 TileSides::H,
    //             )
    //         } else {
    //             let hit = current_v;
    //             current_v += step_v;
    //             (
    //                 hit,
    //                 Vec2::new(hit.x + direction.x.signum() * 0.01, hit.y),
    //                 dist_v,
    //                 TileSides::V,
    //             )
    //         };

    //         let tile = self.get_tile_from_pos(probe)?;

    //         if tile_predicate(tile) {
    //             return Some(RayHitAngle {
    //                 pos: hit,
    //                 dist,
    //                 side,
    //                 tile,
    //             });
    //         }
    //     }
    // }
}
