//! Listening Stats: all-time listening time, plays, top artists and top songs,
//! kept between sessions. Everything stays on your PC.
//!
//! A clean-room take on the idea behind Spicetify's Stats custom app.

use kit::{cut, duration, main_artist, panel};
use serde_json::{Value, json};
use std::collections::HashMap;

kit::export_plugin!();

/// A song counts as played after this much listening.
const PLAY_MS: u64 = 30_000;
/// Kept in the save file (it must stay under 64 KB).
const KEEP_SONGS: usize = 200;
const KEEP_ARTISTS: usize = 200;
const TOP: usize = 10;

#[derive(Default, Clone)]
struct Song {
    title: String,
    artist: String,
    plays: u64,
}

#[derive(Default, Clone)]
struct Artist {
    plays: u64,
    ms: u64,
}

#[derive(Default)]
pub struct State {
    total_ms: u64,
    plays: u64,
    songs: HashMap<String, Song>,
    artists: HashMap<String, Artist>,
    uri: String,
    title: String,
    artist: String,
    heard_ms: u64,
    counted: bool,
    view: usize,
    confirm_reset: bool,
    dirty: bool,
}

fn top_artists(s: &State) -> Vec<(&String, &Artist)> {
    let mut v: Vec<_> = s.artists.iter().collect();
    v.sort_by(|a, b| b.1.plays.cmp(&a.1.plays).then(b.1.ms.cmp(&a.1.ms)).then(a.0.cmp(b.0)));
    v
}

fn top_songs(s: &State) -> Vec<(&String, &Song)> {
    let mut v: Vec<_> = s.songs.iter().collect();
    v.sort_by(|a, b| b.1.plays.cmp(&a.1.plays).then(a.1.title.cmp(&b.1.title)));
    v
}

fn save(s: &State) -> Value {
    let songs: Vec<Value> = top_songs(s)
        .into_iter()
        .take(KEEP_SONGS)
        .map(|(u, x)| json!([u, cut(&x.title, 80), cut(&x.artist, 60), x.plays]))
        .collect();
    let artists: Vec<Value> =
        top_artists(s).into_iter().take(KEEP_ARTISTS).map(|(n, a)| json!([cut(n, 60), a.plays, a.ms])).collect();
    json!({ "save": { "total_ms": s.total_ms, "plays": s.plays, "songs": songs, "artists": artists } })
}

fn view(s: &State) -> Value {
    let mut lines = Vec::new();
    match s.view {
        1 => {
            for (i, (name, a)) in top_artists(s).into_iter().take(TOP).enumerate() {
                lines.push(format!("{}. {} · {} plays · {}", i + 1, cut(name, 50), a.plays, duration(a.ms)));
            }
        }
        2 => {
            for (i, (_, x)) in top_songs(s).into_iter().take(TOP).enumerate() {
                lines.push(format!("{}. {} · {} · {} plays", i + 1, cut(&x.title, 50), cut(&x.artist, 40), x.plays));
            }
        }
        _ => {
            lines.push(format!("Listening time: {}", duration(s.total_ms)));
            lines.push(format!("Songs played (30 s or more): {}", s.plays));
            lines.push(format!("Different artists: {}", s.artists.len()));
            if let Some((name, a)) = top_artists(s).first() {
                lines.push(format!("Top artist: {} ({} plays)", cut(name, 60), a.plays));
            }
            if let Some((_, x)) = top_songs(s).first() {
                lines.push(format!("Top song: {} by {} ({} plays)", cut(&x.title, 60), cut(&x.artist, 40), x.plays));
            }
        }
    }
    if lines.is_empty() {
        lines.push("Nothing yet. Songs count once you've heard 30 seconds.".into());
    }
    let buttons = vec![
        "Overview".into(),
        "Top artists".into(),
        "Top songs".into(),
        if s.confirm_reset { "Press again to reset" } else { "Reset" }.into(),
    ];
    panel("Listening Stats", lines, buttons)
}

pub fn handle(s: &mut State, ev: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    match ev["type"].as_str() {
        Some("load") => {
            let saved = &ev["saved"];
            s.total_ms = saved["total_ms"].as_u64().unwrap_or(0);
            s.plays = saved["plays"].as_u64().unwrap_or(0);
            for x in saved["songs"].as_array().into_iter().flatten() {
                if let Some(uri) = x[0].as_str() {
                    s.songs.insert(
                        uri.into(),
                        Song {
                            title: x[1].as_str().unwrap_or("").into(),
                            artist: x[2].as_str().unwrap_or("").into(),
                            plays: x[3].as_u64().unwrap_or(0),
                        },
                    );
                }
            }
            for x in saved["artists"].as_array().into_iter().flatten() {
                if let Some(name) = x[0].as_str() {
                    s.artists.insert(name.into(), Artist { plays: x[1].as_u64().unwrap_or(0), ms: x[2].as_u64().unwrap_or(0) });
                }
            }
        }
        Some("track_changed") => {
            if s.dirty {
                s.dirty = false;
                out.push(save(s));
            }
            let t = kit::track(ev);
            s.uri = t.uri.to_string();
            s.title = t.title.to_string();
            s.artist = main_artist(t.artist).to_string();
            s.heard_ms = 0;
            s.counted = false;
        }
        Some("tick") => {
            if ev["playing"] == true && ev["uri"] == s.uri.as_str() && !s.uri.is_empty() {
                // Cap a single step, in case the PC slept between ticks.
                let step = ev["elapsed_ms"].as_u64().unwrap_or(0).min(60_000);
                s.total_ms += step;
                s.heard_ms += step;
                s.dirty = true;
                if !s.artist.is_empty() {
                    s.artists.entry(s.artist.clone()).or_default().ms += step;
                }
                if !s.counted && s.heard_ms >= PLAY_MS {
                    s.counted = true;
                    s.plays += 1;
                    if !s.artist.is_empty() {
                        s.artists.entry(s.artist.clone()).or_default().plays += 1;
                    }
                    let song = s.songs.entry(s.uri.clone()).or_default();
                    song.title = s.title.clone();
                    song.artist = s.artist.clone();
                    song.plays += 1;
                    s.dirty = false;
                    out.push(save(s));
                }
            }
        }
        Some("button") => {
            let i = kit::button(ev);
            if i == Some(3) {
                if s.confirm_reset {
                    let keep = (s.uri.clone(), s.title.clone(), s.artist.clone());
                    *s = State::default();
                    (s.uri, s.title, s.artist) = keep;
                    s.counted = true;
                    out.push(save(s));
                } else {
                    s.confirm_reset = true;
                }
            } else {
                s.confirm_reset = false;
                if let Some(v) = i.filter(|&v| v < 3) {
                    s.view = v;
                }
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

    fn listen(s: &mut State, uri: &str, artist: &str, secs: u64) {
        handle(s, &json!({ "type": "track_changed", "track": { "uri": uri, "title": uri, "artist": artist } }));
        for _ in 0..secs / 5 {
            handle(s, &json!({ "type": "tick", "playing": true, "elapsed_ms": 5000, "uri": uri }));
        }
    }

    #[test]
    fn counts_plays_after_30_seconds() {
        let mut s = State::default();
        listen(&mut s, "a", "Queen, Bowie", 60);
        listen(&mut s, "b", "Queen", 20);
        listen(&mut s, "a", "Queen", 30);
        assert_eq!(s.plays, 2);
        assert_eq!(s.total_ms, 110_000);
        assert_eq!(s.artists["Queen"].plays, 2);
        assert_eq!(s.songs["a"].plays, 2);
        assert!(!s.songs.contains_key("b"));
    }

    #[test]
    fn save_round_trips_and_reset_needs_two_presses() {
        let mut s = State::default();
        listen(&mut s, "a", "Queen", 40);
        let saved = save(&s)["save"].clone();
        let mut s2 = State::default();
        handle(&mut s2, &json!({ "type": "load", "saved": saved }));
        assert_eq!((s2.plays, s2.total_ms, s2.songs["a"].plays), (1, 40_000, 1));
        handle(&mut s2, &json!({ "type": "button", "index": 3 }));
        assert_eq!(s2.plays, 1);
        handle(&mut s2, &json!({ "type": "button", "index": 3 }));
        assert_eq!(s2.plays, 0);
    }

    #[test]
    fn save_stays_under_64_kb() {
        let mut s = State::default();
        for i in 0..1000 {
            let long = "x".repeat(150);
            s.songs.insert(format!("spotify:track:{i:022}"), Song { title: long.clone(), artist: long.clone(), plays: i });
            s.artists.insert(format!("{long}{i}"), Artist { plays: i, ms: i * 1000 });
        }
        assert!(save(&s)["save"].to_string().len() < 64 * 1024);
    }
}
