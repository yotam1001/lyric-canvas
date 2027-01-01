//! A made-up song, shared by the examples.
use lyric_canvas::{Line, TimedWord};

pub const LENGTH_MS: f64 = 26_000.0;

/// Each line: when it starts, and how long every word is held, in milliseconds.
const SONG: &[(u32, &str, &[u32])] = &[
    (
        3000,
        "Lanterns on the water, drifting slow",
        &[500, 200, 200, 600, 500, 1100],
    ),
    (
        6300,
        "I can hear the harbour calling me back home",
        &[180, 180, 260, 180, 480, 420, 200, 300, 1300],
    ),
    (
        13300,
        "Hold on, hold on, until the morning comes and all the lights go out",
        &[
            450, 750, 400, 900, 350, 180, 450, 500, 180, 220, 180, 400, 260, 900,
        ],
    ),
    (
        19700,
        "We were never really lost",
        &[250, 250, 450, 450, 1400],
    ),
    (
        22800,
        "Only waiting for the tide",
        &[400, 450, 200, 200, 1200],
    ),
];

pub fn lines() -> Vec<Line> {
    SONG.iter()
        .map(|&(start, text, held)| {
            let mut at = f64::from(start);
            let words = text.split(' ').zip(held).map(|(word, &held)| {
                let start = at;
                at += f64::from(held);
                TimedWord {
                    text: word.into(),
                    start,
                    end: at,
                    joined: false,
                }
            });
            let words: Vec<_> = words.collect();
            Line {
                text: text.into(),
                start: f64::from(start),
                end: at,
                words,
            }
        })
        .collect()
}
