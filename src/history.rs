//! Persistent calculation history under `~/.config/gtk-apps/gtk-calc/history.json`.

use std::fs;
use std::path::PathBuf;

use chrono::{DateTime, Datelike, Local};
use serde::{Deserialize, Serialize};

use crate::config;
use crate::equation::HistoryEntry;

/// Soft cap so the file cannot grow without bound (oldest dropped first).
pub const MAX_ENTRIES: usize = 10_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredHistory {
    #[serde(default)]
    entries: Vec<StoredEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredEntry {
    equation: String,
    answer: String,
    /// RFC 3339 timestamp when the calculation was solved.
    #[serde(default)]
    at: Option<DateTime<Local>>,
}

fn history_path() -> PathBuf {
    config::config_dir().join("history.json")
}

/// Load saved history (oldest → newest). Missing/invalid files yield an empty list.
pub fn load() -> Vec<HistoryEntry> {
    let path = history_path();
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    match serde_json::from_str::<StoredHistory>(&text) {
        Ok(stored) => stored
            .entries
            .into_iter()
            .map(|e| HistoryEntry {
                equation: e.equation,
                answer: e.answer,
                at: e.at.unwrap_or_else(Local::now),
            })
            .collect(),
        Err(err) => {
            eprintln!(
                "gtk-calc: {} is invalid ({err}); starting with empty history",
                path.display()
            );
            Vec::new()
        }
    }
}

/// Persist the full history tape (best-effort).
pub fn save(entries: &[HistoryEntry]) {
    let dir = config::config_dir();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let start = entries.len().saturating_sub(MAX_ENTRIES);
    let stored = StoredHistory {
        entries: entries[start..]
            .iter()
            .map(|e| StoredEntry {
                equation: e.equation.clone(),
                answer: e.answer.clone(),
                at: Some(e.at),
            })
            .collect(),
    };
    if let Ok(text) = serde_json::to_string_pretty(&stored) {
        let _ = fs::write(history_path(), text);
    }
}

/// Human-readable stamp for history rows (local time).
pub fn format_stamp(at: DateTime<Local>) -> String {
    let now = Local::now();
    if at.date_naive() == now.date_naive() {
        at.format("%-I:%M %p").to_string()
    } else if at.year() == now.year() {
        at.format("%b %-d · %-I:%M %p").to_string()
    } else {
        at.format("%b %-d %Y · %-I:%M %p").to_string()
    }
}
