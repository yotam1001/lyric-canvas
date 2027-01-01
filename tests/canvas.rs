//! Seeking, resting and text of every kind, without a window.
use lyric_canvas::{Canvas, Line, TimedWord};

/// A line whose words take `each` milliseconds.
fn sung(text: &str, start: f64, each: f64) -> Line {
    let words: Vec<_> = text
        .split(' ')
        .enumerate()
        .map(|(i, word)| TimedWord {
            text: word.into(),
            start: start + each * i as f64,
            end: start + each * (i + 1) as f64,
            joined: false,
        })
        .collect();
    Line {
        text: text.into(),
        start,
        end: start + each * words.len() as f64,
        words,
    }
}
#[test]
fn the_canvas_follows_seeks_and_handles_any_text() {
    let mut canvas = Canvas::default();
    canvas.resize(600, 400, 1.0);
    let pictures = |canvas: &mut Canvas, path: &[f64]| {
        for &at in path {
            canvas.frame(at, 0.016);
        }
        // Let the page finish gliding, with the song standing still.
        for _ in 0..600 {
            canvas.frame(path[path.len() - 1], 0.016);
        }
        assert!(!canvas.moving());
        canvas.light().0.to_vec()
    };
    let lines = vec![
        sung("One two three", 1000.0, 300.0),
        sung("Four five six", 2000.0, 1500.0),
        sung("Seven eight", 12000.0, 300.0),
    ];
    canvas.set_lines(lines.clone(), true);
    let straight = pictures(&mut canvas, &[2700.0]);
    assert!(straight.iter().any(|&light| light > 200));
    // Seeking back from later on leaves nothing behind.
    let back = pictures(&mut canvas, &[12100.0, 12116.0, 2700.0]);
    let far = straight
        .iter()
        .zip(&back)
        .filter(|(a, b)| a.abs_diff(**b) > 3)
        .count();
    assert_eq!(far, 0);
    // A place for every line, one below the other.
    let places = canvas.places();
    assert!(places
        .windows(2)
        .all(|p| p[0].top + p[0].height <= p[1].top));

    // Right to left, combining, without spaces, emoji, empty, and endless words.
    let odd = [
        "\u{5e9}\u{5dc}\u{5d5}\u{5dd} \u{5e2}\u{5d5}\u{5dc}\u{5dd}",
        "\u{645}\u{631}\u{62d}\u{628}\u{627}",
        "\u{928}\u{92e}\u{938}\u{94d}\u{924}\u{947}",
        "\u{541b}\u{306e}\u{58f0}\u{304c}",
        "\u{1f30a} wave",
        "",
        &"a".repeat(300),
    ];
    for synced in [true, false] {
        let lines = odd
            .iter()
            .enumerate()
            .map(|(i, text)| sung(text, i as f64 * 2000.0, 1200.0))
            .collect();
        canvas.set_lines(lines, synced);
        for at in 0..20 {
            canvas.frame(f64::from(at) * 700.0, 0.016);
        }
    }
    canvas.resize(1, 1, 2.0);
    canvas.frame(0.0, 0.016);
    canvas.resize(0, 0, 1.0);
    canvas.frame(0.0, 0.016);
}
