mod player;
mod tilemap;

pub use player::Player;
use sdl3::keyboard::KeyboardState;
use sdl3::mouse::RelativeMouseState;
use sdl3::pixels::Color;
use sdl3::rect::Rect;
use sdl3::render::Canvas;
use sdl3::render::RenderTarget;
pub use tilemap::{Tile, TileMap, TileSides};

use crate::raycast::{RayHit, RaycastCamera};
use crate::vec2::Vec2;

use std::f32::consts::PI;

type ScreenVec2 = Vec2;

pub struct GameWorld {
    player: Player,
    tilemap: TileMap,
    player_spawn: Vec2,
}

impl GameWorld {
    pub fn new(level_file_path: &str) -> Self {
        //#[rustfmt::skip]
        //let tiles =
        //vec![
        //    Tile::Green, Tile::Green, Tile::Green, Tile::Green, Tile::Green, Tile::Green, Tile::Green, Tile::Green,
        //    Tile::White, Tile::Spawn, Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Red,
        //    Tile::White, Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Red,
        //    Tile::White, Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Red,
        //    Tile::White, Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Red,
        //    Tile::White, Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Red,
        //    Tile::White, Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Air,   Tile::Goal,   Tile::Red,
        //    Tile::Blue, Tile::Blue, Tile::Blue, Tile::Blue, Tile::Blue, Tile::Blue, Tile::Blue, Tile::Blue,
        //];

        //let tilemap = TileMap::new(tiles, (8, 8));
        let tilemap = TileMap::load_from_file(level_file_path).expect("Invalid map file!!");

        let player_spawn = tilemap.find_player_spawn().expect("No spawn point!!");
        let player = Player::new(player_spawn);

        Self {
            player,
            tilemap,
            player_spawn,
        }
    }

    // TODO: This is the only place where i use f64's i need to think about this
    fn project(&self, pos: Vec2, viewport: Rect) -> ScreenVec2 {
        let world_size_x = (self.tilemap.dimensions().0 as f32 * TileMap::TILE_SIZE) as f64;
        let world_size_y = (self.tilemap.dimensions().1 as f32 * TileMap::TILE_SIZE) as f64;

        let mut pos_x = pos.x as f64;
        let mut pos_y = pos.y as f64;
        pos_x /= world_size_x;
        pos_y /= world_size_y;

        pos_y = 1.0 - pos_y; // flip y axis

        pos_x *= viewport.w as f64;
        pos_y *= viewport.h as f64;

        ScreenVec2::new(pos_x as f32, pos_y as f32)
    }

    pub fn update(
        &mut self,
        delta_t: f32,
        keyboard_handler: &KeyboardState,
        rel_mouse_state: &RelativeMouseState,
    ) {
        use sdl3::keyboard::Scancode;
        let input_direction = {
            let mut input_direction = Vec2::new(0.0, 0.0);
            if keyboard_handler.is_scancode_pressed(Scancode::W) {
                input_direction += self.player.orientation();
            }
            if keyboard_handler.is_scancode_pressed(Scancode::S) {
                input_direction -= self.player.orientation();
            }
            if keyboard_handler.is_scancode_pressed(Scancode::A) {
                input_direction += self
                    .player
                    .orientation()
                    .rotated_90_degrees_counterclockwise();
            }
            if keyboard_handler.is_scancode_pressed(Scancode::D) {
                input_direction += self.player.orientation().rotated_90_degrees_clockwise();
            }
            input_direction.normalized().unwrap_or(Vec2::new(0.0, 0.0))
        };
        self.player.apply_force(input_direction * Player::SPEED);

        // Keyboard Rotation
        if keyboard_handler.is_scancode_pressed(Scancode::Left) {
            self.player.rotate_counterclockwise(PI / 2.0 * delta_t);
        }
        if keyboard_handler.is_scancode_pressed(Scancode::Right) {
            self.player.rotate_clockwise(PI / 2.0 * delta_t);
        }

        // Keyboard Pitch
        if keyboard_handler.is_scancode_pressed(Scancode::Up) {
            self.player.add_pitch(PI / 2.0 * delta_t);
        }
        if keyboard_handler.is_scancode_pressed(Scancode::Down) {
            self.player.add_pitch(-PI / 2.0 * delta_t);
        }

        // Mouse Rotation
        let sensibility = 0.01; // pixels per radians
        let horizontal_camera_movement = rel_mouse_state.x() * PI / 2.0 * delta_t * sensibility;
        let vertical_camera_movement = rel_mouse_state.y() * PI / 2.0 * delta_t * sensibility;
        //println!("{horizontal_camera_movement} :: {vertical_camera_movement}");
        self.player.rotate_clockwise(horizontal_camera_movement);
        self.player.add_pitch(-vertical_camera_movement);

        self.player.update(delta_t, &self.tilemap);
    }

    pub fn draw_topdown_dda<T: RenderTarget>(&self, canvas: &mut Canvas<T>) {
        let viewport = canvas.viewport();

        //canvas.set_draw_color(Color::RGB(55, 55, 55));
        canvas.set_draw_color(Color::BLACK);
        canvas.clear();

        for (index, tile) in self.tilemap.iter().enumerate() {
            let tile_topleft =
                self.tilemap.get_tile_pos(index) + Vec2::new(0.0, TileMap::TILE_SIZE);

            let margin = Vec2::new(5.0, 5.0);

            let top_left_vw = self.project(tile_topleft, viewport) + margin;
            let tile_dimensions_vw = {
                let bottom_right_vw = self.project(
                    tile_topleft + Vec2::new(TileMap::TILE_SIZE, -TileMap::TILE_SIZE),
                    viewport,
                );

                bottom_right_vw - top_left_vw - margin
            };

            let color = match tile {
                Tile::Air => Color::BLACK,
                Tile::White => Color::WHITE,
                Tile::Red => Color::RED,
                Tile::Green => Color::GREEN,
                Tile::Blue => Color::BLUE,
                Tile::Spawn => Color::YELLOW,
                Tile::Goal => Color::CYAN,
            };

            // Draw Tile
            canvas.set_draw_color(color);
            let rect = Rect::new(
                top_left_vw.x as i32,
                top_left_vw.y as i32,
                tile_dimensions_vw.x as u32,
                tile_dimensions_vw.y as u32,
            );

            canvas.fill_rect(rect).expect("Could not draw point");
        }

        // Draw player
        canvas.set_draw_color(Color::MAGENTA);
        let rect = Rect::from_center(
            self.project(self.player.pos(), viewport).into_sdl_point(),
            20,
            20,
        );
        canvas.fill_rect(rect).expect("Could not draw rectangle");

        let ray_collisions =
            self.player
                .ray_camera()
                .cast(self.player.pos(), &self.tilemap, |tile| {
                    !matches!(tile, Tile::Air)
                });

        for pos in ray_collisions {
            canvas
                .draw_point(self.project(pos.hit_pos, viewport).into_sdl_point())
                .expect("Could not draw point");
        }
    }

    pub fn draw_raycast_dda<T: RenderTarget>(&self, canvas: &mut Canvas<T>) {
        let viewport = canvas.viewport();
        let viewport_width = viewport.w as f32;
        let viewport_height = viewport.h as f32;

        canvas.set_draw_color(Color::BLACK);
        canvas.clear();

        let ray_collisions =
            self.player
                .ray_camera()
                .cast(self.player.pos(), &self.tilemap, |tile| {
                    !matches!(tile, Tile::Air)
                });

        let ray_width = viewport_width / self.player.ray_camera().n_rays() as f32;
        let focal_length = (viewport.w as f32 / 2.0) / self.player.ray_camera().half_plane();
        for (
            index,
            RayHit {
                hit_pos,
                perp_wall_dist,
                tile_side,
                tile,
            },
        ) in ray_collisions.enumerate()
        {
            let index = index as f32;
            let wall_height = focal_length * TileMap::TILE_SIZE / perp_wall_dist;

            let rect_x = index * ray_width;
            let rect_y = viewport_height / 2.0 - wall_height / 2.0
                + self.player.ray_camera().pitch_angle().y * viewport_height;
            let rect = sdl3::rect::Rect::new(
                rect_x as i32,
                rect_y as i32,
                ray_width.ceil() as u32,
                wall_height as u32,
            );

            let axis_shading: f32 = match tile_side {
                TileSides::V => 1.0,
                TileSides::H => 0.8,
            };

            let color = match tile {
                Tile::White => Color::WHITE,
                Tile::Red => Color::RED,
                Tile::Green => Color::GREEN,
                Tile::Blue => Color::BLUE,
                Tile::Spawn => Color::YELLOW,
                Tile::Goal => Color::CYAN,
                Tile::Air => panic!("Ray collided with an air tile?????"),
            };

            let dist = hit_pos - self.player.pos();
            let dist = Vec2::new(dist.x, dist.y).mag();
            let dist_shading = (1.0 - dist / (TileMap::TILE_SIZE * 5.5)).clamp(0.0, 1.0);

            let color = Color::RGB(
                (color.r as f32 * dist_shading * axis_shading) as u8,
                (color.g as f32 * dist_shading * axis_shading) as u8,
                (color.b as f32 * dist_shading * axis_shading) as u8,
            );

            canvas.set_draw_color(color);
            canvas.fill_rect(rect).expect("Could not draw rect");
        }
    }
}
