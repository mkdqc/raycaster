use crate::gameworld::{Tile, TileMap, TileSides};
use crate::vec2::Vec2;

#[derive(Debug)]
pub struct RaycastCamera {
    orientation: Vec2,
    half_plane: f32,
    n_rays: u32,
    pitch_angle: Vec2,
}

pub struct RayHit<'a> {
    pub hit_pos: Vec2,
    pub perp_wall_dist: f32,
    pub tile: &'a Tile,
    pub tile_side: TileSides,
}

impl RaycastCamera {
    pub fn new(orientation: Vec2, fov: f32, n_rays: u32) -> Self {
        let half_plane = (fov / 2.0).tan();
        Self {
            orientation,
            half_plane,
            n_rays,
            pitch_angle: Vec2::new(1.0, 0.0),
        }
    }

    pub fn n_rays(&self) -> u32 {
        self.n_rays
    }

    pub fn half_plane(&self) -> f32 {
        self.half_plane
    }

    pub fn orientation(&self) -> Vec2 {
        self.orientation
    }

    pub fn pitch_angle(&self) -> Vec2 {
        self.pitch_angle
    }

    pub fn rotate_anticlockwise(&mut self, radians: f32) {
        self.orientation.rotate(radians);
    }
    pub fn rotate_clockwise(&mut self, radians: f32) {
        self.rotate_anticlockwise(-radians);
    }

    pub fn add_pitch(&mut self, radians: f32) {
        let mut new_angle = self.pitch_angle.rotated(radians);
        if new_angle.x < 0.0 {
            return;
        }
        new_angle.y = new_angle.y.clamp(-0.75, 0.75);

        self.pitch_angle = new_angle;
    }

    pub fn cast<'a, F>(
        &self,
        origin: Vec2,
        tilemap: &'a TileMap,
        predicate: F,
    ) -> impl Iterator<Item = RayHit<'a>>
    where
        F: Fn(&Tile) -> bool + Copy,
    {
        let mut hits = vec![];

        for ray_i in 0..self.n_rays {
            let ray_dir = {
                let camera_x = (2.0 * ray_i as f32 / self.n_rays as f32 - 1.0) * self.half_plane;

                let plane = self.orientation.rotated_90_degrees_clockwise() * camera_x;
                self.orientation + plane
            };

            let ray_hit =
                raycast_until(tilemap, origin, ray_dir, predicate).expect("Out of bounds");
            hits.push(ray_hit);
        }

        hits.into_iter()
    }
}

pub fn raycast_until<'a>(
    tilemap: &'a TileMap,
    origin: Vec2,
    ray_dir: Vec2,
    predicate: impl Fn(&Tile) -> bool,
) -> Option<RayHit<'a>> {
    let mut map_coords = (
        (origin.x / TileMap::TILE_SIZE) as u32,
        (origin.y / TileMap::TILE_SIZE) as u32,
    );
    assert!(origin.x > 0.0 && origin.y > 0.0);
    let map_pos = Vec2::new(
        map_coords.0 as f32 * TileMap::TILE_SIZE,
        map_coords.1 as f32 * TileMap::TILE_SIZE,
    );

    let d_x = (1.0 / ray_dir.x).abs();
    let d_y = (1.0 / ray_dir.y).abs();

    let step = (ray_dir.x.signum() as i32, ray_dir.y.signum() as i32);

    let mut side = {
        let side_x = if ray_dir.x < 0.0 {
            (origin.x - map_pos.x) * d_x
        } else {
            (map_pos.x + TileMap::TILE_SIZE - origin.x) * d_x
        };
        let side_y = if ray_dir.y < 0.0 {
            (origin.y - map_pos.y) * d_y
        } else {
            (map_pos.y + TileMap::TILE_SIZE - origin.y) * d_y
        };
        Vec2::new(side_x, side_y)
    };

    loop {
        let tile_side = {
            if side.x < side.y {
                side.x += d_x * TileMap::TILE_SIZE;
                map_coords.0 = (map_coords.0 as i32 + step.0) as u32;
                TileSides::H
            } else {
                side.y += d_y * TileMap::TILE_SIZE;
                map_coords.1 = (map_coords.1 as i32 + step.1) as u32;
                TileSides::V
            }
        };

        let tile = tilemap.get_tile_from_world_coords(map_coords)?;

        let perp_wall_dist = match tile_side {
            TileSides::H => side.x - d_x * TileMap::TILE_SIZE,
            TileSides::V => side.y - d_y * TileMap::TILE_SIZE,
        };
        let wall_x = origin.x + perp_wall_dist * ray_dir.x;
        let wall_y = origin.y + perp_wall_dist * ray_dir.y;
        let hit_pos = Vec2::new(wall_x, wall_y);

        if predicate(tile) {
            // break Some(Vec2::new(wall_x, wall_y));
            break Some(RayHit {
                tile,
                perp_wall_dist,
                tile_side,
                hit_pos,
            });
        }
    }
}
