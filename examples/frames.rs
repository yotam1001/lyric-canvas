//! Writes the demo song to standard output as 60 frames a second of raw grey,
//! 1000x560, and its frame times to standard error. To make a video:
//!
//! cargo run --release --example frames | ffmpeg -f rawvideo -pix_fmt gray \
//!     -s 1000x560 -r 60 -i - lyrics.mp4
use lyric_canvas::Canvas;
use std::{io::Write, time::Instant};

#[path = "shared/song.rs"]
mod song;

fn main() -> std::io::Result<()> {
    let mut canvas = Canvas::default();
    canvas.resize(1000, 560, 1.0);
    canvas.set_lines(song::lines(), true);
    let mut out = std::io::stdout().lock();
    let mut times = Vec::new();
    for frame in 0..(song::LENGTH_MS * 0.06) as u32 {
        let start = Instant::now();
        canvas.frame(f64::from(frame) * 1000.0 / 60.0, 1.0 / 60.0);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        out.write_all(canvas.light().0)?;
    }
    times.sort_by(f64::total_cmp);
    let share = |part: f64| times[((times.len() - 1) as f64 * part) as usize];
    eprintln!(
        "ms a frame: median {:.2}, 95% {:.2}, slowest {:.2}",
        share(0.5),
        share(0.95),
        share(1.0)
    );
    Ok(())
}
