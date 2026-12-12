//! Repeat Count: play the current song 2, 3 or 5 times, then carry on with the
//! rest of the queue. Repeat-one with a limit.

use kit::{cut, panel, status};
use serde_json::{Value, json};

kit::export_plugin!();

const TIMES: [u32; 3] = [2, 3, 5];
/// Restart this close to the end, so the song never rolls over to the next one.
const END_MARGIN_MS: u64 = 2_500;

#[derive(Default)]
pub struct State {
    uri: String,
    title: String,
    duration_ms: u64,
    target: Option<String>,
    left: u32,
}

fn view(s: &State) -> Value {
    let mut lines = Vec::new();
    if !s.title.is_empty() {
        lines.push(format!("Now: {}", cut(&s.title, 80)));
    }
    lines.push(match (&s.target, s.left) {
        (Some(_), 0) => "Last play. The queue carries on after this.".into(),
        (Some(_), 1) => "Plays 1 more time after this.".into(),
        (Some(_), n) => format!("Plays {n} more times after this."),
        (None, _) => "Choose how many times to play the current song.".into(),
    });
    let mut buttons: Vec<String> = TIMES.iter().map(|n| format!("Play ×{n}")).collect();
    buttons.push("Stop repeating".into());
    panel("Repeat Count", lines, buttons)
}

pub fn handle(s: &mut State, ev: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    match ev["type"].as_str() {
        Some("track_changed") => {
            let t = kit::track(ev);
            s.uri = t.uri.to_string();
            s.title = t.title.to_string();
            s.duration_ms = t.duration_ms;
            if s.target.as_deref().is_some_and(|u| u != t.uri) {
                s.target = None;
                s.left = 0;
                out.push(json!({ "tick_ms": 0 }));
            }
        }
        Some("tick") => {
            let pos = ev["position_ms"].as_u64().unwrap_or(0);
            if s.left > 0
                && ev["playing"] == true
                && s.target.as_deref() == ev["uri"].as_str()
                && s.duration_ms > END_MARGIN_MS * 2
                && pos + END_MARGIN_MS >= s.duration_ms
            {
                s.left -= 1;
                out.push(json!({ "command": "seek", "position_ms": 0 }));
                if s.left == 0 {
                    out.push(json!({ "tick_ms": 0 }));
                }
            }
        }
        Some("button") => match kit::button(ev) {
            Some(i) if i < TIMES.len() && !s.uri.is_empty() => {
                s.target = Some(s.uri.clone());
                s.left = TIMES[i] - 1;
                out.push(json!({ "tick_ms": 500 }));
                out.push(status(format!("Playing {} ×{}", cut(&s.title, 60), TIMES[i])));
            }
            Some(3) => {
                s.target = None;
                s.left = 0;
                out.push(json!({ "tick_ms": 0 }));
            }
            _ => {}
        },
        _ => {}
    }
    out.push(view(s));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tick(s: &mut State, uri: &str, pos: u64) -> bool {
        let ev = json!({ "type": "tick", "playing": true, "position_ms": pos, "uri": uri });
        handle(s, &ev).iter().any(|a| a["command"] == "seek")
    }

    #[test]
    fn repeats_the_chosen_number_of_times() {
        let mut s = State::default();
        handle(&mut s, &json!({ "type": "track_changed", "track": { "uri": "a", "title": "A", "duration_ms": 100_000 } }));
        handle(&mut s, &json!({ "type": "button", "index": 1 })); // ×3
        assert!(!tick(&mut s, "a", 50_000));
        assert!(tick(&mut s, "a", 98_000));
        assert!(tick(&mut s, "a", 98_000));
        assert!(!tick(&mut s, "a", 98_000), "third play runs out");
    }

    #[test]
    fn a_new_song_cancels() {
        let mut s = State::default();
        handle(&mut s, &json!({ "type": "track_changed", "track": { "uri": "a", "duration_ms": 100_000 } }));
        handle(&mut s, &json!({ "type": "button", "index": 2 }));
        handle(&mut s, &json!({ "type": "track_changed", "track": { "uri": "b", "duration_ms": 100_000 } }));
        assert!(s.target.is_none());
        assert!(!tick(&mut s, "b", 99_000));
    }
}
