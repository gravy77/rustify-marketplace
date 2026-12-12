//! Skip Learner: notices songs you keep skipping in the first seconds and skips
//! them for you from then on. Listen to one all the way through and it's
//! forgiven.
//!
//! Inspired by Spicetify's Trash Bin, but it learns on its own.

use kit::{cut, panel, status};
use serde_json::{Value, json};
use std::collections::HashMap;

kit::export_plugin!();

const THRESHOLD: [u32; 3] = [2, 3, 5];
/// A change before this point counts as a skip...
const EARLY_MS: u64 = 30_000;
/// ...but not before this, so skips made by other plugins aren't counted.
const MIN_MS: u64 = 3_000;
const KEEP: usize = 400;

#[derive(Clone, Default)]
struct Entry {
    title: String,
    artist: String,
    skips: u32,
    /// Order learned, for "forget last".
    learned: u64,
}

pub struct State {
    on: bool,
    threshold: usize,
    songs: HashMap<String, Entry>,
    learned_seq: u64,
    uri: String,
    title: String,
    artist: String,
    duration_ms: u64,
    last_pos: u64,
    auto: bool,
    skipped: u32,
    confirm_clear: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            on: true,
            threshold: 1,
            songs: HashMap::new(),
            learned_seq: 0,
            uri: String::new(),
            title: String::new(),
            artist: String::new(),
            duration_ms: 0,
            last_pos: 0,
            auto: false,
            skipped: 0,
            confirm_clear: false,
        }
    }
}

fn limit(s: &State) -> u32 {
    THRESHOLD[s.threshold]
}

fn learned(s: &State) -> Vec<(&String, &Entry)> {
    let mut v: Vec<_> = s.songs.iter().filter(|(_, e)| e.skips >= limit(s)).collect();
    v.sort_by_key(|e| std::cmp::Reverse(e.1.learned));
    v
}

fn save(s: &State) -> Value {
    let mut v: Vec<_> = s.songs.iter().collect();
    v.sort_by(|a, b| b.1.skips.cmp(&a.1.skips).then(b.1.learned.cmp(&a.1.learned)));
    let songs: Vec<Value> = v
        .into_iter()
        .take(KEEP)
        .map(|(u, e)| json!([u, cut(&e.title, 60), cut(&e.artist, 40), e.skips, e.learned]))
        .collect();
    json!({ "save": { "on": s.on, "threshold": s.threshold, "seq": s.learned_seq, "songs": songs } })
}

fn view(s: &State) -> Value {
    let list = learned(s);
    let mut lines = vec![
        if s.on {
            format!("On. Songs you skip early {} times are skipped for you.", limit(s))
        } else {
            "Off. Still learning, but not skipping.".into()
        },
        format!("Learned {} songs · skipped {} this session", list.len(), s.skipped),
    ];
    for (_, e) in list.iter().take(6) {
        lines.push(format!("· {} · {}", cut(&e.title, 60), cut(&e.artist, 40)));
    }
    let buttons = vec![
        if s.on { "Turn off" } else { "Turn on" }.into(),
        format!("Learn after: {} skips", limit(s)),
        "Forget last learned".into(),
        if s.confirm_clear { "Press again to clear" } else { "Forget all" }.into(),
    ];
    panel("Skip Learner", lines, buttons)
}

/// Updates what we know about the song that just ended.
fn judge_previous(s: &mut State, out: &mut Vec<Value>) {
    if s.uri.is_empty() || s.auto || !s.uri.starts_with("spotify:track:") {
        return;
    }
    let early = EARLY_MS.min(s.duration_ms.saturating_mul(2) / 5).max(MIN_MS + 1);
    if s.last_pos >= MIN_MS && s.last_pos < early {
        s.learned_seq += 1;
        let seq = s.learned_seq;
        let limit = limit(s);
        let e = s.songs.entry(s.uri.clone()).or_default();
        e.title = s.title.clone();
        e.artist = s.artist.clone();
        e.skips += 1;
        if e.skips == limit {
            e.learned = seq;
            out.push(status(format!("Learned: {} will be skipped from now on", cut(&s.title, 60))));
        }
        out.push(save(s));
    } else if s.duration_ms > 0 && s.last_pos >= s.duration_ms * 4 / 5 && s.songs.remove(&s.uri).is_some() {
        out.push(save(s)); // Heard it through: forgiven.
    }
}

pub fn handle(s: &mut State, ev: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    match ev["type"].as_str() {
        Some("load") => {
            let saved = &ev["saved"];
            s.on = saved["on"].as_bool().unwrap_or(true);
            s.threshold = saved["threshold"].as_u64().map(|v| v as usize).filter(|&v| v < THRESHOLD.len()).unwrap_or(1);
            s.learned_seq = saved["seq"].as_u64().unwrap_or(0);
            for x in saved["songs"].as_array().into_iter().flatten() {
                if let Some(uri) = x[0].as_str() {
                    s.songs.insert(
                        uri.into(),
                        Entry {
                            title: x[1].as_str().unwrap_or("").into(),
                            artist: x[2].as_str().unwrap_or("").into(),
                            skips: x[3].as_u64().unwrap_or(0) as u32,
                            learned: x[4].as_u64().unwrap_or(0),
                        },
                    );
                }
            }
            out.push(json!({ "tick_ms": 1000 }));
        }
        Some("track_changed") => {
            judge_previous(s, &mut out);
            let t = kit::track(ev);
            s.uri = t.uri.to_string();
            s.title = t.title.to_string();
            s.artist = t.artist.to_string();
            s.duration_ms = t.duration_ms;
            s.last_pos = 0;
            s.auto = false;
            if s.on && s.songs.get(t.uri).is_some_and(|e| e.skips >= limit(s)) {
                s.auto = true;
                s.skipped += 1;
                out.push(json!({ "command": "skip_next" }));
                out.push(status(format!("Skipped {}: you usually skip it", cut(t.title, 60))));
            }
        }
        Some("tick") => {
            if ev["uri"] == s.uri.as_str() {
                s.last_pos = ev["position_ms"].as_u64().unwrap_or(s.last_pos);
            }
            return out; // Nothing on screen changes.
        }
        Some("button") => {
            let i = kit::button(ev);
            if i != Some(3) {
                s.confirm_clear = false;
            }
            match i {
                Some(0) => s.on = !s.on,
                Some(1) => s.threshold = (s.threshold + 1) % THRESHOLD.len(),
                Some(2) => {
                    if let Some(uri) = learned(s).first().map(|(u, _)| (*u).clone()) {
                        s.songs.remove(&uri);
                    }
                }
                Some(3) if s.confirm_clear => {
                    s.songs.clear();
                    s.confirm_clear = false;
                }
                Some(3) => s.confirm_clear = true,
                _ => {}
            }
            out.push(save(s));
        }
        _ => {}
    }
    out.push(view(s));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Starts `uri`, plays it to `pos` and returns whether the plugin skipped it.
    fn play(s: &mut State, uri: &str, pos: u64) -> bool {
        let ev = json!({ "type": "track_changed", "track": { "uri": uri, "title": uri, "artist": "A", "duration_ms": 200_000 } });
        let skipped = handle(s, &ev).iter().any(|a| a["command"] == "skip_next");
        if !skipped {
            handle(s, &json!({ "type": "tick", "uri": uri, "position_ms": pos, "playing": true }));
        }
        skipped
    }

    #[test]
    fn learns_after_three_early_skips() {
        let mut s = State::default();
        let a = "spotify:track:a";
        for _ in 0..3 {
            assert!(!play(&mut s, a, 8_000));
            play(&mut s, "spotify:track:other", 190_000);
        }
        assert!(play(&mut s, a, 0));
    }

    #[test]
    fn ignores_very_early_changes_and_forgives_full_listens() {
        let mut s = State::default();
        let a = "spotify:track:a";
        for _ in 0..5 {
            play(&mut s, a, 1_000); // another plugin skipping it
            play(&mut s, "spotify:track:o", 190_000);
        }
        assert!(!s.songs.contains_key(a));
        play(&mut s, a, 8_000);
        play(&mut s, "spotify:track:o", 190_000);
        play(&mut s, a, 190_000);
        play(&mut s, "spotify:track:o", 190_000);
        assert!(!s.songs.contains_key(a), "forgiven after a full listen");
    }

    #[test]
    fn forget_last_learned() {
        let mut s = State::default();
        for _ in 0..3 {
            play(&mut s, "spotify:track:a", 8_000);
            play(&mut s, "spotify:track:o", 190_000);
        }
        handle(&mut s, &json!({ "type": "button", "index": 2 }));
        assert!(!play(&mut s, "spotify:track:a", 8_000));
    }
}
