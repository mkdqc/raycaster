mod keyboard_handler;
mod mouse;
mod timer;

use std::time::{Duration, Instant};

use sdl3::{EventPump, Sdl, event::Event, keyboard::KeyboardState, render::Canvas, video::Window};
use timer::Timer;

use crate::{app::timer::TimerPollResult, gameworld::GameWorld};

pub struct SDLApp {
    fps_cap: u32,
    draw_timer: Timer,
    update_timer: Timer,
    earlier: Instant,
    sdl_context: Sdl,
    canvas: Canvas<Window>,
    event_pump: EventPump,
    game_world: GameWorld,
}

type NextUpdateAt = Instant;

impl SDLApp {
    const UPDATE_HZ: u32 = 120;

    pub fn new(fps_cap: u32, level_file_path: &str) -> anyhow::Result<Self> {
        let sdl_context = sdl3::init()?;
        let window = sdl_context
            .video()?
            .window("SDL Window", 1920, 1080)
            .position_centered()
            .build()?;
        let event_pump = sdl_context.event_pump().expect("Could not get event_pump");

        let canvas = window.into_canvas();
        let draw_timer = Timer::new(fps_cap as f32);
        let update_timer = Timer::new(SDLApp::UPDATE_HZ as f32);
        let game_world = GameWorld::new(level_file_path);

        Ok(Self {
            fps_cap,
            draw_timer,
            update_timer,
            earlier: Instant::now(),
            sdl_context,
            canvas,
            event_pump,
            game_world,
        })
    }

    pub fn change_fps(&mut self, new_fps: u32) {
        self.fps_cap = new_fps;
        self.draw_timer = Timer::new(new_fps as f32);
    }

    pub fn run_loop(&mut self) {
        loop {
            //let delta_ms = Instant::now().duration_since(self.earlier).as_millis() as f32;

            // Handle keys
            use sdl3::keyboard::Keycode::*;
            for event in self.event_pump.poll_iter() {
                match event {
                    Event::Quit { .. }
                    | Event::KeyDown {
                        keycode: Some(Escape),
                        ..
                    } => return,
                    _ => {}
                }
            }
            let keyboard_state = sdl3::keyboard::KeyboardState::new(&self.event_pump);

            // Handle game loops
            let loops = [self.update(&keyboard_state), self.draw()];

            let next_timer_at = *(loops
                .iter()
                .min()
                .expect("Finding minimum of constant vector 'loops' "));

            self.earlier = Instant::now();
            // NOTE: <ROOM FOR OPTIMIZATION> This is inefficient. We know from loops which loop should be called next but
            // we always run the update poll & then the draw poll anyway why not run the right loop
            // now?? idc rn
            std::thread::sleep(next_timer_at - Instant::now());
        }
    }

    fn update(&mut self, keyboard_state: &KeyboardState) -> NextUpdateAt {
        match self.update_timer.poll() {
            TimerPollResult::Ready { delta_ms } => {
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

                self.game_world.update(delta_ms / 1000.0, keyboard_state);

                self.update_timer.reset();
                Instant::now() + Duration::from_millis((1.0 / self.update_timer.hz_s()) as u64)
            }
            TimerPollResult::Remaining { ms_remaining } => {
                Instant::now() + Duration::from_millis(ms_remaining as u64)
            }
        }
    }

    fn draw(&mut self) -> NextUpdateAt {
        match self.draw_timer.poll() {
            TimerPollResult::Ready { delta_ms } => {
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

                //self.game_world.draw_topdown_dda(&mut self.canvas);
                self.game_world.draw_raycast_dda(&mut self.canvas);
                self.canvas.present();

                self.draw_timer.reset();
                Instant::now() + Duration::from_millis((1.0 / self.update_timer.hz_s()) as u64)
            }
            TimerPollResult::Remaining { ms_remaining } => {
                Instant::now() + Duration::from_millis(ms_remaining as u64)
            }
        }
    }
}
