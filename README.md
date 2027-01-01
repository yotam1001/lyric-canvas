# lyric-canvas

Animated word-by-word lyrics in Rust, drawn on the CPU, for any interface.

![Words swell, fill and glow as they are sung, and three dots count down a break](docs/demo.gif)

- Words swell, rise, fill and glow as they are sung. Held words ripple letter by letter.
- Lines blur and dim the further they are from the current one, and glide as the song moves.
- Three dots light up in turn during instrumental breaks.
- Word-timed, line-timed and plain lyrics, in any script your system has fonts for.
- No GPU, web view or windowing library. It paints one byte of coverage a pixel; you tint it and show it.

It was made for [Tide](https://github.com/yotam1001/tide-music), a desktop music player, because its interface toolkit's software renderer cannot scale or blur text.

## Use

```toml
[dependencies]
lyric-canvas = { git = "https://github.com/yotam1001/lyric-canvas" }
```

```rust
use lyric_canvas::{Canvas, Line, TimedWord};

let mut canvas = Canvas::default();
canvas.resize(width, height, scale);      // device pixels, and pixels per logical pixel
canvas.set_lines(lines, true);            // Vec<Line>, times in milliseconds

// Every frame:
canvas.frame(position_ms, seconds_since_last_frame);
canvas.tint([255, 255, 255], &mut rgba);  // premultiplied RGBA
```

When the song is paused, stop drawing once `canvas.moving()` is false. `places()` and `scrolled()` tell you which line was clicked. Players often report their position only a few times a second: run your own clock between reports, or the fill will stutter.

Bring your own lyrics; this does not fetch or parse them.

## Try it

```
cargo run --release --example window
```

Space pauses, the arrow keys seek, the wheel scrolls. The song is made up. `--example frames` writes raw video for ffmpeg.

## Speed

The demo at 1000x560, on the author's desktop PC: median 0.7 ms a frame, 95% under 2 ms, slowest 6.6 ms. Time grows with the size of the page.

## Limits

- No right-aligned duet lines or background vocals yet.
- One text colour. No vertical or ruby text.
- Version 0.1: the interface may change.

## Credit and licence

The look and motion follow [Spicy Lyrics](https://github.com/Spikerko/spicy-lyrics) by Spikerko, a Spicetify extension, which is AGPL-3.0. This is a separate program in Rust, written after studying that project's source and stylesheet and compared with it frame by frame. Its timing values, such as spring settings and animation curves, come from there. It is not affiliated with or endorsed by Spicy Lyrics.

lyric-canvas is under the [GNU Affero General Public License v3.0](LICENSE). Programs that include it must follow that licence too.

The embedded font is a renamed subset of Inter Bold, under the [SIL Open Font License 1.1](assets/FONT-LICENSE.txt).

Most of the code was written with an AI assistant (Claude), directed by the author.
