mod timer;

use std::time::{Duration, Instant};

use sdl3::{
    EventPump, Sdl, event::Event, keyboard::KeyboardState, mouse::RelativeMouseState,
    render::Canvas, video::Window,
};
use timer::Timer;

use crate::{app::timer::TimerPollResult, gameworld::GameWorld, vec2::Vec2};

enum Layout {
    Topdown,
    Raycast,
}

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
    layout: Layout,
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
        let mut canvas = sdl_context
            .video()?
            .window("SDL Window", 1920, 1080)
            .input_grabbed()
            .position_centered()
            .resizable()
            .build()?
            .into_canvas();
        unsafe {
            let window = canvas.window_mut().raw();
            sdl3::sys::mouse::SDL_SetWindowRelativeMouseMode(window, true);
        }
        let event_pump = sdl_context.event_pump().expect("Could not get event_pump");
        let layout = Layout::Raycast;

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
            layout,

            game_world,
        })
    }

    pub fn change_fps(&mut self, new_fps: f32) {
        self.fps_cap = new_fps;
        self.draw_timer = Timer::new(new_fps);
    }

    pub fn set_relative_mouse_mode(&mut self, state: bool) {
        self.sdl_context
            .mouse()
            .set_relative_mouse_mode(self.canvas.window_mut(), state);
    }

    pub fn toggle_layout(&mut self) {
        match self.layout {
            Layout::Raycast => {
                self.layout = Layout::Topdown;
                self.set_relative_mouse_mode(false);
            }
            Layout::Topdown => {
                self.layout = Layout::Raycast;
                self.set_relative_mouse_mode(true);
            }
        }
    }

    pub fn run_loop(&mut self) {
        loop {
            let viewport = self.canvas.viewport();
            let _delta_ms = Instant::now()
                .duration_since(self.last_sdl_loop_at)
                .as_millis() as f32;

            // Handle keys
            use sdl3::keyboard::Keycode::*;
            while let Some(event) = self.event_pump.poll_event() {
                match event {
                    Event::Quit { .. }
                    | Event::KeyDown {
                        keycode: Some(Escape),
                        ..
                    } => return,
                    Event::KeyDown {
                        keycode: Some(Tab), ..
                    } => self.toggle_layout(),
                    Event::KeyDown {
                        keycode: Some(V), ..
                    } => {
                        self.fps_cap = (self.fps_cap + 100.0) % 600.0;
                        self.change_fps(self.fps_cap)
                    }
                    _ => {}
                }
            }

            // Handle game loops

            let loops = [self.update(), self.draw()];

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

    fn update(&mut self) -> NextUpdateAt {
        match self.update_timer.poll() {
            TimerPollResult::Ready { delta_ms } => {
                self.last_update_loop_at = Instant::now();
                let _delta_ms = Instant::now()
                    .duration_since(self.last_update_loop_at)
                    .as_millis() as f32;

                self.game_world.update(
                    delta_ms / 1000.0,
                    &sdl3::keyboard::KeyboardState::new(&self.event_pump),
                    &sdl3::mouse::RelativeMouseState::new(&self.event_pump),
                );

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
                // TODO: Timers should really handle this on their own
                let delta_s = Instant::now()
                    .duration_since(self.last_draw_loop_at)
                    .as_secs_f32();
                self.last_draw_loop_at = Instant::now();
                static mut CUMULATED_DELTA: f32 = 0.0;
                unsafe {
                    CUMULATED_DELTA += delta_s;
                    if CUMULATED_DELTA >= 5.0 {
                        log::debug!("<Draw> FPS: {}", delta_s.recip());
                        CUMULATED_DELTA = 0.0;
                    }
                }
                //^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

                match self.layout {
                    Layout::Topdown => self.game_world.draw_topdown_dda(&mut self.canvas),
                    Layout::Raycast => self.game_world.draw_raycast_dda(&mut self.canvas),
                }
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
