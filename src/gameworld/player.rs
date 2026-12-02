use std::f32::consts::PI;

use crate::vec2::Vec2;

use crate::gameworld::RaycastCamera;

#[derive(Debug)]
pub struct Player {
    pos: Vec2,
    pub direction: Vec2,
    pub camera: Vec2,
    pub ray_camera: RaycastCamera,
}

impl Player {
    const SPEED: f32 = 30.0;

    pub fn new(player_spawn: Vec2) -> Self {
        log::debug!("Spawning player at {player_spawn:?}");
        const FOV: f32 = PI / 2.0;
        pub const N_RAYS: i32 = 600;

        let pos = player_spawn;
        let direction = Vec2::new(0.0, 0.0);
        let camera = Vec2::new(1.0, 0.0);
        let ray_camera = RaycastCamera::new(camera, FOV as u32, N_RAYS as u32);

        Self {
            pos,
            camera,
            direction,
            ray_camera,
        }
    }

    pub fn pos(&self) -> Vec2 {
        self.pos
    }

    pub fn orientation(&self) -> Vec2 {
        self.ray_camera.orientation
    }

    pub fn apply_force(&mut self, force: Vec2) {
        self.direction += force;
    }

    pub fn rotate_clockwise(&mut self, radians: f32) {
        self.ray_camera.rotate_clockwise(radians);
    }
    pub fn rotate_counterclockwise(&mut self, radians: f32) {
        self.ray_camera.rotate_anticlockwise(radians);
    }

    pub fn update(&mut self, delta_t: f32, input_direction: Vec2) {
        self.pos += input_direction * Player::SPEED * delta_t;
    }

    // pub fn cast<'t>(&self, tilemap: &'t TileMap) -> impl Iterator<Item = RayHitAngle<'t>> {
    //     (0..=Player::N_RAYS).map(|ray_i| {
    //         let camera_x = 2.0 * ray_i as f32 / Player::N_RAYS as f32 - 1.0;
    //         let player_angle = self.camera.y.atan2(self.camera.x);
    //         let angle = player_angle + (-camera_x * (Player::FOV / 2.0).tan()).atan();

    //         let direction_vector = Vec2::new(angle.cos(), angle.sin());

    //         tilemap
    //             .cast_angle(self.position, direction_vector, |tile| {
    //                 !matches!(tile, Tile::O)
    //             })
    //             .expect("more raycasting bullshit")
    //     })
    // }
}
