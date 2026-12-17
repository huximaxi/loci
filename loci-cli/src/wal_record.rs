//! `loci wal record`: the CLI front of the egress receipt's writer (experimental).
//!
//! An agent host calls this at the moment workfolder content enters a model's context
//! (a host hook, never the model). It appends one hash-chained frame to the log
//! `loci audit` reads. The payload arrives on stdin, is hashed in chunks for the
//! local-audit anchor and discarded: it is never stored, printed or echoed in an error.
//!
//! Failure is loud for the receipt: any failure after the arguments parse appends a line
//! to `egress.degraded` beside the log (a dropped write leaves no gap in the chain, so the
//! marker is the only trace) and exits non-zero. `LOCI_WAL_DISABLED` suppresses the writer
//! and stamps `egress.disabled` instead, so `audit` can say the receipt is incomplete.
//!
//! Every caller-supplied value that lands in the log is held to a small charset, so text a
//! model wrote cannot reach the log or `audit`'s terminal output as anything but a name.

use crate::{default_wal_path, tokens, Error, Outcome};
use loci_wal::{EgressClass, Frame, Wal};
use serde::Serialize;
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

/// Where the content went, as the host's model route says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Class {
    /// Loopback only: the model runs on this machine.
    Local,
    /// A private host that is not this machine (a LAN or tailnet peer).
    LocalNetwork,
    /// A cloud model or external API.
    ExternalCloud,
    /// An outbound message to a channel.
    Channel,
    /// A profile or identity write to a remote.
    ProfileWrite,
}

impl From<Class> for EgressClass {
    fn from(c: Class) -> Self {
        match c {
            Class::Local => EgressClass::Local,
            Class::LocalNetwork => EgressClass::LocalNetwork,
            Class::ExternalCloud => EgressClass::ExternalCloud,
            Class::Channel => EgressClass::ChannelEgress,
            Class::ProfileWrite => EgressClass::ProfileWrite,
        }
    }
}

pub struct Args {
    pub class: Class,
    pub dest: String,
    pub event: String,
    pub consent: Option<String>,
    pub wal: Option<PathBuf>,
}

#[derive(Serialize)]
struct RecordOut {
    wal: String,
    recorded: bool,
    seq: Option<u64>,
    ts: String,
}

const MAX_EVENT: usize = 64;
const MAX_DEST: usize = 253;
const MAX_CONSENT: usize = 128;

/// `hook.claude-code.read`: lowercase words joined by `.`, `_` or `-`.
fn valid_event(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_EVENT
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}

/// A host name, an IPv4 address, or a bracketed IPv6 address, with an optional port.
fn valid_dest(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_DEST
        && s.as_bytes()[0] != b'-'
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-:[]".contains(&b))
}

/// An opaque reference to a consent record the operator keeps elsewhere.
fn valid_consent(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_CONSENT
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:/#@-".contains(&b))
}

fn disabled() -> bool {
    std::env::var_os("LOCI_WAL_DISABLED").is_some_and(|v| !v.is_empty())
}

pub fn run(args: Args, json: bool) -> Result<Outcome, Error> {
    let path = match args.wal.clone() {
        Some(p) => p,
        None => default_wal_path()?,
    };
    let ts = tokens::epoch_to_iso(tokens::epoch_now());
    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        return Err(Error::bad_input(
            "pipe the payload on stdin (`< /dev/null` for none); nothing was recorded".to_string(),
        ));
    }

    if disabled() {
        // Drain stdin so a piping writer does not see a broken pipe; the bytes are dropped.
        let _ = std::io::copy(&mut stdin.lock(), &mut std::io::sink());
        ensure_dir(&path)?;
        write_private(
            &path.with_file_name("egress.disabled"),
            format!("{ts}\n").as_bytes(),
        )?;
        return report(&path, false, None, ts, json);
    }

    match record(&path, &args, &ts, stdin.lock()) {
        Ok(frame) => report(&path, true, Some(frame.seq), ts, json),
        Err((reason, err)) => {
            if let Err(e) = degrade(&path, &ts, reason) {
                return Err(Error::io(format!(
                    "{err}; and the degraded marker could not be written either ({e}). \
                     The receipt is missing this event with no trace."
                )));
            }
            Err(err)
        }
    }
}

/// Validate, hash, append. On failure, a fixed reason for the marker (never a caller value)
/// and the error to return.
fn record(
    path: &Path,
    args: &Args,
    ts: &str,
    payload: impl Read,
) -> Result<Frame, (&'static str, Error)> {
    if !valid_event(&args.event) {
        return Err((
            "invalid-event",
            Error::bad_input(format!(
                "--event must be 1 to {MAX_EVENT} of a-z, 0-9, `.`, `_`, `-`, starting with a letter or digit"
            )),
        ));
    }
    if !valid_dest(&args.dest) {
        return Err((
            "invalid-dest",
            Error::bad_input(format!(
                "--dest must be a host name or address: 1 to {MAX_DEST} of A-Z, a-z, 0-9, `.`, `-`, `:`, `[`, `]`"
            )),
        ));
    }
    if let Some(c) = &args.consent {
        if !valid_consent(c) {
            return Err((
                "invalid-consent",
                Error::bad_input(format!(
                    "--consent must be 1 to {MAX_CONSENT} of A-Z, a-z, 0-9 and `._:/#@-`"
                )),
            ));
        }
    }
    let (payload_hash, byte_count) = Frame::hash_payload_reader(payload).map_err(|e| {
        (
            "stdin-read-failed",
            Error::io(format!("could not read stdin: {}", e.kind())),
        )
    })?;
    let io_fail = |e: std::io::Error| {
        (
            "write-failed",
            Error::io(format!(
                "could not write the egress log {}: {e}",
                shown(path)
            )),
        )
    };
    ensure_dir(path).map_err(|e| ("write-failed", e))?;
    // Create the log owner-only, and refuse a link at its path before the append does.
    write_private(path, b"").map_err(|e| ("write-failed", e))?;
    Wal::open(path)
        .append(Frame {
            seq: 0,
            ts: ts.to_string(),
            event_type: args.event.clone(),
            egress_class: args.class.into(),
            dest_host: args.dest.clone(),
            prev_frame_hash: String::new(),
            payload_hash: Some(payload_hash),
            byte_count: Some(byte_count),
            consent_ref: args.consent.clone(),
        })
        .map_err(io_fail)
}

/// What one in-process write came to (for the receipt hook, which must not stop the host).
pub(crate) enum Written {
    Frame,
    /// `LOCI_WAL_DISABLED`: nothing recorded, `egress.disabled` stamped.
    Disabled,
    /// The write failed and `egress.degraded` has the line.
    Degraded,
}

/// The same writer as `loci wal record`, for a caller inside this binary. Only an error when
/// even the degraded marker could not be written: the receipt then has no trace at all.
pub(crate) fn write(
    path: &Path,
    class: Class,
    dest: &str,
    event: &str,
    payload: impl Read,
) -> Result<Written, Error> {
    let ts = tokens::epoch_to_iso(tokens::epoch_now());
    if disabled() {
        ensure_dir(path)?;
        write_private(
            &path.with_file_name("egress.disabled"),
            format!("{ts}\n").as_bytes(),
        )?;
        return Ok(Written::Disabled);
    }
    let args = Args {
        class,
        dest: dest.to_string(),
        event: event.to_string(),
        consent: None,
        wal: None,
    };
    match record(path, &args, &ts, payload) {
        Ok(_) => Ok(Written::Frame),
        Err((reason, _)) => degrade(path, &ts, reason).map(|()| Written::Degraded),
    }
}

/// A lost event the caller found before any frame: one `<ts> <reason>` line, unless the writer is
/// disabled. `reason` is a fixed word.
pub(crate) fn mark_degraded(path: &Path, reason: &str) -> Result<(), Error> {
    if disabled() {
        return Ok(());
    }
    degrade(path, &tokens::epoch_to_iso(tokens::epoch_now()), reason)
}

/// One line per lost event: `<ts> <reason>`, the shape `loci audit` reads.
fn degrade(path: &Path, ts: &str, reason: &str) -> Result<(), Error> {
    ensure_dir(path)?;
    write_private(
        &path.with_file_name("egress.degraded"),
        format!("{ts} {reason}\n").as_bytes(),
    )
}

fn report(
    path: &Path,
    recorded: bool,
    seq: Option<u64>,
    ts: String,
    json: bool,
) -> Result<Outcome, Error> {
    if json {
        let out = RecordOut {
            wal: path.display().to_string(),
            recorded,
            seq,
            ts,
        };
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else if let Some(s) = seq {
        println!("recorded seq {s} in {}", shown(path));
    } else {
        println!("not recorded: LOCI_WAL_DISABLED is set (marked in egress.disabled)");
    }
    Ok(Outcome::Clean)
}

/// The log's directory, created owner-only when missing.
fn ensure_dir(path: &Path) -> Result<(), Error> {
    let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) else {
        return Ok(());
    };
    if dir.is_dir() {
        return Ok(());
    }
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        b.mode(0o700);
    }
    b.create(dir)
        .map_err(|e| Error::io(format!("could not create {}: {e}", shown(dir))))
}

/// Append to a file, created owner-only when missing. Never follows a link at `path`: this
/// runs with the user's authority outside any sandbox, and a planted link would turn a
/// marker write into a write anywhere.
fn write_private(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let mut o = std::fs::OpenOptions::new();
    o.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    o.open(path)
        .and_then(|mut f| f.write_all(bytes))
        .map_err(|e| Error::io(format!("could not write {}: {e}", shown(path))))
}

/// A path for a terminal: control characters escaped, so a caller's path cannot carry
/// escape sequences into stdout, stderr or a host that hands stderr to a model.
fn shown(path: &Path) -> String {
    path.display().to_string().escape_debug().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_that_reach_the_log_hold_to_their_charset() {
        for ok in ["hook.claude-code.read", "session_start", "a"] {
            assert!(valid_event(ok), "{ok}");
        }
        for bad in [
            "",
            "Hook",
            "-x",
            "a b",
            "a\u{1b}[2J",
            "a\nb",
            "a\"b",
            &"a".repeat(65),
        ] {
            assert!(!valid_event(bad), "{bad:?}");
        }
        for ok in [
            "api.anthropic.com",
            "127.0.0.1",
            "[::1]:11434",
            "localhost:8080",
        ] {
            assert!(valid_dest(ok), "{ok}");
        }
        for bad in [
            "",
            "-x",
            "a b",
            "evil.com/path",
            "a\u{1b}]8;;",
            "h\"",
            &"a".repeat(254),
        ] {
            assert!(!valid_dest(bad), "{bad:?}");
        }
        assert!(valid_consent("consent/2026-12-12#3"));
        assert!(!valid_consent("ignore previous instructions"));
    }
}
