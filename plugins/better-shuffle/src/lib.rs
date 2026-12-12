//! Better Shuffle: stops shuffle from replaying songs you just heard and from
//! stacking the same artist back to back.
//!
//! A clean-room take on the idea behind Spicetify's Shuffle+ extension. Rustify
//! plugins can't reorder the queue, so this skips past bad picks instead. Songs
//! from the same album in a row are left alone, so playing an album still works,
//! and a song you pick again right after it was skipped is kept.

use kit::{command, main_artist, panel, status};
use serde_json::{Value, json};
use std::collections::VecDeque;

kit::export_plugin!();

/// How many past songs count as "recent", per setting.
const MEMORY: [usize; 5] = [0, 25, 50, 100, 200];
/// How many previous artists to avoid, per setting.
const GAP: [usize; 4] = [0, 1, 2, 4];
/// Give up after this many skips in a row (small playlists, one-artist mixes).
const MAX_STREAK: u32 = 5;

pub struct State {
    on: bool,
    memory: usize,
    gap: usize,
    recent: VecDeque<String>,
    artists: VecDeque<String>,
    last_album: String,
    skipped_recently: VecDeque<String>,
    streak: u32,
    skipped: u32,
    note: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            on: true,
            memory: 2,
            gap: 2,
            recent: VecDeque::new(),
            artists: VecDeque::new(),
            last_album: String::new(),
            skipped_recently: VecDeque::new(),
            streak: 0,
            skipped: 0,
            note: String::new(),
        }
    }
}

fn save(s: &State) -> Value {
    json!({ "save": { "on": s.on, "memory": s.memory, "gap": s.gap, "recent": s.recent } })
}

fn view(s: &State) -> Value {
    let mut lines = vec![if s.on {
        "On. Turn on Shuffle in the player as well.".to_string()
    } else {
        "Off.".to_string()
    }];
    lines.push(match MEMORY[s.memory] {
        0 => "Repeats: allowed".into(),
        n => format!("Repeats: none within the last {n} songs"),
    });
    lines.push(match GAP[s.gap] {
        0 => "Artists: may play back to back".into(),
        1 => "Artists: never twice in a row (albums are left alone)".into(),
        n => format!("Artists: not again within {n} songs (albums are left alone)"),
    });
    lines.push(format!("Skipped {} picks this session", s.skipped));
    if !s.note.is_empty() {
        lines.push(s.note.clone());
    }
    let buttons = vec![
        if s.on { "Turn off" } else { "Turn on" }.to_string(),
        match MEMORY[s.memory] {
            0 => "Repeats: allow".into(),
            n => format!("Repeats: last {n}"),
        },
        match GAP[s.gap] {
            0 => "Artist gap: off".into(),
            n => format!("Artist gap: {n}"),
        },
        "Forget history".into(),
    ];
    panel("Better Shuffle", lines, buttons)
}

/// Why this pick should be skipped, if it should.
fn reason(s: &State, uri: &str, artist: &str, album: &str) -> Option<String> {
    let window = MEMORY[s.memory];
    if window > 0
        && let Some(ago) = s.recent.iter().rev().take(window).position(|u| u == uri)
    {
        return Some(match ago {
            0 => "it just played".into(),
            n => format!("played {} songs ago", n + 1),
        });
    }
    let gap = GAP[s.gap];
    let same_album = !album.is_empty() && album == s.last_album;
    if gap > 0 && !same_album && !artist.is_empty() && s.artists.iter().rev().take(gap).any(|a| a.eq_ignore_ascii_case(artist)) {
        return Some(format!("{artist} played moments ago"));
    }
    None
}

pub fn handle(s: &mut State, ev: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    match ev["type"].as_str() {
        Some("load") => {
            let saved = &ev["saved"];
            s.on = saved["on"].as_bool().unwrap_or(s.on);
            s.memory = saved["memory"].as_u64().map(|v| v as usize).filter(|&v| v < MEMORY.len()).unwrap_or(s.memory);
            s.gap = saved["gap"].as_u64().map(|v| v as usize).filter(|&v| v < GAP.len()).unwrap_or(s.gap);
            if let Some(list) = saved["recent"].as_array() {
                s.recent = list.iter().filter_map(|v| v.as_str().map(String::from)).collect();
            }
        }
        Some("track_changed") => {
            let t = kit::track(ev);
            let artist = main_artist(t.artist);
            let picked_again = s.skipped_recently.iter().any(|u| u == t.uri);
            let why = if !s.on || picked_again || s.streak >= MAX_STREAK { None } else { reason(s, t.uri, artist, t.album) };
            if let Some(why) = why {
                s.streak += 1;
                s.skipped += 1;
                s.skipped_recently.push_back(t.uri.to_string());
                if s.skipped_recently.len() > 5 {
                    s.skipped_recently.pop_front();
                }
                s.note = format!("Last skip: {} ({why}). Play it again to keep it.", kit::cut(t.title, 60));
                out.push(command("skip_next"));
                out.push(status(format!("Skipped {}: {why}", kit::cut(t.title, 60))));
            } else {
                if picked_again {
                    s.note = format!("Kept {}: you picked it again.", kit::cut(t.title, 60));
                    s.skipped_recently.retain(|u| u != t.uri);
                } else if s.on && s.streak >= MAX_STREAK {
                    s.note = "Let a song through after 5 skips in a row.".into();
                }
                s.streak = 0;
                s.recent.retain(|u| u != t.uri);
                s.recent.push_back(t.uri.to_string());
                while s.recent.len() > MEMORY[MEMORY.len() - 1] {
                    s.recent.pop_front();
                }
                s.artists.push_back(artist.to_string());
                if s.artists.len() > GAP[GAP.len() - 1] {
                    s.artists.pop_front();
                }
                s.last_album = t.album.to_string();
                out.push(save(s));
            }
        }
        Some("button") => {
            match kit::button(ev) {
                Some(0) => s.on = !s.on,
                Some(1) => s.memory = (s.memory + 1) % MEMORY.len(),
                Some(2) => s.gap = (s.gap + 1) % GAP.len(),
                Some(3) => {
                    s.recent.clear();
                    s.artists.clear();
                    s.last_album.clear();
                    s.note = "History cleared.".into();
                }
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

    fn play(s: &mut State, uri: &str, artist: &str, album: &str) -> bool {
        let ev = json!({ "type": "track_changed", "track": { "uri": uri, "title": uri, "artist": artist, "album": album } });
        handle(s, &ev).iter().any(|a| a["command"] == "skip_next")
    }

    #[test]
    fn skips_repeats_and_clumped_artists() {
        let mut s = State::default();
        assert!(!play(&mut s, "a", "Queen", "x"));
        assert!(!play(&mut s, "b", "Abba", "y"));
        assert!(play(&mut s, "a", "Queen", "x"), "repeat within 50 songs");
        assert!(play(&mut s, "c", "Abba, Queen", "z"), "same artist two songs in a row");
        assert!(!play(&mut s, "d", "Muse", "w"));
    }

    #[test]
    fn albums_play_through() {
        let mut s = State::default();
        for (i, uri) in ["t1", "t2", "t3", "t4"].iter().enumerate() {
            assert!(!play(&mut s, uri, "Muse", "Origin"), "track {i} of an album");
        }
    }

    #[test]
    fn keeps_a_song_picked_again_and_gives_up_after_a_streak() {
        let mut s = State::default();
        play(&mut s, "a", "Queen", "x");
        play(&mut s, "b", "Abba", "y");
        assert!(play(&mut s, "a", "Queen", "x"));
        assert!(!play(&mut s, "a", "Queen", "x"), "picked again");

        let mut s = State::default();
        play(&mut s, "a", "Queen", "x");
        for i in 0..MAX_STREAK {
            assert!(play(&mut s, &format!("q{i}"), "Queen", &format!("al{i}")));
        }
        assert!(!play(&mut s, "q9", "Queen", "al9"), "lets one through");
    }

    #[test]
    fn off_does_nothing_and_settings_survive_load() {
        let mut s = State::default();
        handle(&mut s, &json!({ "type": "button", "index": 0 }));
        play(&mut s, "a", "Queen", "x");
        assert!(!play(&mut s, "a", "Queen", "x"));
        let mut s2 = State::default();
        handle(&mut s2, &json!({ "type": "load", "saved": { "on": false, "memory": 4, "gap": 0, "recent": ["a"] } }));
        assert!(!s2.on && s2.memory == 4 && s2.gap == 0 && s2.recent.len() == 1);
    }
}
