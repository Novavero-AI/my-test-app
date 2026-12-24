//! A window with northern lights in it. Esc closes it.

// Windows opens no console behind the window.
#![windows_subsystem = "windows"]

mod sky;

use minifb::{Key, Window, WindowOptions};
use std::time::Instant;

const WIDTH: usize = 960;
const HEIGHT: usize = 540;
const FRAMES_PER_SECOND: usize = 60;

fn main() -> Result<(), minifb::Error> {
    let mut window = Window::new("Hello, Windows", WIDTH, HEIGHT, WindowOptions::default())?;
    window.set_target_fps(FRAMES_PER_SECOND);

    let started = Instant::now();
    let mut pixels = vec![0; WIDTH * HEIGHT];
    while window.is_open() && !window.is_key_down(Key::Escape) {
        sky::draw(&mut pixels, WIDTH, started.elapsed().as_secs_f32());
        window.update_with_buffer(&pixels, WIDTH, HEIGHT)?;
    }
    Ok(())
}
