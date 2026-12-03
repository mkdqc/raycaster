mod app;
mod gameworld;
mod raycast;
mod vec2;

use app::SDLApp;

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let level_filepath = std::env::args()
        .nth(1)
        .unwrap_or("levels/level.dat".to_owned());

    let mut sdl_app = SDLApp::new(f32::INFINITY, &level_filepath)?;

    sdl_app.run_loop();

    Ok(())
}
