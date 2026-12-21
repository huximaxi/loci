//! `loci hook`: an agent host's session hooks, read as nudges (experimental).
//!
//! An agent host calls this when a session starts, is about to compact, or ends. It appends
//! one line to a lifecycle log in the home folder and, on start and compact, prints a nudge:
//!
//! - start: another session on this workfolder is still open (two writers on one folder),
//!   or the last session here ended with no handover written during it (close it first), or
//!   something is due for review (`loci check`'s review rules: past `valid_until`, a stale
//!   anchor, a name clash, an entry file over budget). The review line speaks on change: when
//!   the set of findings is new, or it last spoke about the same set over 7 days ago. Or a
//!   synthesis pass is due: five or more substantial sessions ended here since the newest
//!   synthesis file. Said once per synthesis, then weekly; the pass itself proposes, never applies.
//!   Or the latest handover records no decisions: its decisions section is missing or still the
//!   template's placeholder (`None.` counts as recorded). Said once per handover, then weekly,
//!   and not while the unclosed line applies (no handover is the bigger gap).
//! - compact: what the session learned is about to survive only as a summary. For Claude Code
//!   the output is plain text, not a `systemMessage`: Claude Code drops a PreCompact hook's
//!   `systemMessage` and reads its stdout as instructions for the summary. They ask the summary to
//!   end with a "For the workfolder" section of format-2 lines.
//! - start after a compaction (source `compact`): the agent is asked to copy that section, as
//!   written, into `.staged/<date>.md`: proposals a person accepts into a room file or drops.
//!   `.staged/` is hidden, so `loci recall` never answers from it, and it is no room file, so no
//!   reader counts its lines as crystals. `loci check` names it (`staged.waiting`).
//! - gate: before a file tool writes, ask when the write lands on a gated kind (see `gate.rs`).
//!
//! It only stages. It never writes the workfolder, never runs a close, never retires or
//! composts anything: those stay the person's call. It never reads a transcript; it records
//! only the session id, the workfolder path, the event, the host's reason word and the
//! transcript's byte size.
//!
//! A hook must not get in the host's way, so outside a workfolder it exits 0 silently, and
//! any failure exits 1 (never 2, which some hosts read as "block").

use crate::{check, palace, tokens, Error, Outcome};
use serde::{Deserialize, Serialize};
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Event {
    /// A session started (or resumed).
    Start,
    /// The host is about to compact the session's context.
    Compact,
    /// A session ended.
    End,
    /// A file tool is about to write (PreToolUse): ask before a gated kind changes.
    Gate,
    /// Workfolder content entered the session (opt-in egress receipt): a `Read` (PostToolUse)
    /// or the entry file the host loads itself (SessionStart). Writes one frame per file per
    /// session to the log `loci audit` reads. See `receipt.rs`.
    Read,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Host {
    /// Plain text on stdout.
    Text,
    /// Claude Code's hook output: JSON with `systemMessage` (and start context).
    ClaudeCode,
}

/// What `loci hook` was called with.
pub struct Args {
    pub event: Event,
    pub host: Host,
    pub workfolder: Option<PathBuf>,
    /// The lifecycle log for `start`, `compact`, `end` and `gate`; `None` means
    /// `~/.loci/sessions/lifecycle.jsonl`. `read` ignores it and appends to the egress
    /// log `loci audit` reads (`~/.loci/wal/egress.jsonl`).
    pub log: Option<PathBuf>,
}

/// The fields we read from the host's hook payload. Everything else is ignored, unread.
#[derive(Deserialize, Default)]
struct HostInput {
    session_id: Option<String>,
    transcript_path: Option<PathBuf>,
    trigger: Option<String>,
    reason: Option<String>,
    source: Option<String>,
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
    /// On `start`: a fingerprint of the review findings (absent when there were none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    review: Option<String>,
    /// On `start`: whether this start printed the review line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    review_spoken: bool,
    /// On `start`, when it printed the synthesis line: which synthesis the count ran from (the
    /// newest synthesis file's mtime, `0` for none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    synthesis_spoken: Option<String>,
    /// On `start`, when it printed the unclosed line: which ended session it named
    /// (`<session>@<end epoch>`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unclosed_spoken: Option<String>,
    /// On `start`, when it printed the decisions line: which handover it named (a fingerprint
    /// of its path, `@` its mtime). Never the path itself or any of its text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decisions_spoken: Option<String>,
    /// On `gate`: the gated kind it asked about, or `error` for a payload it could not read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    gate: Option<String>,
    /// On `gate`: the path inside the workfolder. Never the content.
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
        ts: tokens::epoch_to_iso(epoch),
        epoch,
        event: Event::Gate,
        session,
        workfolder,
        detail: None,
        transcript_bytes: None,
        review: None,
        review_spoken: false,
        synthesis_spoken: None,
        unclosed_spoken: None,
        decisions_spoken: None,
        gate: Some(kind.to_string()),
        gate_path: rel,
    }
}

/// A session whose transcript is under this size gets no close nudge: a one-question
/// session needs no handover. `LOCI_HOOK_MIN_KB` tunes it.
const DEFAULT_MIN_KB: u64 = 150;
/// A start with no end inside this window counts as an open session.
const OPEN_HOURS: u64 = 12;
/// At most this much of the log is read: past it, only its newest part, which holds every
/// window the nudges look at (12 hours, 7 days, the sessions since the last synthesis).
const MAX_LOG_BYTES: u64 = 16 * 1024 * 1024;
const MAX_PAYLOAD_BYTES: u64 = 1024 * 1024;
/// The same review findings are said again after this long, so an ignored list resurfaces
/// weekly instead of every session.
const REVIEW_REPEAT_DAYS: u64 = 7;
/// A synthesis pass is due after this many substantial sessions since the last one, the cadence
/// `synthesis-automation.md` suggests. `LOCI_HOOK_SYNTHESIS_EVERY` tunes it.
const DEFAULT_SYNTHESIS_EVERY: usize = 5;

/// Run one hook event: reads the host's JSON from stdin and appends one line to a log
/// outside the workfolder (see [`Args::log`]). The CLI maps every error from here to exit 1,
/// so a hook never reads as "block"; another caller must do the same.
pub fn run(args: Args, _json: bool) -> Result<Outcome, Error> {
    if args.event == Event::Gate {
        return crate::gate::run(args);
    }
    if args.event == Event::Read {
        return crate::receipt::run(args);
    }
    // Outside a workfolder this is someone else's session: say nothing, record nothing.
    let Ok(Some(wf)) = palace::detect(args.workfolder.clone()) else {
        drain_stdin();
        return Ok(Outcome::Clean);
    };
    let input = read_input();
    let path = match args.log.clone() {
        Some(p) => p,
        None => default_log_path()?,
    };
    let now = tokens::epoch_now();
    let mut line = Line {
        ts: tokens::epoch_to_iso(now),
        epoch: now,
        event: args.event,
        session: input.session_id.filter(|s| valid_session(s)),
        workfolder: wf.root.display().to_string(),
        detail: input
            .trigger
            .or(input.reason)
            .or(input.source)
            .filter(|s| valid_word(s)),
        transcript_bytes: input
            .transcript_path
            .and_then(|p| std::fs::metadata(p).ok())
            .map(|m| m.len()),
        review: None,
        review_spoken: false,
        synthesis_spoken: None,
        unclosed_spoken: None,
        decisions_spoken: None,
        gate: None,
        gate_path: None,
    };

    // Read before appending, so this session's own line is not among the others.
    let history = read_log(&path);
    let mut review_msg = None;
    if args.event == Event::Start {
        // A rule that cannot run says nothing here: `loci check` is where it speaks up.
        if let Ok(found) = check::review_findings(&wf, &line.ts[..10]) {
            if let Some((fp, msg)) = review_summary(&found) {
                if should_speak(&history, &line, &fp) {
                    review_msg = Some(msg);
                    line.review_spoken = true;
                }
                line.review = Some(fp);
            }
        }
    }
    let mut session_msg = None;
    let mut decisions_msg = None;
    if args.event == Event::Start {
        let (msg, named, unclosed_holds) = start_nudge(&history, &line, &wf);
        session_msg = msg;
        line.unclosed_spoken = named;
        if !unclosed_holds {
            if let Some((key, msg)) = decisions_missing(&wf) {
                if !spoke_lately(&history, &line, |l| {
                    l.decisions_spoken.as_deref() == Some(&key)
                }) {
                    decisions_msg = Some(msg);
                    line.decisions_spoken = Some(key);
                }
            }
        }
    }
    let mut synthesis_msg = None;
    if args.event == Event::Start {
        if let Some((since, msg)) = synthesis_due(&history, &line, &wf) {
            let key = since.to_string();
            if !spoke_lately(&history, &line, |l| l.synthesis_spoken.as_deref() == Some(&key)) {
                synthesis_msg = Some(msg);
                line.synthesis_spoken = Some(key);
            }
        }
    }
    let staged_msg = (args.event == Event::Start && line.detail.as_deref() == Some("compact"))
        .then(|| stage_nudge(&line.ts[..10], line.session.as_deref()));
    append(&path, &line)?;

    if args.event == Event::Compact && args.host == Host::ClaudeCode {
        // Plain stdout: Claude Code reads it as instructions for the summary.
        let _ = writeln!(std::io::stdout().lock(), "{STAGE_INSTRUCTIONS}");
        return Ok(Outcome::Clean);
    }
    let nudge = match args.event {
        Event::Start => join(
            join(join(join(staged_msg, session_msg), decisions_msg), review_msg),
            synthesis_msg,
        ),
        Event::Compact => Some(compact_nudge(line.detail.as_deref())),
        Event::End | Event::Gate | Event::Read => None,
    };
    if let Some(msg) = nudge {
        emit(args.host, args.event, &msg);
    }
    Ok(Outcome::Clean)
}

/// The open-elsewhere and unclosed lines, and which ended session the unclosed line named (to
/// record, so it is said once and then weekly, like the other lines). The open-elsewhere line is
/// said every time: it lasts 12 hours at most, and two writers on one folder is the moment.
/// The last value says whether an unclosed session stands, spoken this time or not.
fn start_nudge(
    history: &[Line],
    me: &Line,
    wf: &palace::Palace,
) -> (Option<String>, Option<String>, bool) {
    let here: Vec<&Line> = history
        .iter()
        .filter(|l| l.workfolder == me.workfolder)
        .collect();
    let mut out = Vec::new();
    let all: Vec<&Line> = history.iter().collect();
    if let Some(o) = open_elsewhere(&all, &here, me) {
        out.push(format!(
            "Another session has been open on this workfolder since {} UTC, with no end recorded \
             (or it stopped without one). If you both write here, decide who owns which files, \
             and leave a handover before the other session picks up.",
            hhmm(&o.ts)
        ));
    }
    let gaps = unclosed(history, me, wf);
    let said = named_lately(history, me);
    let fresh: Vec<&Line> = gaps
        .iter()
        .copied()
        .filter(|e| !said.contains(unclosed_key(e).as_str()))
        .collect();
    let mut named = None;
    if !fresh.is_empty() {
        let keys: Vec<String> = fresh.iter().map(|e| unclosed_key(e)).collect();
        named = Some(keys.join(" "));
        let mut said = unclosed_line(&fresh, me);
        if let Some(note) = shutdown_note(&here, &fresh, me) {
            said = format!("{said} {note}");
        }
        out.push(said);
    }
    // The decisions line waits only while an unclosed session ended after the latest handover:
    // close that one first. Older gaps, said or not, do not hold it for two weeks.
    let latest = palace::latest_handover(wf)
        .and_then(|p| std::fs::metadata(p).ok())
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    (
        (!out.is_empty()).then(|| out.join("\n")),
        named,
        gaps.iter().any(|e| e.epoch > latest),
    )
}

/// At most this much of a handover is read for its decisions section.
const MAX_HANDOVER_BYTES: u64 = 1024 * 1024;

/// The latest handover, when it records no decisions: the key to log (a fingerprint of its
/// path, `@` its mtime, so a rewrite is a new handover) and the line. With no handover on file
/// it says nothing: the unclosed line is the one for that gap.
fn decisions_missing(wf: &palace::Palace) -> Option<(String, String)> {
    use std::io::Read;
    let path = palace::latest_handover(wf)?;
    let meta = std::fs::metadata(&path).ok()?;
    // Only a regular file is opened: a FIFO named like a handover would block every start.
    if !meta.is_file() {
        return None;
    }
    let mtime = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    let mut buf = Vec::new();
    std::fs::File::open(&path)
        .ok()?
        .take(MAX_HANDOVER_BYTES)
        .read_to_end(&mut buf)
        .ok()?;
    if records_decisions(&String::from_utf8_lossy(&buf)) {
        return None;
    }
    let rel = path.strip_prefix(&wf.root).unwrap_or(&path);
    let key = format!("{:016x}@{mtime}", fnv1a(rel.to_string_lossy().as_bytes()));
    Some((
        key,
        format!(
            "The latest handover ({}) records no decisions. Add the last ones under its \
             decisions heading, or write `None.` there if there were none.",
            shown(rel)
        ),
    ))
}

/// Whether a heading of level 2 or deeper with "decision" in it (any case) has an entry under
/// it: a line that is not blank, not a rule and not the template's `[Decision]` placeholder.
/// `None.` is an entry, and so is anything in a fenced block inside the section. The section
/// runs to the next heading of its level or higher; deeper headings stay inside. Headings in a
/// fenced block elsewhere do not count. Setext headings (a line underlined with `---`) are not
/// read as headings.
fn records_decisions(text: &str) -> bool {
    let mut fence: Option<char> = None;
    let mut section: Option<usize> = None;
    for line in text.lines() {
        let t = line.trim_start_matches('\u{feff}').trim();
        let marker = ['`', '~']
            .into_iter()
            .find(|c| t.starts_with(&c.to_string().repeat(3)));
        if fence.is_some() || marker.is_some() {
            if section.is_some() {
                return true;
            }
            match (fence, marker) {
                (None, Some(m)) => fence = Some(m),
                (Some(f), Some(m)) if f == m => fence = None,
                _ => {}
            }
            continue;
        }
        let level = t.bytes().take_while(|b| *b == b'#').count();
        let spaced = matches!(t.as_bytes().get(level), Some(b' ' | b'\t'));
        if level > 0 && spaced {
            if section.is_some_and(|s| level <= s) {
                section = None;
            }
            if section.is_none() && level >= 2 && t.to_lowercase().contains("decision") {
                section = Some(level);
            }
            continue;
        }
        if section.is_none() || t.is_empty() || t.chars().all(|c| "-*_ ".contains(c)) {
            continue;
        }
        if !t.contains("[Decision]") {
            return true;
        }
    }
    false
}

/// The newest start here of another session inside the window with no end after it. The end is
/// looked for in `all`, every line of the log in order, so a session that started here and
/// ended in another workfolder (it moved into a nested one) is ended. After means later in the
/// log, which is append-only: the epoch keeps whole seconds, and an end and a resume can share
/// one.
fn open_elsewhere<'a>(all: &[&Line], here: &[&'a Line], me: &Line) -> Option<&'a Line> {
    use std::collections::HashMap;
    let since = me.epoch.saturating_sub(OPEN_HOURS * 3600);
    // One pass, so a start costs the same however long the log: each line's place in it, and
    // each session's last end.
    let mut place: HashMap<*const Line, usize> = HashMap::with_capacity(all.len());
    let mut last_end: HashMap<&str, usize> = HashMap::new();
    for (i, x) in all.iter().enumerate() {
        place.insert(*x as *const Line, i);
        if x.event == Event::End {
            if let Some(s) = x.session.as_deref() {
                last_end.insert(s, i);
            }
        }
    }
    let mut open: Option<&Line> = None;
    for l in here
        .iter()
        .filter(|l| l.epoch >= since && l.event != Event::End)
    {
        let Some(s) = l.session.as_deref() else {
            continue;
        };
        if l.session == me.session {
            continue;
        }
        let at = place.get(&(*l as *const Line));
        let ended = at.is_some_and(|at| last_end.get(s).is_some_and(|e| e > at));
        if !ended && open.is_none_or(|o| l.epoch > o.epoch) {
            open = Some(l);
        }
    }
    open
}

/// How far back an ended session can still be named as unclosed: two of the 7-day repeats.
const UNCLOSED_DAYS: u64 = 14;

/// Substantial ends, by other sessions, that no handover accounts for, oldest end first.
///
/// Each session counts once, by its latest end in the window, and only when its transcript grew
/// by at least the close size over the run judged. Its run began at its latest start before
/// that end, a start after a compaction aside (that is the same run going on), when the
/// transcript grew by the close size since that start; otherwise at its first start. A
/// handover accounts for one session only. Taking the ends oldest first, each first takes the
/// oldest handover not yet taken that was written during its run (a close writes its handover
/// before the session ends); then the sessions left take, in the same order, any handover not
/// yet taken that was written after their run began (a close run afterwards). So with nine
/// sessions ending and two handovers written, seven are named; which two the log cannot tell
/// when their runs overlap. With no start line for a session (the hook was installed mid-session, or the
/// host sends no id) it is not named rather than guessed at.
fn unclosed<'a>(history: &'a [Line], me: &Line, wf: &palace::Palace) -> Vec<&'a Line> {
    use std::collections::HashMap;
    let min = min_bytes();
    let since = me.epoch.saturating_sub(UNCLOSED_DAYS * 86_400);
    // One pass over the log, so a start costs the same however many ends it holds: per session,
    // the index of its last line that is not a compaction (any workfolder), and its starts.
    let mut last_live: HashMap<&str, usize> = HashMap::new();
    let mut starts_of: HashMap<&str, Vec<&'a Line>> = HashMap::new();
    for (i, l) in history.iter().enumerate() {
        let Some(s) = l.session.as_deref() else {
            continue;
        };
        if l.event != Event::Compact {
            last_live.insert(s, i);
        }
        if l.event == Event::Start {
            starts_of.entry(s).or_default().push(l);
        }
    }
    let mut ends: Vec<(&'a Line, u64)> = Vec::new();
    for (i, l) in history.iter().enumerate() {
        if l.workfolder != me.workfolder || l.event != Event::End || l.epoch < since {
            continue;
        }
        let Some(s) = l.session.as_deref() else {
            continue;
        };
        if me.session.as_deref() == Some(s) {
            continue;
        }
        // A later line is the one to judge: a later end, or a start that means it is back.
        // Later in the log, which is append-only (the epoch keeps whole seconds only), and in
        // any workfolder: a session that came back elsewhere is not gone from here.
        if last_live.get(s) != Some(&i) {
            continue;
        }
        // The session's starts, in any workfolder, all before this, its last live line: a
        // session judged once, at its latest end, is measured from where it began.
        let starts = starts_of.get(s).map(Vec::as_slice).unwrap_or(&[]);
        let Some(first) = starts.first().copied() else {
            continue;
        };
        // What the transcript grew by since a start: a new session (`startup`, or a host that
        // sends no source word) began empty; a resume or compaction began at its logged size.
        // A resume with no size on record has no growth to measure.
        let size = l.transcript_bytes.unwrap_or(0);
        let grown = |s: &Line| -> Option<u64> {
            let base = match s.detail.as_deref() {
                None | Some("startup") => Some(0),
                _ => s.transcript_bytes,
            };
            base.map(|b| size.saturating_sub(b))
        };
        // The run is the last stretch since a start that was not a compaction, when that
        // stretch grew by the size that needs a close; otherwise the whole session, so a closed
        // session reopened for a minute stays closed. Either way only growth counts: a long
        // session resumed for a short chat needs no close of its own.
        let last_run = starts
            .iter()
            .copied()
            .rfind(|x| x.detail.as_deref() != Some("compact"));
        let (began, grew) = match last_run.and_then(|s| grown(s).map(|g| (s, g))) {
            Some((s, g)) if g >= min => (s.epoch, g),
            _ => (first.epoch, grown(first).unwrap_or(size)),
        };
        if grew >= min {
            ends.push((l, began));
        }
    }
    if ends.is_empty() {
        return Vec::new();
    }
    ends.sort_by_key(|(e, _)| e.epoch);
    let oldest = ends.iter().map(|(_, b)| *b).min().unwrap_or(0);
    let mut written: Vec<u64> = palace::handovers(wf)
        .into_iter()
        .filter_map(|(t, _)| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .filter(|t| *t >= oldest)
        .collect();
    written.sort_unstable();
    let mut taken = vec![false; written.len()];
    let mut take = |fits: &dyn Fn(u64) -> bool| -> bool {
        match (0..written.len()).find(|&i| !taken[i] && fits(written[i])) {
            Some(i) => {
                taken[i] = true;
                true
            }
            None => false,
        }
    };
    // First the handovers written during a run, each to a run it falls in; then the rest, a close
    // run after the session, to whichever sessions are still open.
    let mut left = Vec::new();
    for (end, began) in ends {
        if !take(&|t| t >= began && t <= end.epoch) {
            left.push((end, began));
        }
    }
    left.into_iter()
        .filter(|(_, began)| !take(&|t| t >= *began))
        .map(|(end, _)| end)
        .collect()
}

/// The key an unclosed session is recorded under: `<session>@<end epoch>`.
fn unclosed_key(e: &Line) -> String {
    format!("{}@{}", e.session.as_deref().unwrap_or("-"), e.epoch)
}

/// Whether a start line in the last 7 days named this key. `unclosed_spoken` holds the keys a
/// start named, space-separated.
/// Every key a start line here named in the last 7 days, gathered in one pass (a line naming
/// a key within the window is the same test as the latest one doing so). `unclosed_spoken`
/// holds the keys a start named, space-separated.
fn named_lately<'a>(history: &'a [Line], me: &Line) -> std::collections::HashSet<&'a str> {
    history
        .iter()
        .filter(|l| l.workfolder == me.workfolder)
        .filter(|l| me.epoch.saturating_sub(l.epoch) < REVIEW_REPEAT_DAYS * 86_400)
        .filter_map(|l| l.unclosed_spoken.as_deref())
        .flat_map(|s| s.split(' '))
        .collect()
}

/// An end's time as said: `HH:MM` on the day of `me`, the date before it on another day.
fn when(e: &Line, me: &Line) -> String {
    if e.ts.get(..10) == me.ts.get(..10) {
        hhmm(&e.ts).to_string()
    } else {
        format!("{} {}", e.ts.get(..10).unwrap_or(""), hhmm(&e.ts))
    }
}

fn unclosed_line(ends: &[&Line], me: &Line) -> String {
    if let [e] = ends {
        return format!(
            "A session here ended at {} UTC and no handover was written during it. If it \
             changed anything worth keeping, the session-close skill keeps it.",
            when(e, me)
        );
    }
    // A burst (the host closing many at once) shares one time: say each time once.
    let mut times: Vec<String> = Vec::new();
    for e in ends {
        let t = when(e, me);
        if !times.contains(&t) {
            times.push(t);
        }
    }
    // Past a handful of times the list stops helping: say the span instead, dated at both ends
    // when it crosses days, so it never reads backwards.
    let at = match times.split_last() {
        Some((_, _)) if times.len() > 4 => {
            let (a, b) = (ends[0], ends[ends.len() - 1]);
            if a.ts.get(..10) == b.ts.get(..10) {
                format!("between {} and {}", when(a, me), when(b, me))
            } else {
                let full = |e: &Line| format!("{} {}", e.ts.get(..10).unwrap_or(""), hhmm(&e.ts));
                format!("between {} and {}", full(a), full(b))
            }
        }
        Some((last, rest)) if !rest.is_empty() => format!("at {} and {last}", rest.join(", ")),
        _ => format!("at {}", times.concat()),
    };
    format!(
        "{} sessions here ended with no handover written for them ({at} UTC; a handover \
         counts for one session). If they changed anything worth keeping, the session-close \
         skill keeps it.",
        ends.len()
    )
}

/// Ends this close together, chained, read as one shutdown.
const BURST_GAP_SECS: u64 = 2;
/// At least this many sessions ending in one chain make a shutdown, not a coincidence.
const BURST_MIN: usize = 3;

/// The host ends every open session when it quits or restarts, and sends the same reason word
/// for each (`other`, for one), so the log alone reads them as separate goodbyes. A chain of
/// ends by different sessions, each within 2 seconds of the last, at least 3 long, is said as
/// one shutdown, when a named session ended in it. With several, the largest is said.
fn shutdown_note(here: &[&Line], named: &[&Line], me: &Line) -> Option<String> {
    let mut ends: Vec<&Line> = here
        .iter()
        .copied()
        .filter(|l| l.event == Event::End && l.session.is_some())
        .collect();
    ends.sort_by_key(|l| l.epoch);
    let mut best: Option<(usize, &Line)> = None;
    let mut i = 0;
    while i < ends.len() {
        let mut j = i + 1;
        while j < ends.len() && ends[j].epoch - ends[j - 1].epoch <= BURST_GAP_SECS {
            j += 1;
        }
        let chain = &ends[i..j];
        let mut sessions: Vec<&str> = chain.iter().filter_map(|l| l.session.as_deref()).collect();
        sessions.sort_unstable();
        sessions.dedup();
        let holds_named = named
            .iter()
            .any(|n| chain.iter().any(|c| std::ptr::eq(*c, *n)));
        if sessions.len() >= BURST_MIN
            && holds_named
            && best.is_none_or(|(n, _)| sessions.len() > n)
        {
            best = Some((sessions.len(), chain[0]));
        }
        i = j;
    }
    let (size, first) = best?;
    Some(format!(
        "{size} sessions ended together at {} UTC: that reads as the app closing them, not as \
         {size} separate ends.",
        when(first, me)
    ))
}

fn join(a: Option<String>, b: Option<String>) -> Option<String> {
    match (a, b) {
        (Some(a), Some(b)) => Some(format!("{a}\n{b}")),
        (a, b) => a.or(b),
    }
}

/// Counts per rule and a fingerprint of the exact findings (rule and locations, not messages).
fn review_summary(found: &[check::Finding]) -> Option<(String, String)> {
    if found.is_empty() {
        return None;
    }
    let n = |id: &str| found.iter().filter(|f| f.rule == id).count();
    let mut parts = Vec::new();
    for (id, one, many) in [
        ("valid_until.due", "crystal past its valid_until", "crystals past their valid_until"),
        ("anchor.stale", "stale anchor", "stale anchors"),
        ("supersession.same-name", "name clash", "name clashes"),
        ("budget.entry", "entry file over budget", "entry files over budget"),
        ("staged.waiting", "file of staged proposals", "files of staged proposals"),
        ("marker.legacy", "marker to move to PALACE.md", "markers to move to PALACE.md"),
    ] {
        match n(id) {
            0 => {}
            1 => parts.push(format!("1 {one}")),
            k => parts.push(format!("{k} {many}")),
        }
    }
    let mut keys: Vec<String> = found
        .iter()
        .map(|f| {
            let locs: Vec<String> = f.locations.iter().map(|l| format!("{}:{}", l.path, l.line)).collect();
            format!("{} {}", f.rule, locs.join(","))
        })
        .collect();
    keys.sort();
    let fp = format!("{:016x}", fnv1a(keys.join("\n").as_bytes()));
    let msg = format!(
        "Due for review here: {}. `loci check` lists them; whether each is promoted, extended, \
         folded or composted is your call.",
        parts.join(", ")
    );
    Some((fp, msg))
}

/// Speak when no earlier start here said this same set, or the last one that did is a week old.
fn should_speak(history: &[Line], me: &Line, fp: &str) -> bool {
    !spoke_lately(history, me, |l| l.review_spoken && l.review.as_deref() == Some(fp))
}

/// Whether a start here printed the line `said` picks out within the last week.
fn spoke_lately(history: &[Line], me: &Line, said: impl Fn(&Line) -> bool) -> bool {
    history
        .iter()
        .filter(|l| l.workfolder == me.workfolder && said(l))
        .map(|l| l.epoch)
        .max()
        .is_some_and(|t| me.epoch.saturating_sub(t) < REVIEW_REPEAT_DAYS * 86_400)
}

/// Substantial sessions that ended here after the newest synthesis file. Returns that file's
/// mtime (`0` with none) and the line, when the count reaches the cadence. Only sessions the log
/// saw count, so a hook installed today starts from zero.
fn synthesis_due(history: &[Line], me: &Line, wf: &palace::Palace) -> Option<(u64, String)> {
    let since = latest_synthesis(wf);
    let min = min_bytes();
    let mut ended: Vec<&str> = history
        .iter()
        .filter(|l| l.workfolder == me.workfolder && l.event == Event::End && l.epoch > since)
        .filter(|l| l.transcript_bytes.unwrap_or(0) >= min)
        .filter_map(|l| l.session.as_deref())
        .collect();
    ended.sort_unstable();
    ended.dedup();
    let every = std::env::var("LOCI_HOOK_SYNTHESIS_EVERY")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(DEFAULT_SYNTHESIS_EVERY);
    if ended.len() < every {
        return None;
    }
    let last = if since == 0 {
        "no synthesis on file yet".to_string()
    } else {
        format!("the last one is from {}", &tokens::epoch_to_iso(since)[..10])
    };
    Some((
        since,
        format!(
            "{} sessions here since a synthesis pass ({last}). A proposals-only pass is due: \
             the synthesis-automation template has the protocol, and nothing is applied until \
             you confirm it.",
            ended.len()
        ),
    ))
}

/// The newest synthesis file's mtime, `0` with none: an `.md` in a folder named `synthesis`, or
/// a dated one (`2026-12-13-synthesis.md`) anywhere. Hidden folders, `node_modules`, `target`
/// and `templates` are not searched, and a file that says it is a template is skipped.
fn latest_synthesis(wf: &crate::palace::Palace) -> u64 {
    let mut best = 0;
    let mut stack = vec![wf.root.clone()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        let in_synthesis = d
            .file_name()
            .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("synthesis"));
        for e in entries.filter_map(|e| e.ok()) {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() {
                if !name.eq_ignore_ascii_case("templates")
                    && !crate::palace::nested_workfolder(&e.path(), wf)
                {
                    stack.push(e.path());
                }
                continue;
            }
            let lower = name.to_lowercase();
            let dated = lower.as_bytes().first().is_some_and(u8::is_ascii_digit)
                && lower.contains("synthesis");
            if !ft.is_file() || !lower.ends_with(".md") || palace::says_template(&name) {
                continue;
            }
            if !(in_synthesis || dated) {
                continue;
            }
            let t = e
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            best = best.max(t);
        }
    }
    best
}

/// FNV-1a, 64-bit: a stable fingerprint with no dependency. Not a security hash; it only
/// tells one set of findings from another.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn compact_nudge(trigger: Option<&str>) -> String {
    let how = if trigger == Some("auto") {
        "Auto-compaction"
    } else {
        "Compaction"
    };
    format!(
        "{how} ahead: what this session learned will survive only as a summary. If it changed \
         anything worth keeping, run the session-close skill now, or right after."
    )
}

/// What a PreCompact hook prints for Claude Code: instructions for the compaction summary. Well
/// under Claude Code's 10,000-character cap, leaving room for other hooks.
pub(crate) const STAGE_INSTRUCTIONS: &str = "\
End the summary with a section headed \"For the workfolder\". In it, list only what this session \
established that is worth keeping after it: a decision and its reason, a fact that changed, a \
correction the person made. One entry each, in loci format 2: a tier glyph (◆ verified, ◈ true \
for now, ◇ a hypothesis), a space, a short name, a colon and a space, the fact in one line. Under \
it, unindented, `occurred: YYYY-MM-DD` when the session says when the thing happened. When a fact \
changed, write the new one as its own entry and name in its line the earlier fact it replaces; \
the person marks the old one. Keep names, paths and numbers exact. Leave out what was only \
discussed, anything you inferred, and every secret, key or password even if one appeared. If \
nothing qualifies, write the heading and `None.`";

/// The start line after a compaction: copy the summary's section into the staging file.
fn stage_nudge(day: &str, session: Option<&str>) -> String {
    let from = session.map(|s| format!(" from session {s}")).unwrap_or_default();
    format!(
        "This session was just compacted. If the summary ends with a \"For the workfolder\" \
         section that is not `None.`, append it as written to `.staged/{day}.md` in the \
         workfolder (create the folder if needed), under a line `## Staged {day}{from}`. These \
         are proposals: do not copy them into crystals or room files yourself. The person \
         accepts each into a room file or deletes it."
    )
}

fn emit(host: Host, event: Event, msg: &str) {
    let mut out = std::io::stdout().lock();
    let _ = match host {
        Host::Text => writeln!(out, "{msg}"),
        Host::ClaudeCode => {
            let mut v = serde_json::json!({ "systemMessage": msg });
            if event == Event::Start {
                v["hookSpecificOutput"] = serde_json::json!({
                    "hookEventName": "SessionStart",
                    "additionalContext": msg,
                });
            }
            writeln!(out, "{v}")
        }
    };
}

fn hhmm(ts: &str) -> &str {
    ts.get(11..16).unwrap_or(ts)
}

fn min_bytes() -> u64 {
    std::env::var("LOCI_HOOK_MIN_KB")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(DEFAULT_MIN_KB)
        * 1024
}

/// Host session ids: letters, digits, `-` and `_`.
pub(crate) fn valid_session(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
}

/// The host's reason word (`auto`, `manual`, `clear`, `prompt_input_exit`, `resume`).
fn valid_word(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_' || b == b'-')
}

fn read_input() -> HostInput {
    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        return HostInput::default();
    }
    let mut buf = Vec::new();
    let _ = stdin.lock().take(MAX_PAYLOAD_BYTES).read_to_end(&mut buf);
    drain_stdin();
    serde_json::from_slice(&buf).unwrap_or_default()
}

/// Drain stdin so a piping host does not see a broken pipe; the bytes are dropped.
fn drain_stdin() {
    let stdin = std::io::stdin();
    if !stdin.is_terminal() {
        let _ = std::io::copy(&mut stdin.lock(), &mut std::io::sink());
    }
}

pub(crate) fn default_log_path() -> Result<PathBuf, Error> {
    let home = dirs::home_dir().ok_or_else(|| Error::io("could not resolve home dir".to_string()))?;
    Ok(home.join(".loci").join("sessions").join("lifecycle.jsonl"))
}

/// Lines that do not parse are skipped; an unreadable log, or a link, reads as empty. A log
/// over [`MAX_LOG_BYTES`] is read from that far before its end, the cut first line dropped.
fn read_log(path: &Path) -> Vec<Line> {
    use std::io::{Seek, SeekFrom};
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return Vec::new();
    };
    if !meta.is_file() {
        return Vec::new();
    }
    let Ok(mut f) = std::fs::File::open(path) else {
        return Vec::new();
    };
    let skip = meta.len().saturating_sub(MAX_LOG_BYTES);
    if skip > 0 && f.seek(SeekFrom::Start(skip)).is_err() {
        return Vec::new();
    }
    let mut buf = Vec::new();
    if f.take(MAX_LOG_BYTES).read_to_end(&mut buf).is_err() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&buf);
    let text = if skip > 0 {
        text.split_once('\n').map_or("", |(_, rest)| rest)
    } else {
        &text
    };
    // The log is text anyone with a shell can append to, so nothing printed is taken from it as
    // text: `ts` is rebuilt from `epoch`, and a line dated past now (with an hour of clock skew)
    // is dropped, so it cannot stand as the latest of anything.
    let horizon = tokens::epoch_now().saturating_add(3600);
    text.lines()
        .filter_map(|l| serde_json::from_str::<Line>(l).ok())
        .filter(|l| l.epoch <= horizon)
        .map(|mut l| {
            l.ts = tokens::epoch_to_iso(l.epoch);
            l
        })
        .collect()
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

    /// A synthesis file inside a nested workfolder is that workfolder's, not this one's.
    #[test]
    fn latest_synthesis_stops_at_a_nested_workfolder() {
        let root = std::env::temp_dir().join(format!("loci_hook_synth_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let kit = root.join("rooms/work/kit");
        std::fs::create_dir_all(kit.join("synthesis")).unwrap();
        std::fs::write(root.join("WORKFOLDER.md"), "# w\n").unwrap();
        std::fs::write(root.join("rooms/work/CLAUDE.md"), "# work\n").unwrap();
        std::fs::write(kit.join("WORKFOLDER.md"), "# kit\n").unwrap();
        std::fs::create_dir_all(kit.join("rooms/a")).unwrap();
        std::fs::write(kit.join("rooms/a/CLAUDE.md"), "# a\n").unwrap();
        std::fs::write(kit.join("synthesis/s.md"), "s\n").unwrap();
        let wf = crate::palace::validate(&root).unwrap();
        let nested = latest_synthesis(&wf);
        std::fs::create_dir_all(root.join("synthesis")).unwrap();
        std::fs::write(root.join("synthesis/s.md"), "s\n").unwrap();
        let own = latest_synthesis(&wf);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(nested, 0);
        assert!(own > 0);

        // Legacy layout: the synthesis file inside `_palace` (which holds PALACE.md and a room) is
        // the workfolder's own.
        let legacy = std::env::temp_dir().join(format!("loci_hook_synth_l_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&legacy);
        std::fs::create_dir_all(legacy.join("_palace/work")).unwrap();
        std::fs::create_dir_all(legacy.join("_palace/synthesis")).unwrap();
        std::fs::write(legacy.join("CLAUDE.md"), "# w\n").unwrap();
        std::fs::write(legacy.join("_palace/PALACE.md"), "# p\n").unwrap();
        std::fs::write(legacy.join("_palace/work/CLAUDE.md"), "# work\n").unwrap();
        std::fs::write(legacy.join("_palace/synthesis/s.md"), "s\n").unwrap();
        let wf = crate::palace::validate(&legacy).unwrap();
        let found = latest_synthesis(&wf);
        let _ = std::fs::remove_dir_all(&legacy);
        assert!(found > 0);
    }

    fn l(epoch: u64, event: Event, session: &str, bytes: u64) -> Line {
        Line {
            ts: tokens::epoch_to_iso(epoch),
            epoch,
            event,
            session: Some(session.to_string()),
            workfolder: "/wf".to_string(),
            detail: None,
            transcript_bytes: Some(bytes),
            review: None,
            review_spoken: false,
            synthesis_spoken: None,
            unclosed_spoken: None,
            decisions_spoken: None,
            gate: None,
            gate_path: None,
        }
    }

    #[test]
    fn the_review_line_speaks_on_change_and_again_after_a_week() {
        let me = l(10 * 86_400, Event::Start, "me", 0);
        assert!(should_speak(&[], &me, "aa"), "never said: speak");
        let mut said = l(10 * 86_400 - 3600, Event::Start, "x", 0);
        said.review = Some("aa".into());
        said.review_spoken = true;
        assert!(!should_speak(&[said.clone()], &me, "aa"), "said an hour ago: quiet");
        assert!(should_speak(&[said.clone()], &me, "bb"), "a different set: speak");
        said.epoch = 2 * 86_400;
        assert!(should_speak(&[said], &me, "aa"), "said over a week ago: speak again");
    }

    #[test]
    fn an_open_session_elsewhere_is_named_and_an_ended_one_is_not() {
        let me = l(100_000, Event::Start, "me", 0);
        let a = l(99_000, Event::Start, "a", 0);
        let b = l(98_000, Event::Start, "b", 0);
        let b_end = l(98_500, Event::End, "b", 0);
        let old = l(1_000, Event::Start, "old", 0);
        let here = vec![&a, &b, &b_end, &old];
        assert_eq!(open_elsewhere(&here, &here, &me).and_then(|o| o.session.clone()), Some("a".into()));
        let here = vec![&b, &b_end, &old];
        assert!(open_elsewhere(&here, &here, &me).is_none(), "ended or out-of-window starts are not open");
        let mine = l(99_500, Event::Start, "me", 0);
        assert!(open_elsewhere(&[&mine], &[&mine], &me).is_none(), "a resume of this session is not another one");
        // Ended in another workfolder: the end is in the log, not here.
        let all = vec![&a, &b, &b_end];
        let here = vec![&a, &b];
        let a_end = l(99_100, Event::End, "a", 0);
        let mut all_a = all.clone();
        all_a.push(&a_end);
        assert_eq!(open_elsewhere(&all, &here, &me).and_then(|o| o.session.clone()), Some("a".into()));
        assert!(open_elsewhere(&all_a, &here, &me).is_none(), "a ended elsewhere");
    }

    #[test]
    fn values_that_reach_the_log_hold_to_their_charset() {
        assert!(valid_session("0b7c-4f_9A"));
        assert!(!valid_session("a b") && !valid_session("") && !valid_session(&"x".repeat(65)));
        for ok in ["auto", "prompt_input_exit", "resume"] {
            assert!(valid_word(ok));
        }
        for bad in ["Auto", "rm -rf", "\u{1b}[2J", ""] {
            assert!(!valid_word(bad));
        }
    }

    #[test]
    fn decisions_are_read_from_their_section() {
        for (text, want, why) in [
            (
                "## Last 3 decisions\n\n1. **[Decision]:** [why]\n\n---\n\n## Next\n- x\n",
                false,
                "placeholder only",
            ),
            ("## Next\n\n- real\n", false, "no section"),
            (
                "## Decisions\n\n---\n\n## Next\n- real\n",
                false,
                "empty section",
            ),
            ("## Decisions\n\nNone.\n", true, "None. is recorded"),
            (
                "## Decisions\n### This week\n- kept ask\n",
                true,
                "a sub-heading stays inside",
            ),
            ("# Decisions\n- not a section\n", false, "only a ## heading"),
            (
                "```\n## Decisions\n- x\n```\n",
                false,
                "a fenced heading does not count",
            ),
            (
                "##Decisions\n- x\n",
                false,
                "not a heading without the space",
            ),
            (
                "## Decisions\n1. **[Decision]:** x\n2. Kept ask.\n",
                true,
                "one real entry is enough",
            ),
            (
                "```\n~~~\n```\n## Decisions\n- a\n",
                true,
                "a fence closes only on its own marker",
            ),
            ("## Decision log\n- a\n", true, "the singular counts"),
            ("##\tDecisions\n- a\n", true, "a tab after the hashes"),
            (
                "\u{feff}## Decisions\n- a\n",
                true,
                "a BOM on the first line",
            ),
            (
                "## Notes\n### Decisions\n- a\n",
                true,
                "a deeper decisions heading",
            ),
            (
                "## Decisions\n### Detail\n#### More\n## Next\n- x\n",
                false,
                "the section ends at its level",
            ),
        ] {
            assert_eq!(records_decisions(text), want, "{why}");
        }
    }

    #[test]
    fn compact_instructions_fit_the_cap_and_ask_for_the_section() {
        assert!(STAGE_INSTRUCTIONS.len() < 2_000);
        assert!(STAGE_INSTRUCTIONS.contains("\"For the workfolder\""));
        assert!(!STAGE_INSTRUCTIONS.contains('\u{2014}'));
    }

    #[test]
    fn the_stage_line_names_the_day_and_the_session() {
        let m = stage_nudge("2026-12-18", Some("abc"));
        assert!(m.contains("`.staged/2026-12-18.md`"));
        assert!(m.contains("## Staged 2026-12-18 from session abc"));
        assert!(!stage_nudge("2026-12-18", None).contains("from session"));
    }

    #[test]
    fn compact_says_which_kind() {
        assert!(compact_nudge(Some("auto")).starts_with("Auto-compaction"));
        assert!(compact_nudge(Some("manual")).starts_with("Compaction"));
    }
}
