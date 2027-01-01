//! The demo song in a window: `cargo run --release --example window`.
//! Space pauses, left and right seek, the wheel scrolls.
use lyric_canvas::Canvas;
use minifb::{Key, KeyRepeat, Window, WindowOptions};
use std::time::Instant;

#[path = "shared/song.rs"]
mod song;

fn main() -> Result<(), minifb::Error> {
    let options = WindowOptions {
        resize: true,
        ..WindowOptions::default()
    };
    let mut window = Window::new("lyric-canvas", 1100, 620, options)?;
    window.set_target_fps(60);
    let mut canvas = Canvas::default();
    canvas.set_lines(song::lines(), true);
    let (mut position, mut playing, mut last) = (0.0, true, Instant::now());
    let mut pixels = Vec::new();
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let passed = last.elapsed().as_secs_f64();
        last = Instant::now();
        if playing {
            position = (position + passed * 1000.0) % song::LENGTH_MS;
        }
        if window.is_key_pressed(Key::Space, KeyRepeat::No) {
            playing = !playing;
        }
        for (key, by) in [(Key::Left, -2000.0), (Key::Right, 2000.0)] {
            if window.is_key_pressed(key, KeyRepeat::Yes) {
                position = (position + by).clamp(0.0, song::LENGTH_MS);
            }
        }
        if let Some((_, wheel)) = window.get_scroll_wheel() {
            canvas.scroll_by(-wheel * 40.0);
        }
        let (width, height) = window.get_size();
        canvas.resize(width, height, 1.0);
        canvas.frame(position, passed as f32);
        pixels.clear();
        pixels.extend(canvas.light().0.iter().enumerate().map(|(i, &light)| {
            // White text over a quiet blue that deepens downwards.
            let down = (i / width.max(1)) as f32 / height.max(1) as f32;
            let mix = |base: f32| {
                let light = f32::from(light) / 255.0;
                (base * (1.0 - 0.6 * down) * (1.0 - light) + 255.0 * light) as u32
            };
            mix(24.0) << 16 | mix(52.0) << 8 | mix(78.0)
        }));
        window.update_with_buffer(&pixels, width, height)?;
    }
    Ok(())
}
