use std::f32::consts::PI;

use crate::vec2::Vec2;

use crate::gameworld::RaycastCamera;

#[derive(Debug)]
pub struct Player {
    pos: Vec2,
    pub velocity: Vec2,
    ray_camera: RaycastCamera,
}

impl Player {
    pub const SPEED: f32 = 75.0;

    pub fn new(player_spawn: Vec2) -> Self {
        log::debug!("Spawning player at {player_spawn:?}");
        const FOV: f32 = PI / 3.0;
        pub const N_RAYS: i32 = 500;

        let pos = player_spawn;
        let velocity = Vec2::new(0.0, 0.0);
        let ray_camera = RaycastCamera::new(Vec2::new(0.0, -1.0), FOV, N_RAYS as u32);

        Self {
            pos,
            velocity,
            ray_camera,
        }
    }

    pub fn pos(&self) -> Vec2 {
        self.pos
    }

    pub fn orientation(&self) -> Vec2 {
        self.ray_camera.orientation()
    }

    pub fn ray_camera(&self) -> &RaycastCamera {
        &self.ray_camera
    }

    pub fn apply_force(&mut self, force: Vec2) {
        self.velocity += force;
    }

    pub fn rotate_clockwise(&mut self, radians: f32) {
        self.ray_camera.rotate_clockwise(radians);
    }
    pub fn rotate_counterclockwise(&mut self, radians: f32) {
        self.ray_camera.rotate_anticlockwise(radians);
    }

    pub fn update(&mut self, delta_t: f32) {
        self.pos += self.velocity * delta_t;
        self.velocity = Vec2::new(0.0, 0.0);
    }
}
