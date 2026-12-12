//! Focus Timer: a Pomodoro timer built into the player. Music plays while you
//! focus, pauses for your break, and starts again when the break is over.

use kit::{command, duration, panel, status};
use serde_json::{Value, json};

kit::export_plugin!();

/// (focus minutes, break minutes)
const PRESETS: [(u64, u64); 3] = [(25, 5), (50, 10), (15, 3)];
/// A long break after every this many rounds.
const LONG_EVERY: u32 = 4;

#[derive(Default, PartialEq, Clone, Copy)]
enum Phase {
    #[default]
    Idle,
    Focus,
    Break,
}

#[derive(Default)]
pub struct State {
    preset: usize,
    phase: Phase,
    paused: bool,
    left_ms: u64,
    round: u32,
    focused_ms: u64,
}

fn break_ms(s: &State) -> u64 {
    let (_, b) = PRESETS[s.preset];
    if s.round.is_multiple_of(LONG_EVERY) { b * 3 * 60_000 } else { b * 60_000 }
}

fn view(s: &State) -> Value {
    let (f, b) = PRESETS[s.preset];
    let left = duration(s.left_ms + 59_999 - (s.left_ms + 59_999) % 60_000);
    let paused = if s.paused { " (paused)" } else { "" };
    let mut lines = vec![match s.phase {
        Phase::Idle => format!("Ready: {f} min focus, {b} min break. Music pauses for each break."),
        Phase::Focus => format!("Focus · round {} · {left} left{paused}", s.round),
        Phase::Break => format!("Break · {left} left{paused} · music resumes after"),
    }];
    lines.push(format!("Focused {} this session", duration(s.focused_ms)));
    let buttons = vec![
        match (s.phase, s.paused) {
            (Phase::Idle, _) => "Start".into(),
            (_, true) => "Resume timer".into(),
            _ => "Pause timer".into(),
        },
        format!("Preset: {f}/{b}"),
        "Skip phase".into(),
        "Stop".into(),
    ];
    panel("Focus Timer", lines, buttons)
}

fn next_phase(s: &mut State, out: &mut Vec<Value>) {
    match s.phase {
        Phase::Focus => {
            s.phase = Phase::Break;
            s.left_ms = break_ms(s);
            out.push(command("pause"));
            out.push(status(format!("Break time: {}. Music resumes after.", duration(s.left_ms))));
        }
        _ => {
            s.phase = Phase::Focus;
            s.round += 1;
            s.left_ms = PRESETS[s.preset].0 * 60_000;
            out.push(command("play"));
            out.push(status(format!("Focus round {}: {}", s.round, duration(s.left_ms))));
        }
    }
}

pub fn handle(s: &mut State, ev: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    match ev["type"].as_str() {
        Some("load") => {
            s.preset = ev["saved"]["preset"].as_u64().map(|v| v as usize).filter(|&v| v < PRESETS.len()).unwrap_or(0);
        }
        Some("tick") => {
            if s.phase == Phase::Idle || s.paused {
                return out;
            }
            // Cap a single step, in case the PC slept between ticks.
            let step = ev["elapsed_ms"].as_u64().unwrap_or(0).min(60_000);
            if s.phase == Phase::Focus {
                s.focused_ms += step;
            }
            s.left_ms = s.left_ms.saturating_sub(step);
            if s.left_ms == 0 {
                next_phase(s, &mut out);
            }
        }
        Some("button") => match kit::button(ev) {
            Some(0) if s.phase == Phase::Idle => {
                s.round = 0;
                s.paused = false;
                next_phase(s, &mut out);
            }
            Some(0) => s.paused = !s.paused,
            Some(1) => {
                s.preset = (s.preset + 1) % PRESETS.len();
                out.push(json!({ "save": { "preset": s.preset } }));
            }
            Some(2) if s.phase != Phase::Idle => {
                s.paused = false;
                next_phase(s, &mut out);
            }
            Some(3) => {
                s.phase = Phase::Idle;
                s.paused = false;
                s.left_ms = 0;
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

    fn wait(s: &mut State, mins: u64) -> Vec<Value> {
        let mut acts = Vec::new();
        for _ in 0..mins {
            acts.extend(handle(s, &json!({ "type": "tick", "playing": true, "elapsed_ms": 60_000 })));
        }
        acts
    }

    #[test]
    fn pauses_for_breaks_and_resumes() {
        let mut s = State::default();
        let acts = handle(&mut s, &json!({ "type": "button", "index": 0 }));
        assert!(acts.iter().any(|a| a["command"] == "play"));
        assert!(wait(&mut s, 24).iter().all(|a| a["command"].is_null()));
        assert!(wait(&mut s, 1).iter().any(|a| a["command"] == "pause"));
        assert!(s.phase == Phase::Break);
        assert!(wait(&mut s, 5).iter().any(|a| a["command"] == "play"));
        assert_eq!((s.round, s.focused_ms), (2, 25 * 60_000));
    }

    #[test]
    fn pause_and_stop() {
        let mut s = State::default();
        handle(&mut s, &json!({ "type": "button", "index": 0 }));
        handle(&mut s, &json!({ "type": "button", "index": 0 }));
        assert!(wait(&mut s, 60).iter().all(|a| a["command"].is_null()), "paused timer doesn't run");
        handle(&mut s, &json!({ "type": "button", "index": 3 }));
        assert!(s.phase == Phase::Idle);
    }

    #[test]
    fn every_fourth_break_is_long() {
        let mut s = State { round: 4, ..Default::default() };
        assert_eq!(break_ms(&s), 15 * 60_000);
        s.round = 3;
        assert_eq!(break_ms(&s), 5 * 60_000);
    }
}
