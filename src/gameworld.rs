use speedy2d::Graphics2D;
use speedy2d::color::Color;
use speedy2d::dimen::Vec2 as ScreenVec2;
use speedy2d::dimen::Vector2;
use speedy2d::shape::Rectangle;
use speedy2d::window::{VirtualKeyCode, WindowHelper};
use std::f32::consts::PI;

use crate::app::KeyboardHandler;
use crate::app::Mouse;
use crate::vec2::Vec2;

mod player;
pub use player::Player;

mod tilemap;
use tilemap::{Tile, TileMap, TileSides};

// pub struct RayHitAngle<'a> {
//     pos: Vec2,
//     dist: f32,
//     tile: &'a Tile,
//     side: TileSides,
// }

#[derive(Debug)]
pub struct RaycastCamera {
    orientation: Vec2,
    half_plane: f32,
    n_rays: u32,
}

struct RayHit<'a> {
    pos: Vec2,
    perp_wall_dist: f32,
    tile: &'a Tile,
    tile_side: TileSides,
}

fn raycast<'a>(
    tilemap: &'a TileMap,
    origin: Vec2,
    ray_dir: Vec2,
    predicate: impl Fn(&Tile) -> bool,
) -> Option<RayHit<'a>> {
    let mut map_coords = (
        (origin.x / TileMap::TILE_SIZE) as i32,
        (origin.y / TileMap::TILE_SIZE) as i32,
    );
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
                map_coords.0 += step.0;
                TileSides::H
            } else {
                side.y += d_y * TileMap::TILE_SIZE;
                map_coords.1 += step.1;
                TileSides::V
            }
        };

        let index = map_coords.1 as usize * tilemap.dimensions().x as usize + map_coords.0 as usize;
        let tile = tilemap.get(index).expect("Out of bounds");

        if predicate(tile) {
            let perp_wall_dist = match tile_side {
                TileSides::H => side.x - d_x * TileMap::TILE_SIZE,
                TileSides::V => side.y - d_y * TileMap::TILE_SIZE,
            };

            let wall_x = origin.x + perp_wall_dist * ray_dir.x;
            let wall_y = origin.y + perp_wall_dist * ray_dir.y;
            // break Some(Vec2::new(wall_x, wall_y));
            break Some(RayHit {
                tile,
                perp_wall_dist,
                tile_side,
                pos: Vec2::new(wall_x, wall_y),
            });
        }
    }
}

impl RaycastCamera {
    pub fn new(orientation: Vec2, fov: u32, n_rays: u32) -> Self {
        let half_plane = (fov as f32).tan();
        Self {
            orientation,
            half_plane,
            n_rays,
        }
    }

    pub fn direction(&self) -> Vec2 {
        self.orientation
    }

    pub fn rotate_anticlockwise(&mut self, radians: f32) {
        self.orientation.rotate(radians);
    }
    pub fn rotate_clockwise(&mut self, radians: f32) {
        self.rotate_anticlockwise(-radians);
    }

    fn cast<'a, F>(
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

                let plane =
                    self.orientation + self.orientation.rotated_90_degrees_clockwise() * camera_x;
                self.orientation + plane
            };

            let ray_hit = raycast(tilemap, origin, ray_dir, predicate).expect("Out of bounds");
            hits.push(ray_hit);
        }

        hits.into_iter()
    }
}

pub struct GameWorld {
    player: Player,
    tilemap: TileMap,
    player_spawn: Vec2,
}

impl GameWorld {
    pub fn new() -> Self {
        // #[rustfmt::skip]
        //  let tiles = {
        //      use Tile::*;
        //      vec![
        //          W, R, R, B, B, B, R, R, R, W,
        //          R, O, O, O, O, O, O, O, O, R,
        //          W, W, W, O, G, W, W, O, O, W,
        //          W, O, O, W, W, O, O, O, W, W,
        //          W, O, O, W, W, O, W, W, W, W,
        //          W, W, O, O, O, O, O, O, W, W,
        //          W, W, O, W, O, O, O, O, W, W,
        //          W, W, O, W, W, W, W, O, O, W,
        //          W, W, O, O, O, O, O, O, O, W,
        //          W, W, W, W, W, W, W, W, W, W,
        //          ]
        // };
        //let tilemap = TileMap::new(tiles, (10, 10).into());

        let tilemap = TileMap::load_from_file("level.dat").expect("Invalid map file!!");

        let player_spawn = tilemap.find_player_spawn().expect("No spawn point!!");
        let player = Player::new(player_spawn);

        Self {
            player,
            tilemap,
            player_spawn,
        }
    }

    fn project(&self, pos: Vec2, clip: &Rectangle) -> ScreenVec2 {
        let world_size_x = (self.tilemap.dimensions().x as f32 * TileMap::TILE_SIZE) as f64;
        let world_size_y = (self.tilemap.dimensions().y as f32 * TileMap::TILE_SIZE) as f64;

        let mut pos_x = pos.x as f64;
        let mut pos_y = pos.y as f64;
        pos_x /= world_size_x;
        pos_y /= world_size_y;

        pos_y = 1.0 - pos_y; // flip y axis

        pos_x = pos_x.mul_add(clip.width() as f64, clip.top_left().x as f64);
        pos_y = pos_y.mul_add(clip.height() as f64, clip.top_left().y as f64);

        ScreenVec2::new(pos_x as f32, pos_y as f32)
    }

    pub fn update(&mut self, delta_t: f32, keyboard_handler: &KeyboardHandler, _: &Mouse) {
        let input_direction = {
            let mut input_direction = Vec2::new(0.0, 0.0);
            if keyboard_handler.is_key_down(VirtualKeyCode::W) {
                input_direction += self.player.orientation();
            }
            if keyboard_handler.is_key_down(VirtualKeyCode::S) {
                input_direction -= self.player.orientation();
            }
            if keyboard_handler.is_key_down(VirtualKeyCode::A) {
                input_direction += self
                    .player
                    .ray_camera
                    .orientation
                    .rotated_90_degrees_counterclockwise();
            }
            if keyboard_handler.is_key_down(VirtualKeyCode::D) {
                input_direction += self
                    .player
                    .ray_camera
                    .orientation
                    .rotated_90_degrees_clockwise();
            }
            input_direction.normalized().unwrap_or(Vec2::new(0.0, 0.0))
        };

        // Rotation
        if keyboard_handler.is_key_down(VirtualKeyCode::Left) {
            let mut angle = self.player.camera.y.atan2(self.player.camera.x);
            angle += PI / 2.0 * delta_t;
            self.player.camera = Vec2::new(angle.cos(), angle.sin());

            // ------ //
            self.player
                .ray_camera
                .rotate_anticlockwise(PI / 2.0 * delta_t);
        }
        if keyboard_handler.is_key_down(VirtualKeyCode::Right) {
            let mut angle = self.player.camera.y.atan2(self.player.camera.x);
            angle -= PI / 2.0 * delta_t;
            self.player.camera = Vec2::new(angle.cos(), angle.sin());

            // ------ //
            self.player.ray_camera.rotate_clockwise(PI / 2.0 * delta_t);
        }

        self.player.update(delta_t, input_direction);
    }

    // pub fn draw_topdown(
    //     &self,
    //     clip: Option<&Rectangle<i32>>,
    //     helper: &mut WindowHelper,
    //     graphics: &mut Graphics2D,
    // ) {
    //     let window_size = helper.get_size_pixels();
    //     // Setup
    //     graphics.set_clip(clip.cloned());
    //     let clip = clip
    //         .cloned()
    //         .unwrap_or_else(|| Rectangle::new(Vector2::new(0, 0), window_size.into_i32()))
    //         .into_f32();
    //     //let offset = clip.top_left().into_f32();
    //     graphics.clear_screen(Color::from_rgba(0.25, 0.25, 0.25, 1.0));

    //     // Draw scene

    //     // Draw tilemap
    //     for (index, tile) in self.tilemap.iter().enumerate() {
    //         let index = index as u32;
    //         let x = (index % self.tilemap.dimensions().x) as f32 * TileMap::TILE_SIZE;
    //         let y = (index / self.tilemap.dimensions().y) as f32 * TileMap::TILE_SIZE;

    //         let top_left = self.project(Vec2::new(x, y), &clip);
    //         let bottom_right = self.project(
    //             Vec2::new(x, y) + Vec2::new(TileMap::TILE_SIZE, TileMap::TILE_SIZE),
    //             &clip,
    //         );

    //         let rect = Rectangle::new(top_left, bottom_right);

    //         let color = match tile {
    //             Tile::O => Color::BLACK,
    //             Tile::W => Color::WHITE,
    //             Tile::R => Color::RED,
    //             Tile::G => Color::GREEN,
    //             Tile::B => Color::BLUE,
    //         };

    //         graphics.draw_rectangle(&rect, color);
    //     }

    //     // Player
    //     let player_radius = clip.width() * clip.height() * 0.00001;
    //     let player_position = self.project(self.player.position, &clip);
    //     graphics.draw_circle(player_position, player_radius, Color::MAGENTA);

    //     // Draw Camera
    //     graphics.draw_line(
    //         player_position,
    //         player_position
    //             + Vec2::new(self.player.camera.x, -self.player.camera.y) * player_radius * 1.25,
    //         3.0,
    //         Color::YELLOW,
    //     );

    //     let ray_collisions = self.player.cast(&self.tilemap);

    //     for hit in ray_collisions {
    //         graphics.draw_circle(
    //             self.project(hit.pos, &clip),
    //             5.0,
    //             Color::from_gray(hit.dist / 800.0),
    //         );
    //     }
    // }
    pub fn draw_topdown_dda(
        &self,
        clip: Option<&Rectangle<i32>>,
        helper: &mut WindowHelper,
        graphics: &mut Graphics2D,
    ) {
        let window_size = helper.get_size_pixels();
        // Setup
        graphics.set_clip(clip.cloned());
        let clip = clip
            .cloned()
            .unwrap_or_else(|| Rectangle::new(Vector2::new(0, 0), window_size.into_i32()))
            .into_f32();
        //let offset = clip.top_left().into_f32();
        graphics.clear_screen(Color::from_rgba(0.25, 0.25, 0.25, 1.0));

        // Draw scene

        // Draw tilemap
        for (index, tile) in self.tilemap.iter().enumerate() {
            let index = index as u32;
            let x = (index % self.tilemap.dimensions().x) as f32 * TileMap::TILE_SIZE;
            let y = (index / self.tilemap.dimensions().y) as f32 * TileMap::TILE_SIZE;

            let top_left = self.project(Vec2::new(x, y), &clip);
            let bottom_right = self.project(
                Vec2::new(x, y) + Vec2::new(TileMap::TILE_SIZE, TileMap::TILE_SIZE),
                &clip,
            );

            let margin = ScreenVec2::new(2.0, -2.0);
            let rect = Rectangle::new(top_left + margin, bottom_right - margin);

            let color = match tile {
                Tile::Air => Color::BLACK,
                Tile::White => Color::WHITE,
                Tile::Red => Color::RED,
                Tile::Greem => Color::GREEN,
                Tile::Blue => Color::BLUE,
                Tile::Spawn => Color::YELLOW,
                Tile::Goal => Color::CYAN,
            };

            graphics.draw_rectangle(&rect, color);
        }

        // Player
        let player_radius = clip.width() * clip.height() * 0.00001;
        let player_pos = self.project(self.player.pos(), &clip);
        graphics.draw_circle(player_pos, player_radius, Color::MAGENTA);

        // Draw Camera orientation
        {
            let camera_orientation = ScreenVec2::new(
                self.player.ray_camera.orientation.x,
                -self.player.ray_camera.orientation.y,
            );
            graphics.draw_line(
                player_pos,
                player_pos + camera_orientation * 25.0,
                2.0,
                Color::WHITE,
            );
        }
        let ray_collisions =
            self.player
                .ray_camera
                .cast(self.player.pos(), &self.tilemap, |tile| {
                    !matches!(tile, Tile::Air)
                });

        for pos in ray_collisions {
            graphics.draw_circle(self.project(pos.pos, &clip), 5.0, Color::CYAN);
        }
    }

    // pub fn draw_raycast_angle(
    //     &self,
    //     clip: Option<&Rectangle<i32>>,
    //     helper: &mut WindowHelper,
    //     graphics: &mut Graphics2D,
    // ) {
    //     let window_size = helper.get_size_pixels();
    //     // Setup
    //     graphics.set_clip(clip.cloned());
    //     graphics.clear_screen(Color::from_rgba(0.0, 0.0, 1.0, 1.0));
    //     let clip = clip
    //         .cloned()
    //         .unwrap_or_else(|| Rectangle::new(Vector2::new(0, 0), window_size.into_i32()));
    //     let offset = clip.top_left().into_f32();

    //     let ray_screen_width = clip.width() / Player::N_RAYS;
    //     let ray_collisions = self.player.cast(&self.tilemap);

    //     // let proj_plane_dist = (clip.width() as f32 / 2.0) / (Player::N_RAYS as f32 / 2.0).tan();
    //     let screen_height = clip.height() as f32;
    //     for (
    //         index,
    //         RayHitAngle {
    //             pos: _,
    //             dist,
    //             side,
    //             tile,
    //         },
    //     ) in ray_collisions.enumerate()
    //     {
    //         let index = index as i32;

    //         let proj_dist = (clip.width() / 2) as f32 / (Player::FOV / 2.0).tan();
    //         let wall_height = TileMap::TILE_SIZE * proj_dist / dist;
    //         let rect = Rectangle::new(
    //             speedy2d::dimen::Vec2::new(
    //                 (index * ray_screen_width) as f32,
    //                 screen_height / 2.0 - wall_height / 2.0,
    //             ) + offset,
    //             speedy2d::dimen::Vec2::new(
    //                 ((index + 1) * ray_screen_width) as f32,
    //                 screen_height / 2.0 + wall_height / 2.0,
    //             ) + offset,
    //         );

    //         let shading: f32 = match side {
    //             TileSides::V => 1.0,
    //             TileSides::H => 0.5,
    //         };

    //         let color = match tile {
    //             Tile::W => Color::WHITE,
    //             Tile::R => Color::RED,
    //             Tile::G => Color::GREEN,
    //             Tile::B => Color::BLUE,
    //             Tile::O => panic!(),
    //         };

    //         let color = Color::from_rgb(
    //             color.r() * shading,
    //             color.g() * shading,
    //             color.b() * shading,
    //         );

    //         graphics.draw_rectangle(rect, color);
    //     }
    // }

    pub fn draw_raycast_dda(
        &self,
        clip: Option<&Rectangle<i32>>,
        helper: &mut WindowHelper,
        graphics: &mut Graphics2D,
    ) {
        let window_size = helper.get_size_pixels();
        // Setup
        graphics.set_clip(clip.cloned());
        // graphics.clear_screen(Color::from_rgba(0.0, 0.2, 0.8, 1.0));
        graphics.clear_screen(Color::from_rgba(0.0, 0.0, 0.0, 1.0));
        let clip = clip
            .cloned()
            .unwrap_or_else(|| Rectangle::new(Vector2::new(0, 0), window_size.into_i32()));
        let offset = clip.top_left().into_f32();

        let ray_screen_width = clip.width() as u32 / self.player.ray_camera.n_rays;
        let ray_collisions =
            self.player
                .ray_camera
                .cast(self.player.pos(), &self.tilemap, |tile| {
                    !matches!(tile, Tile::Air)
                });

        let screen_height = clip.height() as f32;
        for (
            index,
            RayHit {
                pos: _,
                perp_wall_dist,
                tile_side,
                tile,
            },
        ) in ray_collisions.enumerate()
        {
            let index = index as u32;
            let wall_height = 3.0 * (screen_height) / perp_wall_dist;
            let rect = Rectangle::new(
                speedy2d::dimen::Vec2::new(
                    (index * ray_screen_width) as f32,
                    screen_height / 2.0 - wall_height / 2.0,
                ) + offset,
                speedy2d::dimen::Vec2::new(
                    ((index + 1) * ray_screen_width) as f32,
                    screen_height / 2.0 + wall_height / 2.0,
                ) + offset,
            );

            let axis_shading: f32 = match tile_side {
                TileSides::V => 1.0,
                TileSides::H => 0.8,
            };

            let color = match tile {
                Tile::White => Color::WHITE,
                Tile::Red => Color::RED,
                Tile::Greem => Color::GREEN,
                Tile::Blue => Color::BLUE,
                Tile::Spawn => Color::from_rgba(1.0, 1.0, 0.0, 0.1),
                Tile::Goal => Color::from_rgba(0.0, 1.0, 1.0, 0.1),
                Tile::Air => panic!("Ray collided with an air tile?????"),
            };

            let dist_shading = 1.0 - (perp_wall_dist / (TileMap::TILE_SIZE * 19.5)).clamp(0.0, 1.0);
            let color = Color::from_rgb(
                color.r() * dist_shading * axis_shading,
                color.g() * dist_shading * axis_shading,
                color.b() * dist_shading * axis_shading,
            );

            graphics.draw_rectangle(rect, color);
        }
    }
}

impl Default for GameWorld {
    fn default() -> Self {
        Self::new()
    }
}
