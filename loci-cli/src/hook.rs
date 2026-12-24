//! `loci hook`: the write gate an agent host's hook calls (experimental).
//!
//! This file holds the event and host names, the arguments, the log line and the one append that
//! writes it. `loci hook gate` decides its ask in `gate.rs` and logs it through [`gate_line`] and
//! [`append`].
//!
//! A hook must not get in the host's way: a log line that cannot be written is dropped and the
//! ask still prints, and no failure exits 2, which some hosts read as "block".

use crate::{clock, Error, Outcome};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Event {
    /// A file tool is about to write (PreToolUse): ask before a gated kind changes.
    Gate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Host {
    /// Plain text on stdout.
    Text,
    /// Claude Code's hook output: JSON with the permission decision.
    ClaudeCode,
}

/// What `loci hook` was called with.
pub struct Args {
    pub event: Event,
    pub host: Host,
    pub workfolder: Option<PathBuf>,
    /// The session log; `None` means `~/.loci/sessions/lifecycle.jsonl`.
    pub log: Option<PathBuf>,
}

#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct Line {
    ts: String,
    epoch: u64,
    event: Event,
    session: Option<String>,
    workfolder: String,
    detail: Option<String>,
    transcript_bytes: Option<u64>,
    /// The gated kind it asked about, or `error` for a payload it could not read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    gate: Option<String>,
    /// The path inside the workfolder. Never the content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    gate_path: Option<String>,
}

/// The log line for one gate firing.
pub(crate) fn gate_line(
    epoch: u64,
    session: Option<String>,
    workfolder: String,
    kind: &str,
    rel: Option<String>,
) -> Line {
    Line {
        ts: clock::epoch_to_iso(epoch),
        epoch,
        event: Event::Gate,
        session,
        workfolder,
        detail: None,
        transcript_bytes: None,
        gate: Some(kind.to_string()),
        gate_path: rel,
    }
}

/// Run one hook event, read from the host's JSON on stdin. It writes only to a log outside the
/// workfolder (see [`Args::log`]). The CLI maps every error from here to exit 1, so a hook never
/// reads as "block"; another caller must do the same.
pub fn run(args: Args, _json: bool) -> Result<Outcome, Error> {
    match args.event {
        Event::Gate => crate::gate::run(args),
    }
}

/// Host session ids: letters, digits, `-` and `_`.
pub(crate) fn valid_session(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
}

pub(crate) fn default_log_path() -> Result<PathBuf, Error> {
    let home = dirs::home_dir().ok_or_else(|| Error::io("could not resolve home dir".to_string()))?;
    Ok(home.join(".loci").join("sessions").join("lifecycle.jsonl"))
}

/// Append one line, the file created owner-only in an owner-only folder. Never follows a
/// link at `path`: this runs with the user's authority outside any sandbox.
pub(crate) fn append(path: &Path, line: &Line) -> Result<(), Error> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty() && !d.is_dir()) {
        let mut b = std::fs::DirBuilder::new();
        b.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            b.mode(0o700);
        }
        b.create(dir)
            .map_err(|e| Error::io(format!("could not create {}: {e}", shown(dir))))?;
    }
    let mut bytes = serde_json::to_vec(line)?;
    bytes.push(b'\n');
    let mut o = std::fs::OpenOptions::new();
    o.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    o.open(path)
        .and_then(|mut f| f.write_all(&bytes))
        .map_err(|e| Error::io(format!("could not write {}: {e}", shown(path))))
}

fn shown(path: &Path) -> String {
    path.display().to_string().escape_debug().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("loci-hook-core-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn session_ids_hold_to_their_charset() {
        assert!(valid_session("0b7c-4f_9A"));
        assert!(!valid_session("a b") && !valid_session("") && !valid_session(&"x".repeat(65)));
        assert!(!valid_session("../x") && !valid_session("a.b") && !valid_session("\u{1b}[2J"));
    }

    #[test]
    fn append_writes_one_line_owner_only() {
        let dir = scratch("modes");
        let log = dir.join("sessions").join("lifecycle.jsonl");
        let line = gate_line(1, Some("s1".into()), "/wf".into(), "entry", Some("PALACE.md".into()));
        append(&log, &line).unwrap();
        append(&log, &line).unwrap();
        let text = std::fs::read_to_string(&log).unwrap();
        assert_eq!(text.lines().count(), 2);
        assert!(text.lines().all(|l| serde_json::from_str::<Line>(l).is_ok()));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode(&log), 0o600);
            assert_eq!(mode(log.parent().unwrap()), 0o700);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn append_refuses_a_link_at_the_log() {
        let dir = scratch("link");
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("target.txt");
        std::fs::write(&target, "untouched\n").unwrap();
        let log = dir.join("lifecycle.jsonl");
        std::os::unix::fs::symlink(&target, &log).unwrap();
        let line = gate_line(1, None, "/wf".into(), "entry", None);
        assert!(append(&log, &line).is_err());
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "untouched\n");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
