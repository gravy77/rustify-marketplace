//! Small helpers shared by the marketplace plugins. Not a plugin itself.

use serde_json::{Value, json};

/// Exports `on_event` for Rustify's plugin host (WebAssembly builds only).
/// The plugin crate supplies a `State: Default` type and
/// `fn handle(&mut State, &Value) -> Vec<Value>`.
#[macro_export]
macro_rules! export_plugin {
    () => {
        #[cfg(target_arch = "wasm32")]
        mod __rustify_plugin {
            use extism_pdk::*;
            use std::cell::RefCell;

            thread_local! {
                static STATE: RefCell<super::State> = RefCell::default();
            }

            #[plugin_fn]
            pub fn on_event(input: String) -> FnResult<String> {
                let ev: serde_json::Value = serde_json::from_str(&input)?;
                let actions = STATE.with(|s| super::handle(&mut s.borrow_mut(), &ev));
                Ok(serde_json::json!({ "actions": actions }).to_string())
            }
        }
    };
}

/// "Artist A, Artist B" -> "Artist A".
pub fn main_artist(artists: &str) -> &str {
    artists.split(", ").next().unwrap_or("").trim()
}

/// 83_000 -> "1:23".
pub fn clock(ms: u64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}

/// 4_380_000 -> "1 h 13 min", 300_000 -> "5 min", 20_000 -> "20 s".
pub fn duration(ms: u64) -> String {
    let m = ms / 60_000;
    match m {
        0 => format!("{} s", ms / 1000),
        1..=59 => format!("{m} min"),
        _ => format!("{} h {} min", m / 60, m % 60),
    }
}

/// Shortens to at most `n` characters, adding an ellipsis.
pub fn cut(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(n.saturating_sub(1)).collect::<String>())
    }
}

pub fn status(text: impl Into<String>) -> Value {
    json!({ "status": text.into() })
}

pub fn command(name: &str) -> Value {
    json!({ "command": name })
}

pub fn panel(title: &str, lines: Vec<String>, buttons: Vec<String>) -> Value {
    let lines: Vec<String> = lines.into_iter().take(12).map(|l| cut(&l, 200)).collect();
    let buttons: Vec<String> = buttons.into_iter().take(4).collect();
    json!({ "panel": { "title": title, "lines": lines, "buttons": buttons } })
}

/// The event's track fields, with empty defaults.
pub struct Track<'a> {
    pub uri: &'a str,
    pub title: &'a str,
    pub artist: &'a str,
    pub album: &'a str,
    pub explicit: bool,
    pub duration_ms: u64,
}

pub fn track(ev: &Value) -> Track<'_> {
    let t = &ev["track"];
    Track {
        uri: t["uri"].as_str().unwrap_or(""),
        title: t["title"].as_str().unwrap_or(""),
        artist: t["artist"].as_str().unwrap_or(""),
        album: t["album"].as_str().unwrap_or(""),
        explicit: t["explicit"].as_bool() == Some(true),
        duration_ms: t["duration_ms"].as_u64().unwrap_or(0),
    }
}

/// The pressed button's index, if any.
pub fn button(ev: &Value) -> Option<usize> {
    ev["index"].as_u64().map(|i| i as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(main_artist("Queen, David Bowie"), "Queen");
        assert_eq!(clock(83_000), "1:23");
        assert_eq!(duration(4_380_000), "1 h 13 min");
        assert_eq!(duration(300_000), "5 min");
        assert_eq!(cut("abcdef", 4), "abc…");
    }
}
