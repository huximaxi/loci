//! tokens: approximate Claude Code 5-hour session-window status from local
//! transcripts. Read-only: scans `~/.claude/projects/**/*.jsonl` (plus
//! `$CLAUDE_CONFIG_DIR` and `~/.config/claude`) for usage entries and
//! reconstructs the current rolling window. No network.
//!
//! Honesty note: the provider's actual quota is plan-dependent and not
//! readable locally. This module reports timing and spend, not allowance.
//! Window reconstruction is approximate: only transcripts touched in the
//! last 24h are scanned, which is enough to place the current window but
//! not to audit history.

use crate::clock::{epoch_now, epoch_to_iso, parse_rfc3339};
use serde::Serialize;
use std::collections::HashSet;
use std::io::BufRead;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

const WINDOW_SECS: u64 = 5 * 3600;
const SCAN_HORIZON_SECS: u64 = 24 * 3600;
/// Signal thresholds: a window is "fresh" for its first 15 minutes
/// (max headroom) and "closing" in its last 30 (use it or lose it).
const FRESH_SECS: u64 = 15 * 60;
const CLOSING_SECS: u64 = 30 * 60;

#[derive(Serialize, Clone, Default)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_creation: u64,
    pub cache_read: u64,
    pub total: u64,
}

#[derive(Serialize, Clone)]
pub struct WindowStatus {
    /// "active" (inside a window), "fresh" (no active window; the next
    /// message opens one), or "unknown" (no local transcript data found).
    pub state: String,
    /// "fresh" | "open" | "closing" | "unknown": the rain signal.
    pub signal: String,
    pub window_start_utc: Option<String>,
    pub window_reset_utc: Option<String>,
    pub minutes_remaining: Option<u64>,
    pub tokens: Tokens,
    pub messages: usize,
    pub files_scanned: usize,
    pub note: String,
}

pub fn window_status() -> WindowStatus {
    let now = epoch_now();
    let (mut entries, files_scanned) = scan_entries(now);
    entries.sort_by_key(|e| e.0);

    if entries.is_empty() {
        return WindowStatus {
            state: "unknown".into(),
            signal: "unknown".into(),
            window_start_utc: None,
            window_reset_utc: None,
            minutes_remaining: None,
            tokens: Tokens::default(),
            messages: 0,
            files_scanned,
            note: "no local Claude transcripts found in the scan horizon".into(),
        };
    }

    // Rolling 5h blocks: a block opens at the first activity after the
    // previous block ends, floored to the hour (UTC).
    let mut start = floor_hour(entries[0].0);
    let mut end = start + WINDOW_SECS;
    let mut tok = Tokens::default();
    let mut count = 0usize;
    for (t, u) in &entries {
        if *t >= end {
            start = floor_hour(*t);
            end = start + WINDOW_SECS;
            tok = Tokens::default();
            count = 0;
        }
        tok.input += u.input;
        tok.output += u.output;
        tok.cache_creation += u.cache_creation;
        tok.cache_read += u.cache_read;
        tok.total += u.total;
        count += 1;
    }

    let note = "timing and spend only; quota is plan-dependent and not readable locally".into();
    if now < end {
        let remaining = end - now;
        let elapsed = now.saturating_sub(start);
        let signal = if elapsed <= FRESH_SECS {
            "fresh"
        } else if remaining <= CLOSING_SECS {
            "closing"
        } else {
            "open"
        };
        WindowStatus {
            state: "active".into(),
            signal: signal.into(),
            window_start_utc: Some(epoch_to_iso(start)),
            window_reset_utc: Some(epoch_to_iso(end)),
            minutes_remaining: Some(remaining / 60),
            tokens: tok,
            messages: count,
            files_scanned,
            note,
        }
    } else {
        WindowStatus {
            state: "fresh".into(),
            signal: "fresh".into(),
            window_start_utc: None,
            window_reset_utc: None,
            minutes_remaining: None,
            tokens: Tokens::default(),
            messages: 0,
            files_scanned,
            note: format!("last window closed {}; the next message opens a fresh one", epoch_to_iso(end)),
        }
    }
}

// ── scanning ────────────────────────────────────────────────────────────────

pub(crate) fn data_dirs() -> Vec<PathBuf> {
    let mut dirs_v = Vec::new();
    if let Ok(d) = std::env::var("CLAUDE_CONFIG_DIR") {
        dirs_v.push(PathBuf::from(d).join("projects"));
    }
    if let Some(home) = dirs::home_dir() {
        dirs_v.push(home.join(".config/claude/projects"));
        dirs_v.push(home.join(".claude/projects"));
    }
    dirs_v.retain(|d| d.is_dir());
    // CLAUDE_CONFIG_DIR may name the same tree as the home default; scan it once.
    let mut seen = HashSet::new();
    dirs_v.retain(|d| seen.insert(std::fs::canonicalize(d).unwrap_or_else(|_| d.clone())));
    dirs_v
}

/// Above this, a single line is drained and discarded rather than buffered:
/// an adversarial file with one very long "line" (or none at all) must not
/// force an unbounded allocation before the `"usage"` filter below runs.
const MAX_LINE_BYTES: usize = 8 * 1024 * 1024;

/// Scan a file line-by-line, invoking `on_line` for each line up to
/// `MAX_LINE_BYTES`. Bounds memory at the line level, not just the file
/// level: `BufRead::lines()` still buffers one arbitrarily long line in
/// full before yielding it, which `read_to_string` avoids for the whole
/// file but not for one hostile unterminated line within it.
pub(crate) fn for_each_bounded_line(f: impl std::io::Read, mut on_line: impl FnMut(&str)) {
    let mut reader = std::io::BufReader::new(f);
    let mut buf: Vec<u8> = Vec::new();
    let mut overflowed = false;
    loop {
        let chunk = match reader.fill_buf() {
            Ok(c) => c,
            Err(_) => break,
        };
        if chunk.is_empty() {
            if !buf.is_empty() && !overflowed {
                on_line(&String::from_utf8_lossy(&buf));
            }
            break;
        }
        match chunk.iter().position(|&b| b == b'\n') {
            Some(pos) => {
                if !overflowed && buf.len() + pos <= MAX_LINE_BYTES {
                    buf.extend_from_slice(&chunk[..pos]);
                    on_line(&String::from_utf8_lossy(&buf));
                }
                reader.consume(pos + 1);
                buf.clear();
                overflowed = false;
            }
            None => {
                if !overflowed && buf.len() + chunk.len() <= MAX_LINE_BYTES {
                    buf.extend_from_slice(chunk);
                } else {
                    overflowed = true;
                }
                let n = chunk.len();
                reader.consume(n);
            }
        }
    }
}

fn scan_entries(now: u64) -> (Vec<(u64, Tokens)>, usize) {
    let horizon = now.saturating_sub(SCAN_HORIZON_SECS);
    let mut entries = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut files = 0usize;

    for root in data_dirs() {
        let mut stack = vec![root];
        while let Some(dir) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            for e in rd.filter_map(|e| e.ok()) {
                let Ok(ft) = e.file_type() else { continue };
                if ft.is_symlink() {
                    // Never traverse through a symlink: an attacker who can write
                    // into the scanned tree could otherwise point one anywhere on
                    // disk and have it read here as if it were a transcript.
                    continue;
                }
                let p = e.path();
                if ft.is_dir() {
                    stack.push(p);
                    continue;
                }
                if p.extension().and_then(|x| x.to_str()) != Some("jsonl") {
                    continue;
                }
                let fresh_enough = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() >= horizon)
                    .unwrap_or(false);
                if !fresh_enough {
                    continue;
                }
                files += 1;
                let Ok(f) = std::fs::File::open(&p) else { continue };
                for_each_bounded_line(f, |line| {
                    if !line.contains("\"usage\"") {
                        return;
                    }
                    let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { return };
                    let Some(ts) = v.get("timestamp").and_then(|t| t.as_str()) else { return };
                    let Some(t) = parse_rfc3339(ts) else { return };
                    if t < horizon {
                        return;
                    }
                    let Some(usage) = v.pointer("/message/usage") else { return };
                    let key = format!(
                        "{}:{}",
                        v.pointer("/message/id").and_then(|x| x.as_str()).unwrap_or(""),
                        v.get("requestId").and_then(|x| x.as_str()).unwrap_or("")
                    );
                    if key != ":" && !seen.insert(key) {
                        return;
                    }
                    let g = |k: &str| usage.get(k).and_then(|x| x.as_u64()).unwrap_or(0);
                    let tok = Tokens {
                        input: g("input_tokens"),
                        output: g("output_tokens"),
                        cache_creation: g("cache_creation_input_tokens"),
                        cache_read: g("cache_read_input_tokens"),
                        total: g("input_tokens")
                            + g("output_tokens")
                            + g("cache_creation_input_tokens")
                            + g("cache_read_input_tokens"),
                    };
                    entries.push((t, tok));
                });
            }
        }
    }
    (entries, files)
}

#[cfg(test)]
mod bounded_line_tests {
    use super::*;

    fn scan(content: &[u8]) -> Vec<String> {
        let mut out = Vec::new();
        for_each_bounded_line(std::io::Cursor::new(content.to_vec()), |l| out.push(l.to_string()));
        out
    }

    #[test]
    fn normal_lines_pass_through() {
        assert_eq!(scan(b"a\nbb\nccc\n"), vec!["a", "bb", "ccc"]);
    }

    #[test]
    fn trailing_line_without_newline_is_yielded() {
        assert_eq!(scan(b"a\nb"), vec!["a", "b"]);
    }

    #[test]
    fn empty_file_yields_nothing() {
        assert!(scan(b"").is_empty());
    }

    #[test]
    fn oversized_line_is_dropped_not_buffered() {
        let mut content = vec![b'x'; MAX_LINE_BYTES + 1024];
        content.push(b'\n');
        content.extend_from_slice(b"next\n");
        assert_eq!(scan(&content), vec!["next"]);
    }

    #[test]
    fn oversized_line_at_eof_is_dropped() {
        let content = vec![b'x'; MAX_LINE_BYTES + 1024];
        assert!(scan(&content).is_empty());
    }

    #[test]
    fn oversized_line_between_normal_lines() {
        let mut content = b"first\n".to_vec();
        content.extend(vec![b'y'; MAX_LINE_BYTES * 2]);
        content.push(b'\n');
        content.extend_from_slice(b"last\n");
        assert_eq!(scan(&content), vec!["first", "last"]);
    }
}

fn floor_hour(t: u64) -> u64 {
    t - (t % 3600)
}
