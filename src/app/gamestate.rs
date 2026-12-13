use sdl3::{
    EventPump,
    render::{Canvas, RenderTarget},
};

use super::MainMenuData;
use super::MeasuredTimer;
use super::PlayingStateData;

pub enum GameState {
    MainMenu(MainMenuData),
    Playing(PlayingStateData),
}

impl GameState {
    // Ugh there has a better way to do this.
    pub fn update_state(&mut self, delta_s: f32, event_pump: &EventPump) {
        match self {
            GameState::Playing(state) => state.update(delta_s, event_pump),
            GameState::MainMenu(state) => state.update(delta_s, event_pump),
        }
    }
    pub fn draw_state<T: RenderTarget>(&mut self, canvas: &mut Canvas<T>) {
        match self {
            GameState::Playing(state) => state.draw(canvas),
            GameState::MainMenu(state) => state.draw(canvas),
        }
    }

    pub fn draw_timer(&mut self) -> &mut MeasuredTimer {
        match self {
            GameState::Playing(state) => state.draw_timer(),
            GameState::MainMenu(state) => state.draw_timer(),
        }
    }
    pub fn update_timer(&mut self) -> &mut MeasuredTimer {
        match self {
            GameState::Playing(state) => state.update_timer(),
            GameState::MainMenu(state) => state.update_timer(),
        }
    }
}
