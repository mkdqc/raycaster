mod keyboard_handler;
mod mouse;
mod timer;

use std::time::{Duration, Instant};
use timer::{Timer, TimerPollResult};

pub use keyboard_handler::KeyboardHandler;
pub use mouse::Mouse;

use crate::gameworld::GameWorld;

use speedy2d::{
    Graphics2D,
    dimen::Vector2,
    shape::Rectangle,
    window::{WindowHandler, WindowHelper, WindowStartupInfo},
};

pub struct Speedy2DApp {
    fps: u32,
    draw_timer: Timer,
    update_timer: Timer,
    earlier: Instant,
    keyboard_handler: KeyboardHandler,
    mouse: Mouse,
    game_world: GameWorld,
    layout: u8,
}

type NextUpdateAt = Instant;

impl Speedy2DApp {
    const DEFAULT_FPS: u32 = 90;
    const UPDATE_HZ: u32 = 30;

    pub fn new() -> Self {
        let fps = Speedy2DApp::DEFAULT_FPS;
        let draw_timer = Timer::new(fps as f32);
        let update_timer = Timer::new(Speedy2DApp::UPDATE_HZ as f32);
        let keyboard_handler = KeyboardHandler::new();
        let mouse = Mouse::new();
        let game_world = GameWorld::new();

        Self {
            fps,
            draw_timer,
            update_timer,
            earlier: Instant::now(),
            keyboard_handler,
            mouse,
            game_world,
            layout: 0,
        }
    }

    pub fn change_fps(&mut self, new_fps: u32) {
        self.fps = new_fps;
        self.draw_timer = Timer::new(new_fps as f32);
    }

    fn update(&mut self) -> NextUpdateAt {
        match self.update_timer.poll() {
            TimerPollResult::Ready { delta_ms } => {
                //Measures FPS. TODO: There should be a GameLoop struct with this info and the update/draw
                //function
                unsafe {
                    static FPS_INTERVAL_S: f32 = 5.0;
                    static mut UPDATE_TIME: f32 = 0.0;
                    static mut UPDATE_COUNT: u32 = 0;
                    UPDATE_TIME += delta_ms;
                    UPDATE_COUNT += 1;
                    if UPDATE_TIME >= FPS_INTERVAL_S * 1000.0 {
                        let current_fps = delta_ms.recip() * 1000.0;
                        let avg_fps: f32 = (UPDATE_TIME / UPDATE_COUNT as f32).recip() * 1000.0;

                        log::debug!("<Update> Current FPS: {}", current_fps);
                        log::debug!("<Update> Average /5s: {}", avg_fps);
                        UPDATE_TIME = 0.0;
                        UPDATE_COUNT = 0;
                    }
                }

                self.game_world
                    .update(delta_ms / 1000.0, &self.keyboard_handler, &self.mouse);

                self.update_timer.reset();
                Instant::now() + Duration::from_millis((1.0 / self.update_timer.hz_s()) as u64)
            }
            TimerPollResult::Remaining { ms_remaining } => {
                Instant::now() + Duration::from_millis(ms_remaining as u64)
            }
        }
    }

    fn draw(&self, helper: &mut WindowHelper, graphics: &mut Graphics2D) -> NextUpdateAt {
        let window_size = helper.get_size_pixels();

        match self.draw_timer.poll() {
            TimerPollResult::Ready { delta_ms } => {
                //Measures FPS. TODO: There should be a GameLoop struct with this info and the update/draw
                //function
                unsafe {
                    static FPS_INTERVAL_S: f32 = 5.0;
                    static mut UPDATE_TIME: f32 = 0.0;
                    static mut UPDATE_COUNT: u32 = 0;
                    UPDATE_TIME += delta_ms;
                    UPDATE_COUNT += 1;
                    if UPDATE_TIME >= FPS_INTERVAL_S * 1000.0 {
                        let current_fps = (delta_ms).recip() * 1000.0;
                        let avg_fps: f32 = (UPDATE_TIME / UPDATE_COUNT as f32).recip() * 1000.0;

                        log::debug!("<Draw> Current FPS: {}", current_fps);
                        log::debug!("<Draw> Average /5s: {}", avg_fps);
                        UPDATE_TIME = 0.0;
                        UPDATE_COUNT = 0;
                    }
                }

                let left_clip = Rectangle::new(
                    Vector2::new(0, 0),
                    Vector2::new(window_size.x as i32 / 2, window_size.y as i32),
                );
                let right_clip = Rectangle::new(
                    Vector2::new(window_size.x as i32 / 2, 0),
                    Vector2::new(window_size.x as i32, window_size.y as i32),
                );

                if self.layout == 0 {
                    self.game_world.draw_raycast_dda(None, helper, graphics);
                } else if self.layout == 1 {
                    self.game_world
                        .draw_topdown_dda(Some(&left_clip), helper, graphics);
                    self.game_world
                        .draw_raycast_dda(Some(&right_clip), helper, graphics);
                } else if self.layout == 2 {
                    self.game_world.draw_topdown_dda(None, helper, graphics);
                }

                self.draw_timer.reset();
                Instant::now() + Duration::from_millis((1.0 / self.update_timer.hz_s()) as u64)
            }
            TimerPollResult::Remaining { ms_remaining } => {
                Instant::now() + Duration::from_millis(ms_remaining as u64)
            }
        }
    }
}

impl Default for Speedy2DApp {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowHandler for Speedy2DApp {
    fn on_start(&mut self, _helper: &mut WindowHelper, info: WindowStartupInfo) {
        log::debug!("WindowInfo: {info:?}");
    }

    fn on_draw(&mut self, helper: &mut WindowHelper, graphics: &mut Graphics2D) {
        let elapsed = Instant::now().duration_since(self.earlier).as_secs_f32();
        self.earlier = Instant::now();

        let loops = [self.update(), self.draw(helper, graphics)];

        let next_timer_at = *loops
            .iter()
            .min()
            .expect("Finding minimum of constant vector 'loops' ");

        std::thread::sleep(next_timer_at - Instant::now());

        graphics.set_clip(None);
        helper.request_redraw();
    }

    fn on_keyboard_char(&mut self, _: &mut WindowHelper<()>, unicode_codepoint: char) {
        if unicode_codepoint == 'm' {
            self.layout += 1;
            self.layout %= 3;
            log::info!("Changed layout!: {}", self.layout);
        }
        if unicode_codepoint == 'v' {
            self.fps %= 1000;
            self.fps += 100;
            self.draw_timer = Timer::new(self.fps as f32);
        }
    }

    // TODO: Virtual keycodes are shit.
    fn on_key_down(
        &mut self,
        _: &mut WindowHelper<()>,
        virtual_key_code: Option<speedy2d::window::VirtualKeyCode>,
        _: speedy2d::window::KeyScancode,
    ) {
        self.keyboard_handler
            .keydown(virtual_key_code.expect("Unknown virtual_key_code"));
    }
    fn on_key_up(
        &mut self,
        _: &mut WindowHelper<()>,
        virtual_key_code: Option<speedy2d::window::VirtualKeyCode>,
        _: speedy2d::window::KeyScancode,
    ) {
        self.keyboard_handler
            .keyup(virtual_key_code.expect("unknown virtual_key_code"));
    }

    fn on_mouse_move(&mut self, _: &mut WindowHelper<()>, position: speedy2d::dimen::Vec2) {
        self.mouse.update(position);
    }
}
