//! Music Only: skips podcast episodes, very short tracks and, if you like,
//! skits and interludes, so a mix or an album keeps flowing.
//!
//! A clean-room take on the idea behind Spicetify's hide-podcasts extensions.

use kit::{command, cut, panel, status};
use serde_json::{Value, json};

kit::export_plugin!();

const RULES: [&str; 3] = ["Podcasts", "Under 60 s", "Skits & interludes"];
const SHORT_MS: u64 = 60_000;
const SKIT_WORDS: [&str; 3] = ["skit", "interlude", "intermission"];

pub struct State {
    on: [bool; 3],
    skipped: u32,
    last: String,
}

impl Default for State {
    fn default() -> Self {
        Self { on: [true, true, false], skipped: 0, last: String::new() }
    }
}

/// Which rule the track breaks, if any.
fn rule(on: &[bool; 3], uri: &str, title: &str, duration_ms: u64) -> Option<usize> {
    let title = title.to_lowercase();
    let is_word = |w: &str| {
        title.match_indices(w).any(|(i, _)| {
            let before = title[..i].chars().next_back();
            let after = title[i + w.len()..].chars().next();
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
        })
    };
    if on[0] && (uri.starts_with("spotify:episode:") || uri.starts_with("spotify:chapter:")) {
        Some(0)
    } else if on[1] && duration_ms > 0 && duration_ms < SHORT_MS && uri.starts_with("spotify:track:") {
        Some(1)
    } else if on[2] && SKIT_WORDS.iter().any(|w| is_word(w)) {
        Some(2)
    } else {
        None
    }
}

fn view(s: &State) -> Value {
    let mut lines = vec![format!("Skipped {} this session", s.skipped)];
    if !s.last.is_empty() {
        lines.push(format!("Last: {}", s.last));
    }
    let buttons = RULES.iter().zip(s.on).map(|(r, on)| format!("{r}: {}", if on { "skip" } else { "keep" })).collect();
    panel("Music Only", lines, buttons)
}

pub fn handle(s: &mut State, ev: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    match ev["type"].as_str() {
        Some("load") => {
            for (i, v) in ev["saved"]["on"].as_array().into_iter().flatten().take(3).enumerate() {
                s.on[i] = v.as_bool().unwrap_or(s.on[i]);
            }
        }
        Some("track_changed") => {
            let t = kit::track(ev);
            if let Some(i) = rule(&s.on, t.uri, t.title, t.duration_ms) {
                s.skipped += 1;
                s.last = format!("{} ({})", cut(t.title, 60), RULES[i].to_lowercase());
                out.push(command("skip_next"));
                out.push(status(format!("Skipped {}", s.last)));
            }
        }
        Some("button") => {
            if let Some(i) = kit::button(ev).filter(|&i| i < 3) {
                s.on[i] = !s.on[i];
                out.push(json!({ "save": { "on": s.on } }));
            }
        }
        _ => {}
    }
    out.push(view(s));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        let all = [true, true, true];
        assert_eq!(rule(&all, "spotify:episode:x", "Ep 4", 3_000_000), Some(0));
        assert_eq!(rule(&all, "spotify:track:x", "Intro", 40_000), Some(1));
        assert_eq!(rule(&all, "spotify:track:x", "Interlude (Rain)", 90_000), Some(2));
        assert_eq!(rule(&all, "spotify:track:x", "Mom's Skit", 90_000), Some(2));
        assert_eq!(rule(&all, "spotify:track:x", "Skittles", 200_000), None, "whole words only");
        assert_eq!(rule(&[true, true, false], "spotify:track:x", "Interlude", 90_000), None);
        assert_eq!(rule(&all, "spotify:track:x", "Song", 0), None, "unknown length");
    }
}
