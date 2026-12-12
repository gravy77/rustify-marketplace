//! Bookmarks: save a moment in a song and jump straight back to it later.
//!
//! A clean-room take on the idea behind Spicetify's Bookmark extension.

use kit::{clock, command, cut, panel, status};
use serde_json::{Value, json};

kit::export_plugin!();

const MAX: usize = 30;
const SHOWN: usize = 10;

#[derive(Clone)]
struct Mark {
    uri: String,
    title: String,
    artist: String,
    pos: u64,
}

#[derive(Default)]
pub struct State {
    marks: Vec<Mark>,
    sel: usize,
    uri: String,
    title: String,
    artist: String,
    /// Waiting for this song to start, then seek to the position.
    pending: Option<(String, u64)>,
}

fn save(s: &State) -> Value {
    let marks: Vec<Value> =
        s.marks.iter().map(|m| json!({ "uri": m.uri, "title": m.title, "artist": m.artist, "pos": m.pos })).collect();
    json!({ "save": { "marks": marks } })
}

fn view(s: &State) -> Value {
    let mut lines = Vec::new();
    if s.marks.is_empty() {
        lines.push("No bookmarks yet. Press Bookmark while a song plays to save that moment.".to_string());
    } else {
        // Keep the selection in view.
        let first = s.sel.saturating_sub(SHOWN - 1);
        for (i, m) in s.marks.iter().enumerate().skip(first).take(SHOWN) {
            let marker = if i == s.sel { "▶" } else { "·" };
            lines.push(format!("{marker} {} · {} · {}", clock(m.pos), cut(&m.title, 50), cut(&m.artist, 40)));
        }
        if s.marks.len() > SHOWN {
            lines.push(format!("{} of {} bookmarks", s.sel + 1, s.marks.len()));
        }
    }
    let buttons = vec!["Bookmark".into(), "Play selected".into(), "Select next".into(), "Delete selected".into()];
    panel("Bookmarks", lines, buttons)
}

pub fn handle(s: &mut State, ev: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    match ev["type"].as_str() {
        Some("load") => {
            s.marks = ev["saved"]["marks"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|m| {
                    Some(Mark {
                        uri: m["uri"].as_str()?.to_string(),
                        title: m["title"].as_str().unwrap_or("").to_string(),
                        artist: m["artist"].as_str().unwrap_or("").to_string(),
                        pos: m["pos"].as_u64().unwrap_or(0),
                    })
                })
                .take(MAX)
                .collect();
        }
        Some("track_changed") => {
            let t = kit::track(ev);
            s.uri = t.uri.to_string();
            s.title = t.title.to_string();
            s.artist = t.artist.to_string();
            if let Some((uri, pos)) = s.pending.take() {
                if uri == t.uri {
                    out.push(json!({ "command": "seek", "position_ms": pos }));
                    out.push(status(format!("Jumped to {} in {}", clock(pos), cut(t.title, 60))));
                } else {
                    s.pending = Some((uri, pos));
                }
            }
        }
        Some("button") => {
            let uri = ev["uri"].as_str().unwrap_or("");
            let pos = ev["position_ms"].as_u64().unwrap_or(0);
            match kit::button(ev) {
                Some(0) if !uri.starts_with("spotify:track:") => out.push(status("Only songs can be bookmarked")),
                Some(0) => {
                    let (title, artist) =
                        if uri == s.uri { (s.title.clone(), s.artist.clone()) } else { (uri.to_string(), String::new()) };
                    s.marks.retain(|m| !(m.uri == uri && m.pos.abs_diff(pos) < 5_000));
                    s.marks.insert(0, Mark { uri: uri.into(), title, artist, pos });
                    s.marks.truncate(MAX);
                    s.sel = 0;
                    out.push(status(format!("Bookmarked {} at {}", cut(&s.title, 60), clock(pos))));
                    out.push(save(s));
                }
                Some(1) => {
                    if let Some(m) = s.marks.get(s.sel).cloned() {
                        if m.uri == uri {
                            out.push(json!({ "command": "seek", "position_ms": m.pos }));
                        } else {
                            s.pending = Some((m.uri.clone(), m.pos));
                            out.push(json!({ "queue": m.uri }));
                            out.push(command("skip_next"));
                            out.push(status(format!("Playing {} from {}", cut(&m.title, 60), clock(m.pos))));
                        }
                    }
                }
                Some(2) if !s.marks.is_empty() => s.sel = (s.sel + 1) % s.marks.len(),
                Some(3) if s.sel < s.marks.len() => {
                    s.marks.remove(s.sel);
                    s.sel = s.sel.min(s.marks.len().saturating_sub(1));
                    out.push(save(s));
                }
                _ => {}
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

    fn start(s: &mut State, uri: &str, title: &str) -> Vec<Value> {
        handle(s, &json!({ "type": "track_changed", "track": { "uri": uri, "title": title, "artist": "A" } }))
    }

    fn press(s: &mut State, i: usize, uri: &str, pos: u64) -> Vec<Value> {
        handle(s, &json!({ "type": "button", "index": i, "uri": uri, "position_ms": pos }))
    }

    #[test]
    fn bookmarks_and_jumps_back() {
        let mut s = State::default();
        start(&mut s, "spotify:track:a", "Song A");
        press(&mut s, 0, "spotify:track:a", 83_000);
        assert_eq!(s.marks.len(), 1);
        start(&mut s, "spotify:track:b", "Song B");
        let acts = press(&mut s, 1, "spotify:track:b", 1_000);
        assert!(acts.iter().any(|a| a["queue"] == "spotify:track:a"));
        assert!(acts.iter().any(|a| a["command"] == "skip_next"));
        let acts = start(&mut s, "spotify:track:a", "Song A");
        assert!(acts.iter().any(|a| a["command"] == "seek" && a["position_ms"] == 83_000));
    }

    #[test]
    fn same_song_seeks_directly_and_delete_works() {
        let mut s = State::default();
        start(&mut s, "spotify:track:a", "Song A");
        press(&mut s, 0, "spotify:track:a", 60_000);
        let acts = press(&mut s, 1, "spotify:track:a", 120_000);
        assert!(acts.iter().any(|a| a["command"] == "seek" && a["position_ms"] == 60_000));
        assert!(acts.iter().all(|a| a["queue"].is_null()));
        press(&mut s, 3, "spotify:track:a", 0);
        assert!(s.marks.is_empty());
    }

    #[test]
    fn restores_saved_marks() {
        let mut s = State::default();
        handle(&mut s, &json!({ "type": "load", "saved": { "marks": [{ "uri": "spotify:track:x", "title": "X", "pos": 5 }] } }));
        assert_eq!(s.marks.len(), 1);
    }
}
