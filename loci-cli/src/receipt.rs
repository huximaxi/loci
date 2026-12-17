//! `loci hook read`: the egress receipt's host hook (experimental, opt-in).
//!
//! The loci CLI sends nothing; the agent host does, when it reads workfolder files into a
//! model's context. This is called by the host's own hook at that moment, never by the model:
//! after a `Read` (PostToolUse), and at session start for the entry files the host loads itself
//! (every `CLAUDE.md` from the working folder upward that sits in a workfolder). It writes one frame per
//! file per session to the log `loci audit` reads, through the same writer as `loci wal record`.
//!
//! The frame holds the class, the destination host, the event, and (local only) the hash and
//! size of the file's bytes at read time. Never the path, never the content.
//!
//! Where the content went comes from the host's model route: `ANTHROPIC_BASE_URL` on loopback is
//! `local`, on a private address or tailnet name `local-network`, otherwise `external-cloud` to
//! that host; Bedrock and Vertex name their endpoints; nothing set is `api.anthropic.com`.
//!
//! Fail-open for the work, fail-loud for the receipt: nothing here blocks the read. A failed
//! write leaves `egress.degraded` and exits 0; only a failure to leave even that marker exits 1
//! (never 2). The install snippet's `||` branch stamps the marker when `loci` itself is missing.

use crate::gate::{lexical, read_raw, strings_in, workfolder_of, Oversize};
use crate::wal_record::{self, Class, Written};
use crate::{default_wal_path, hook, Error, Outcome};
use loci_wal::Frame;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn run(args: hook::Args) -> Result<Outcome, Error> {
    let p = Payload::read();
    let session = p.text("session_id").filter(|s| hook::valid_session(s));
    let cwd = p.text("cwd").map(PathBuf::from);

    let (event, targets): (&str, Vec<PathBuf>) = match p.text("hook_event_name").as_deref() {
        Some("SessionStart") => ("hook.claude-code.start", entry_files(cwd.as_deref())),
        // Only `Read` carries a whole file into context, and only after it ran: a Read denied
        // before it ran sent nothing. Other tools are not covered yet, and `loci audit` says that
        // anything no writer saw is not covered.
        Some("PostToolUse") if p.text("tool_name").as_deref() == Some("Read") => {
            match p.file_path() {
                Some(f) => ("hook.claude-code.read", vec![f]),
                None => return unrecognized(),
            }
        }
        // A payload with no event name the hook knows: the host changed its shape, and every
        // receipt would stop without a trace. Leave one where `loci audit` looks.
        None if !p.is_empty() => return unrecognized(),
        _ => return Ok(Outcome::Clean),
    };

    let wal = default_wal_path()?;
    let (class, dest) = route();
    for t in targets {
        let Some(path) = lexical(&t, cwd.as_deref()).and_then(|p| std::fs::canonicalize(p).ok())
        else {
            continue;
        };
        if !path.is_file() || workfolder_of(&path, args.workfolder.as_deref()).is_none() {
            continue;
        }
        let seen = session.as_deref().map(|s| seen_path(&wal, s));
        let key = fingerprint(&path);
        if let Some(seen) = &seen {
            if already(seen, &key) {
                continue;
            }
        }
        let written = match open_regular(&path) {
            Some(f) => wal_record::write(&wal, class, &dest, event, f)?,
            // The file went into context but cannot be read back to hash: still a receipt.
            None => wal_record::write(&wal, class, &dest, event, std::io::empty())?,
        };
        if let (Written::Frame, Some(seen)) = (written, &seen) {
            // A lost seen-line only means a second frame for the same file later; never fatal.
            let _ = remember(seen, &key);
        }
    }
    Ok(Outcome::Clean)
}

fn unrecognized() -> Result<Outcome, Error> {
    wal_record::mark_degraded(&default_wal_path()?, "payload-unrecognized")?;
    Ok(Outcome::Clean)
}

/// The hook payload: top-level fields from the parsed JSON, or, past the read cap, the first match
/// of each key in the head that was read (a payload that large is asked about, never trusted).
enum Payload {
    Whole(serde_json::Value),
    Head(Vec<u8>),
    /// Bytes that do not parse as JSON.
    Garbled,
}

impl Payload {
    fn read() -> Payload {
        match read_raw() {
            Ok(b) if b.iter().all(u8::is_ascii_whitespace) => Payload::Head(Vec::new()),
            Ok(b) => serde_json::from_slice(&b).map_or(Payload::Garbled, Payload::Whole),
            Err(Oversize(head)) => Payload::Head(head),
        }
    }

    fn is_empty(&self) -> bool {
        matches!(self, Payload::Head(h) if h.is_empty())
    }

    fn text(&self, key: &str) -> Option<String> {
        match self {
            Payload::Garbled => None,
            Payload::Whole(v) => v.get(key)?.as_str().map(str::to_string),
            Payload::Head(h) => strings_in(h, key)
                .into_iter()
                .next()
                .map(|p| p.to_string_lossy().into_owned()),
        }
    }

    fn file_path(&self) -> Option<PathBuf> {
        match self {
            Payload::Garbled => None,
            Payload::Whole(v) => v
                .get("tool_input")?
                .get("file_path")?
                .as_str()
                .map(PathBuf::from),
            Payload::Head(h) => strings_in(h, "file_path").into_iter().next(),
        }
    }
}

/// The entry files a Claude Code session loads at start: each `CLAUDE.md` from the working
/// folder up to the filesystem root. The caller keeps those inside a workfolder, so an outer
/// workfolder's entry file counts when the session starts in a nested one.
fn entry_files(cwd: Option<&Path>) -> Vec<PathBuf> {
    let Some(mut d) = cwd
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok())
        .and_then(|c| std::fs::canonicalize(c).ok())
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    loop {
        let f = d.join("CLAUDE.md");
        if f.is_file() {
            out.push(f);
        }
        if !d.pop() {
            break;
        }
    }
    out
}

/// Where the session's content goes, from the host's model route.
fn route() -> (Class, String) {
    let on = |k: &str| std::env::var(k).is_ok_and(|v| !v.is_empty() && v != "0");
    if on("CLAUDE_CODE_USE_BEDROCK") {
        return (Class::ExternalCloud, "bedrock-runtime.amazonaws.com".into());
    }
    if on("CLAUDE_CODE_USE_VERTEX") {
        return (Class::ExternalCloud, "aiplatform.googleapis.com".into());
    }
    match std::env::var("ANTHROPIC_BASE_URL")
        .ok()
        .filter(|v| !v.is_empty())
    {
        None => (Class::ExternalCloud, "api.anthropic.com".into()),
        Some(url) => match host_of(&url) {
            Some(h) => (class_of(&h), h),
            None => (Class::ExternalCloud, "unknown".into()),
        },
    }
}

/// The host (and port) of a URL, held to the charset `wal record` accepts for `--dest`.
fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    // An `@` after the authority could end (a `/`, `?` or `#`) is ambiguous: a password with one
    // of those left unencoded, or an `@` in the path or query. Either reading can be wrong (a
    // credential, or a local-looking host from the path), so no host is read: `unknown`, which
    // counts as leaving.
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let hostport = match rest.rfind('@') {
        Some(at) if at > end => return None,
        Some(at) => &rest[at + 1..end],
        None => &rest[..end],
    };
    let ok = !hostport.is_empty()
        && hostport.len() <= 253
        && !hostport.starts_with('-')
        && hostport
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-:[]".contains(&b));
    ok.then(|| hostport.to_ascii_lowercase())
}

fn class_of(hostport: &str) -> Class {
    let host = if let Some(v6) = hostport.strip_prefix('[') {
        v6.split(']').next().unwrap_or(v6)
    } else {
        hostport.rsplit_once(':').map_or(hostport, |(h, _)| h)
    };
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v4) if v4.is_loopback() => Class::Local,
            std::net::IpAddr::V6(v6) if v6.is_loopback() => Class::Local,
            std::net::IpAddr::V4(v4) => {
                // RFC 1918 and link-local. Not 100.64/10: carrier NAT shares it with tailnets, and
                // a receipt errs toward external.
                if v4.is_private() || v4.is_link_local() {
                    Class::LocalNetwork
                } else {
                    Class::ExternalCloud
                }
            }
            std::net::IpAddr::V6(v6) => {
                // Unique-local (fc00::/7) and link-local (fe80::/10).
                let s = v6.segments()[0];
                if (s & 0xfe00) == 0xfc00 || (s & 0xffc0) == 0xfe80 {
                    Class::LocalNetwork
                } else {
                    Class::ExternalCloud
                }
            }
        };
    }
    // Names err toward external: only `localhost` itself is local (a `*.localhost` name can be
    // resolved by DNS), and only a tailnet name is private (`.internal` can be a cloud network).
    if host == "localhost" {
        Class::Local
    } else if host.ends_with(".ts.net") {
        Class::LocalNetwork
    } else {
        Class::ExternalCloud
    }
}

/// One file per session beside the log, listing the files already receipted (by hash of path).
fn seen_path(wal: &Path, session: &str) -> PathBuf {
    wal.with_file_name("receipt-seen").join(session)
}

/// The path's hash with the file's size and modified time: the same file read again unchanged is
/// one receipt, and read again after it changed is a new one (new bytes went to the model). Read
/// from metadata, so a repeat read of a large file is not hashed again.
fn fingerprint(path: &Path) -> String {
    let name = Frame::hash_payload_reader(path.as_os_str().as_encoded_bytes())
        .map(|(h, _)| h)
        .unwrap_or_default();
    let (len, mtime) = std::fs::metadata(path).map_or((0, 0), |m| {
        let t = m
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos());
        (m.len(), t)
    });
    format!("{name}:{len}:{mtime}")
}

/// Open without blocking and keep the handle only if it is a regular file: a FIFO swapped in after
/// the `is_file` check cannot hang the hook.
fn open_regular(path: &Path) -> Option<std::fs::File> {
    let mut o = std::fs::OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.custom_flags(libc::O_NONBLOCK);
    }
    let f = o.open(path).ok()?;
    f.metadata().ok()?.is_file().then_some(f)
}

fn already(seen: &Path, key: &str) -> bool {
    std::fs::symlink_metadata(seen).is_ok_and(|m| m.is_file())
        && std::fs::read_to_string(seen).is_ok_and(|t| t.lines().any(|l| l == key))
}

/// Append one line, owner-only, never through a link (this runs with the user's authority).
fn remember(seen: &Path, key: &str) -> std::io::Result<()> {
    if let Some(dir) = seen.parent() {
        if std::fs::symlink_metadata(dir).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(std::io::Error::other("receipt-seen is a link"));
        }
        let mut b = std::fs::DirBuilder::new();
        b.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            b.mode(0o700);
        }
        b.create(dir)?;
    }
    let mut o = std::fs::OpenOptions::new();
    o.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    o.open(seen)?.write_all(format!("{key}\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_are_classed_by_where_the_model_runs() {
        for (url, class, dest) in [
            ("http://127.0.0.1:11434", Class::Local, "127.0.0.1:11434"),
            ("http://localhost:8080/v1", Class::Local, "localhost:8080"),
            ("http://[::1]:9000", Class::Local, "[::1]:9000"),
            (
                "http://192.168.1.20:4000",
                Class::LocalNetwork,
                "192.168.1.20:4000",
            ),
            ("http://100.101.2.3", Class::ExternalCloud, "100.101.2.3"),
            (
                "http://app.localhost:3000",
                Class::ExternalCloud,
                "app.localhost:3000",
            ),
            ("https://llm.internal", Class::ExternalCloud, "llm.internal"),
            (
                "https://box.tail1234.ts.net",
                Class::LocalNetwork,
                "box.tail1234.ts.net",
            ),
            (
                "https://user:pw@proxy.example.com/x",
                Class::ExternalCloud,
                "proxy.example.com",
            ),
            ("https://8.8.8.8", Class::ExternalCloud, "8.8.8.8"),
        ] {
            let h = host_of(url).unwrap();
            assert_eq!(h, dest, "{url}");
            assert_eq!(class_of(&h), class, "{url}");
        }
    }

    #[test]
    fn a_url_with_text_outside_the_charset_names_no_host() {
        assert_eq!(host_of("https://evil.com\n<script>"), None);
        assert_eq!(host_of("https://-flag"), None);
        assert_eq!(host_of(""), None);
        // An `@` past the authority: never a host from the path, never a credential as the host.
        assert_eq!(host_of("https://gw.example.com/v1?tag=a@127.0.0.1"), None);
        assert_eq!(host_of("https://gw.example.com/u/me@192.168.1.5/x"), None);
        assert_eq!(host_of("https://u:p#x@proxy.example.com"), None);
        assert_eq!(host_of("https://u:p?x/y@proxy.example.com/v1"), None);
    }
}
