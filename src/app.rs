mod timer;

use std::time::{Duration, Instant};

use sdl3::{EventPump, Sdl, event::Event, keyboard::KeyboardState, render::Canvas, video::Window};
use timer::Timer;

use crate::{app::timer::TimerPollResult, gameworld::GameWorld};

pub struct SDLApp {
    fps_cap: f32,
    draw_timer: Timer,
    update_timer: Timer,

    last_sdl_loop_at: Instant,
    last_draw_loop_at: Instant,
    last_update_loop_at: Instant,

    sdl_context: Sdl,
    canvas: Canvas<Window>,
    event_pump: EventPump,
    game_world: GameWorld,
}

type NextUpdateAt = Instant;

impl SDLApp {
    const UPDATE_HZ: u32 = 120;

    pub fn new(fps_cap: f32, level_file_path: &str) -> anyhow::Result<Self> {
        let fps_cap = fps_cap.floor();
        let draw_timer = Timer::new(fps_cap);
        let update_timer = Timer::new(SDLApp::UPDATE_HZ as f32);

        let last_sdl_loop_at = Instant::now();
        let last_draw_loop_at = Instant::now();
        let last_update_loop_at = Instant::now();

        let sdl_context = sdl3::init()?;
        let canvas = sdl_context
            .video()?
            .window("SDL Window", 1920, 1080)
            .position_centered()
            .resizable()
            .build()?
            .into_canvas();
        let event_pump = sdl_context.event_pump().expect("Could not get event_pump");

        let game_world = GameWorld::new(level_file_path);

        Ok(Self {
            fps_cap,
            draw_timer,
            update_timer,

            last_sdl_loop_at,
            last_draw_loop_at,
            last_update_loop_at,

            sdl_context,
            canvas,
            event_pump,

            game_world,
        })
    }

    pub fn change_fps(&mut self, new_fps: u32) {
        self.fps_cap = new_fps as f32;
        self.draw_timer = Timer::new(new_fps as f32);
    }

    pub fn run_loop(&mut self) {
        loop {
            let _delta_ms = Instant::now()
                .duration_since(self.last_sdl_loop_at)
                .as_millis() as f32;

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

            self.last_sdl_loop_at = Instant::now();
            // NOTE: <ROOM FOR OPTIMIZATION> This is inefficient. We know from loops which loop should be called next but
            // we always run the update poll & then the draw poll anyway why not run the right loop
            // now?? idc rn
            std::thread::sleep(next_timer_at - Instant::now());
        }
    }

    fn update(&mut self, keyboard_state: &KeyboardState) -> NextUpdateAt {
        match self.update_timer.poll() {
            TimerPollResult::Ready { delta_ms } => {
                self.last_update_loop_at = Instant::now();
                let _delta_ms = Instant::now()
                    .duration_since(self.last_update_loop_at)
                    .as_millis() as f32;

                self.game_world.update(delta_ms / 1000.0, keyboard_state);

                self.update_timer.reset();
                Instant::now() + Duration::from_secs_f32(1.0 / self.update_timer.hz_s())
            }
            TimerPollResult::Remaining { ms_remaining } => {
                Instant::now() + Duration::from_millis(ms_remaining as u64)
            }
        }
    }

    fn draw(&mut self) -> NextUpdateAt {
        match self.draw_timer.poll() {
            TimerPollResult::Ready { delta_ms: _ } => {
                let delta_s = Instant::now()
                    .duration_since(self.last_draw_loop_at)
                    .as_secs_f32();
                self.last_draw_loop_at = Instant::now();

                // TODO: Timers should really handle this on their own
                static mut CUMULATED_DELTA: f32 = 0.0;
                unsafe {
                    CUMULATED_DELTA += delta_s;
                    if CUMULATED_DELTA >= 5.0 {
                        log::debug!("<Draw> FPS: {}", delta_s.recip());
                        CUMULATED_DELTA = 0.0;
                    }
                }

                //self.game_world.draw_topdown_dda(&mut self.canvas);
                self.game_world.draw_raycast_dda(&mut self.canvas);
                self.canvas.present();

                self.draw_timer.reset();
                Instant::now() + Duration::from_secs_f32(1.0 / self.draw_timer.hz_s())
            }
            TimerPollResult::Remaining { ms_remaining } => {
                Instant::now() + Duration::from_millis(ms_remaining as u64)
            }
        }
    }
}
