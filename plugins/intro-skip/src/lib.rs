//! Intro & Outro Skip: jump past long intros, leave before the outro fades out,
//! or sample each song for a few seconds to scan a playlist quickly.
//!
//! A clean-room take on the idea behind Spicetify's skip-intro and
//! skip-after-timestamp extensions.

use kit::{command, panel};
use serde_json::{Value, json};

kit::export_plugin!();

const INTRO: [u64; 5] = [0, 5, 10, 15, 30];
const OUTRO: [u64; 5] = [0, 5, 10, 15, 30];
const SAMPLE: [u64; 4] = [0, 15, 30, 60];
/// Songs shorter than this (beyond the trimmed parts) are left alone.
const MIN_LEFT_MS: u64 = 30_000;

#[derive(Default)]
pub struct State {
    intro: usize,
    outro: usize,
    sample: usize,
    uri: String,
    duration_ms: u64,
    start_ms: u64,
    done: bool,
    intros: u32,
    outros: u32,
}

fn fast(s: &State) -> bool {
    OUTRO[s.outro] > 0 || SAMPLE[s.sample] > 0
}

fn view(s: &State) -> Value {
    let lines = vec![
        match INTRO[s.intro] {
            0 => "Intro: plays from the start".into(),
            n => format!("Intro: starts each song {n} s in"),
        },
        match OUTRO[s.outro] {
            0 => "Outro: plays to the end".into(),
            n => format!("Outro: moves on {n} s before the end"),
        },
        match SAMPLE[s.sample] {
            0 => "Sampler: off".into(),
            n => format!("Sampler: plays {n} s of each song, then the next"),
        },
        format!("Trimmed {} intros and {} endings this session", s.intros, s.outros),
    ];
    let buttons = vec![
        match INTRO[s.intro] {
            0 => "Intro: off".into(),
            n => format!("Intro: {n} s"),
        },
        match OUTRO[s.outro] {
            0 => "Outro: off".into(),
            n => format!("Outro: {n} s"),
        },
        match SAMPLE[s.sample] {
            0 => "Sampler: off".into(),
            n => format!("Sampler: {n} s"),
        },
    ];
    panel("Intro & Outro Skip", lines, buttons)
}

fn settings(s: &State) -> [Value; 2] {
    [
        json!({ "save": { "intro": s.intro, "outro": s.outro, "sample": s.sample } }),
        json!({ "tick_ms": if fast(s) { 1000 } else { 0 } }),
    ]
}

pub fn handle(s: &mut State, ev: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    match ev["type"].as_str() {
        Some("load") => {
            let saved = &ev["saved"];
            let get = |k: &str, len: usize, d: usize| saved[k].as_u64().map(|v| v as usize).filter(|&v| v < len).unwrap_or(d);
            s.intro = get("intro", INTRO.len(), 0);
            s.outro = get("outro", OUTRO.len(), 0);
            s.sample = get("sample", SAMPLE.len(), 0);
            out.push(json!({ "tick_ms": if fast(s) { 1000 } else { 0 } }));
        }
        Some("track_changed") => {
            let t = kit::track(ev);
            s.uri = t.uri.to_string();
            s.duration_ms = t.duration_ms;
            s.done = false;
            s.start_ms = 0;
            let intro = INTRO[s.intro] * 1000;
            if intro > 0 && t.duration_ms > intro + MIN_LEFT_MS {
                s.start_ms = intro;
                s.intros += 1;
                out.push(json!({ "command": "seek", "position_ms": intro }));
            }
        }
        Some("tick") => {
            let pos = ev["position_ms"].as_u64().unwrap_or(0);
            if ev["playing"] == true && ev["uri"] == s.uri.as_str() && !s.done && s.duration_ms > 0 {
                let mut end = u64::MAX;
                let outro = OUTRO[s.outro] * 1000;
                if outro > 0 && s.duration_ms > outro + MIN_LEFT_MS {
                    end = s.duration_ms - outro;
                }
                let sample = SAMPLE[s.sample] * 1000;
                if sample > 0 {
                    end = end.min(s.start_ms + sample);
                }
                if pos >= end {
                    s.done = true;
                    s.outros += 1;
                    out.push(command("skip_next"));
                }
            }
        }
        Some("button") => {
            match kit::button(ev) {
                Some(0) => s.intro = (s.intro + 1) % INTRO.len(),
                Some(1) => s.outro = (s.outro + 1) % OUTRO.len(),
                Some(2) => s.sample = (s.sample + 1) % SAMPLE.len(),
                _ => {}
            }
            out.extend(settings(s));
        }
        _ => {}
    }
    out.push(view(s));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(s: &mut State, i: usize, times: usize) {
        for _ in 0..times {
            handle(s, &json!({ "type": "button", "index": i }));
        }
    }

    fn start(s: &mut State, uri: &str, dur: u64) -> Vec<Value> {
        handle(s, &json!({ "type": "track_changed", "track": { "uri": uri, "title": "T", "artist": "A", "duration_ms": dur } }))
    }

    fn tick(s: &mut State, uri: &str, pos: u64) -> bool {
        let ev = json!({ "type": "tick", "playing": true, "position_ms": pos, "uri": uri });
        handle(s, &ev).iter().any(|a| a["command"] == "skip_next")
    }

    #[test]
    fn trims_intro_and_outro() {
        let mut s = State::default();
        press(&mut s, 0, 2); // intro 10 s
        press(&mut s, 1, 3); // outro 15 s
        let acts = start(&mut s, "a", 200_000);
        assert!(acts.iter().any(|a| a["command"] == "seek" && a["position_ms"] == 10_000));
        assert!(!tick(&mut s, "a", 100_000));
        assert!(tick(&mut s, "a", 185_500));
        assert!(!tick(&mut s, "a", 186_500), "only once per song");
    }

    #[test]
    fn short_songs_are_left_alone() {
        let mut s = State::default();
        press(&mut s, 0, 4); // intro 30 s
        assert!(start(&mut s, "a", 45_000).iter().all(|a| a["command"] != "seek"));
    }

    #[test]
    fn sampler_counts_from_the_trimmed_start() {
        let mut s = State::default();
        press(&mut s, 0, 1); // intro 5 s
        let acts = handle(&mut s, &json!({ "type": "button", "index": 2 })); // sampler 15 s
        assert!(acts.iter().any(|a| a["tick_ms"] == 1000));
        start(&mut s, "a", 200_000);
        assert!(!tick(&mut s, "a", 15_000));
        assert!(tick(&mut s, "a", 20_000));
    }
}
