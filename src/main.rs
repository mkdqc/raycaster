mod app;
mod gameworld;
mod vec2;

use app::Speedy2DApp;
use speedy2d::Window;

fn main() -> anyhow::Result<()> {
    env_logger::init();
    // let sdl = sdl3::init()?;
    // let context = sdl.video()?.window("SDL Window", 800, 800).build()?;
    // let mut canvas = context.into_canvas();

    Window::new_centered("Raycast Engine", (1920, 1080))
        .unwrap()
        .run_loop(Speedy2DApp::new())
}
