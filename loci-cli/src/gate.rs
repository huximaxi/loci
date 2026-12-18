//! `loci hook gate`: ask before a file tool changes what other sessions trust (experimental).
//!
//! An agent host calls this before its file tools write (Claude Code: a PreToolUse hook on
//! `Write`, `Edit` and `MultiEdit`). When the write would land on a gated kind it answers
//! "ask", so the person approves or refuses in the host's own prompt. The gated kinds are the
//! acts the monitor skill names, detectable from the path and the file alone:
//!
//! - the entry file (a root marker: `WORKFOLDER.md`, `PALACE.md`, `CLAUDE.md`, `AGENTS.md`);
//! - the local map (`LOCAL_MAP.md` at the root);
//! - an anchor (`type: anchor` frontmatter, before or after the write);
//! - a ◆ crystal added, promoted, changed or removed;
//! - a crystal raised from ◇ to ◈;
//! - a file the workfolder lists under `gated:` in a root marker's frontmatter (see `gated`);
//! - an `author:` key on a crystal added, changed or removed: whose a line is stays the
//!   person's to say (`author` is reserved in format 2; the gate reads it, nothing else does).
//!
//! It only ever adds "ask". It never answers "allow", so it cannot loosen the host's own
//! decision, and anything it cannot judge (a payload it cannot parse, a tool it does not know)
//! gets no answer at all: the host's default stands. It covers the file tools, not the shell:
//! an `rm` or `mv` through Bash does not pass here.
//!
//! Each "ask" appends one line to the lifecycle log: the kind and the path inside the
//! workfolder. Never the content, which is read in memory only.

use crate::{check, format2, gated, hook, palace, tokens, Error, Outcome};
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{IsTerminal, Read};
use std::path::{Component, Path, PathBuf};

/// A host payload larger than this is not parsed; see [`run`] for what happens then.
const MAX_GATE_PAYLOAD: u64 = 16 * 1024 * 1024;

#[derive(Deserialize, Default)]
struct GateInput {
    session_id: Option<String>,
    cwd: Option<PathBuf>,
    tool_name: Option<String>,
    tool_input: Option<serde_json::Value>,
}

/// One gated act: the kind (a log word) and the sentence the person reads.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Ask {
    pub kind: &'static str,
    pub why: String,
}

/// What a file tool is about to do to one file.
struct Act {
    path: PathBuf,
    change: Change,
}

enum Change {
    /// The whole new content.
    Write(String),
    /// Replacements in order: (old, new, all).
    Edits(Vec<(String, String, bool)>),
}

pub fn run(args: hook::Args) -> Result<Outcome, Error> {
    let raw = read_raw();
    let input: Option<GateInput> = raw.as_ref().ok().and_then(|b| serde_json::from_slice(b).ok());
    let session = input
        .as_ref()
        .and_then(|i| i.session_id.clone())
        .filter(|s| hook::valid_session(s));

    let act = input.as_ref().and_then(parse_act);
    let Some(act) = act else {
        // Not a file write this gate reads (another tool, or a payload it could not parse). A
        // payload over the cap inside a workfolder is asked about: a size must not be a way past.
        match raw {
            Err(Oversize(head)) => {
                // The target is where the write lands, wherever the host runs: read its path from
                // the part that was read, and judge the folder from the process only without one.
                // The path first, then the host's working folder (sent before the tool input),
                // then this process's own.
                // Every `file_path` key is tried, so an earlier decoy value cannot hide the real one.
                let cwd = strings_in(&head, "cwd").into_iter().next();
                let root = strings_in(&head, "file_path")
                    .into_iter()
                    .filter_map(|p| lexical(&p, cwd.as_deref()))
                    .find_map(|p| workfolder_of(&p, args.workfolder.as_deref()))
                    .or_else(|| cwd.as_ref().and_then(|c| workfolder_of(&c.join("x"), args.workfolder.as_deref())))
                    .or_else(|| palace::detect(args.workfolder.clone()).ok().flatten().map(|w| w.root));
                if let Some(root) = root {
                    let ask = Ask {
                        kind: "oversize",
                        why: "this tool call is too large for the loci gate to read".to_string(),
                    };
                    record(&args, &root, session, Some(&ask), None);
                    emit(args.host, &ask);
                }
            }
            // An empty stdin is a person at a terminal, not a host: nothing to record.
            Ok(b) if input.is_none() && !b.is_empty() => {
                if let Ok(Some(wf)) = palace::detect(args.workfolder.clone()) {
                    record(&args, &wf.root, session, None, None);
                }
            }
            Ok(_) => {}
        }
        return Ok(Outcome::Clean);
    };

    let cwd = input.as_ref().and_then(|i| i.cwd.clone());
    let Some(found) = judge(&act, cwd.as_deref(), args.workfolder.as_deref()) else {
        return Ok(Outcome::Clean);
    };
    let (root, rel, ask) = found;
    record(&args, &root, session, Some(&ask), Some(&rel));
    emit(args.host, &ask);
    Ok(Outcome::Clean)
}

/// A payload past the cap, with the part that was read.
pub(crate) struct Oversize(pub(crate) Vec<u8>);

pub(crate) fn read_raw() -> Result<Vec<u8>, Oversize> {
    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        return Ok(Vec::new());
    }
    let mut buf = Vec::new();
    let _ = stdin.lock().take(MAX_GATE_PAYLOAD + 1).read_to_end(&mut buf);
    if buf.len() as u64 > MAX_GATE_PAYLOAD {
        let _ = std::io::copy(&mut stdin.lock(), &mut std::io::sink());
        return Err(Oversize(buf));
    }
    Ok(buf)
}

/// Every string under `key` in a payload too large to parse whole: each place the quoted key is
/// followed by `:` and a string. A match that is not a key (text inside a value) is skipped.
pub(crate) fn strings_in(head: &[u8], key: &str) -> Vec<PathBuf> {
    let key = format!("\"{key}\"");
    let key = key.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = head[from..].windows(key.len()).position(|w| w == key) {
        let at = from + i + key.len();
        from = at;
        let rest = &head[at..];
        let Some(colon) = rest.iter().position(|b| !b.is_ascii_whitespace()) else {
            break;
        };
        if rest[colon] != b':' {
            continue;
        }
        let mut it = serde_json::Deserializer::from_slice(&rest[colon + 1..]).into_iter::<String>();
        if let Some(Ok(s)) = it.next() {
            out.push(PathBuf::from(s));
        }
    }
    out
}

fn parse_act(i: &GateInput) -> Option<Act> {
    let tool = i.tool_name.as_deref()?;
    let ti = i.tool_input.as_ref()?;
    let path = PathBuf::from(ti.get("file_path")?.as_str()?);
    let s = |v: &serde_json::Value, k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
    let b = |v: &serde_json::Value, k: &str| v.get(k).and_then(|x| x.as_bool()).unwrap_or(false);
    let change = match tool {
        "Write" => Change::Write(s(ti, "content")?),
        "Edit" => Change::Edits(vec![(s(ti, "old_string")?, s(ti, "new_string")?, b(ti, "replace_all"))]),
        "MultiEdit" => {
            let mut edits = Vec::new();
            for e in ti.get("edits")?.as_array()? {
                edits.push((s(e, "old_string")?, s(e, "new_string")?, b(e, "replace_all")));
            }
            Change::Edits(edits)
        }
        _ => return None,
    };
    Some(Act { path, change })
}

/// The workfolder root, the path inside it, and the ask, for the first way of reading the
/// target that lands on a gated kind. The target is read three ways: as written (with `.` and
/// `..` resolved), and with every link resolved from the raw name and from the resolved one, so
/// a link to the entry file is the entry file.
fn judge(act: &Act, cwd: Option<&Path>, root_override: Option<&Path>) -> Option<(PathBuf, String, Ask)> {
    let written = lexical(&act.path, cwd)?;
    let mut targets = vec![written.clone()];
    // With links resolved, from the name as written (the kernel's way: a link before `..` is
    // followed first) and from the name with `..` already resolved.
    for real in [joined(&act.path, cwd).and_then(|p| std::fs::canonicalize(p).ok()), resolved(&written)]
        .into_iter()
        .flatten()
    {
        if !targets.contains(&real) {
            targets.push(real);
        }
    }
    // loci's own reader: a regular file only (a FIFO is never opened), a leading BOM dropped.
    let read = format2::read_capped(&written, format2::CONTAINER_CAP);
    let cut = read.as_ref().is_some_and(|(_, cut)| *cut);
    let before = read.map(|(text, _)| text);
    let (after, missed) = apply(&act.change, before.as_deref());
    // A file with a second name may be a room file under it: read its glyph lines too.
    let linked = link_count(&written) > 1;
    let after = after.strip_prefix('\u{feff}').unwrap_or(&after).to_string();
    let mut budget = gated::Budget::for_gate();
    for t in &targets {
        let Some(root) = workfolder_of(t, root_override) else {
            continue;
        };
        let Ok(rel) = t.strip_prefix(&root) else {
            continue;
        };
        let shown = format2::rel(&root, t);
        let ask = if same_file_as_marker(t, &root) {
            Some(Ask {
                kind: "entry",
                why: format!("this edits the workfolder's entry file through another name ({shown})"),
            })
        } else if cut && can_hold_memory(rel, before.as_deref()) {
            Some(Ask {
                kind: "oversize",
                why: format!("this file is too large for the loci gate to read whole ({shown})"),
            })
        } else if missed && can_hold_memory(rel, before.as_deref()) {
            Some(Ask {
                kind: "unmatched",
                why: format!(
                    "the gate could not find the text this edit replaces, so it cannot tell what \
                     the edit changes ({shown})"
                ),
            })
        } else {
            classify(rel, before.as_deref(), &after, linked)
                .or_else(|| listed(t, &root, root_override, &shown, linked, &mut budget))
        };
        if let Some(ask) = ask {
            return Some((root, shown, ask));
        }
    }
    None
}

/// A file a workfolder names under `gated:` in a root marker. Every enclosing workfolder's list
/// counts, each read from its own root: a list only ever adds an ask, so a nested workfolder
/// cannot quiet the one around it. A pattern it cannot read is left out (and `loci check`
/// reports it as `gated.pattern`). Lists too costly to read within `budget` are asked about,
/// and so is a file with a second name (`linked`) where any list names files: the other name
/// may be a listed one.
fn listed(t: &Path, root: &Path, root_override: Option<&Path>, shown: &str, linked: bool, budget: &mut gated::Budget) -> Option<Ask> {
    let mut d = root.to_path_buf();
    let mut any = false;
    loop {
        if let Ok(rel) = t.strip_prefix(&d) {
            if palace::validate(&d).is_some() {
                let found = gated::listed_in(&d, rel, budget).map(|(has, m)| {
                    any |= has;
                    m
                });
                match found {
                    Ok(Some(raw)) => {
                        // Shown from the workfolder whose list names it.
                        let from = format2::rel(&d, t);
                        return Some(Ask {
                            kind: "gated",
                            why: format!("this edits a file a workfolder lists under `gated:` ({from}, by `{raw}`)"),
                        });
                    }
                    Ok(None) => {}
                    Err(gated::Spent) => {
                        return Some(Ask {
                            kind: "gated",
                            why: format!("the `gated:` lists around this file are too long for the gate to read ({shown})"),
                        })
                    }
                }
            }
        }
        // With a root given, that workfolder's list is the only one read.
        if root_override.is_some() || !d.pop() {
            break;
        }
    }
    (linked && any).then(|| Ask {
        kind: "gated",
        why: format!("this file has a second name, which may be one the workfolder lists under `gated:` ({shown})"),
    })
}

fn link_count(p: &Path) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(p).map_or(0, |m| m.nlink())
    }
    #[cfg(not(unix))]
    {
        let _ = p;
        0
    }
}

/// Whether the file is one of the root markers under another name (a hard link).
fn same_file_as_marker(t: &Path, root: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let Ok(m) = std::fs::metadata(t) else {
            return false;
        };
        palace::MARKERS.iter().any(|name| {
            let marker = root.join(name);
            marker != t
                && std::fs::metadata(&marker).is_ok_and(|k| k.dev() == m.dev() && k.ino() == m.ino())
        })
    }
    #[cfg(not(unix))]
    {
        let _ = (t, root);
        false
    }
}

/// A file a missed edit could hide a change in: any `.md` (crystals, anchors) or an anchor.
fn can_hold_memory(rel: &Path, before: Option<&str>) -> bool {
    rel.extension().is_some_and(|e| e.eq_ignore_ascii_case("md"))
        || before.is_some_and(|b| check::anchor_body(b).is_some())
}

/// The gated kind of a write to `rel` (a path inside the workfolder), if any. `before` is the
/// file as it stands (`None` when it does not exist or cannot be read), `after` what the write
/// leaves. Names are compared without case: on a case-insensitive volume `claude.md` is the
/// entry file.
pub(crate) fn classify(rel: &Path, before: Option<&str>, after: &str, linked: bool) -> Option<Ask> {
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();
    let name = parts.last()?.clone();
    let at_root = parts.len() == 1;
    let shown = parts.join("/");
    if at_root && palace::MARKERS.iter().any(|m| m.eq_ignore_ascii_case(&name)) {
        return Some(Ask {
            kind: "entry",
            why: format!("this edits the workfolder's entry file ({shown})"),
        });
    }
    // Below the root, a file named exactly `WORKFOLDER.md` or `PALACE.md` makes its folder a
    // workfolder of its own (`palace::holds_root_only_marker` reads exact names), so writing one
    // carves a folder out of this one. Exact bytes only: a note called `Palace.md` stays a note.
    if !at_root && palace::ROOT_ONLY_MARKERS.contains(&name.as_str()) {
        return Some(Ask {
            kind: "entry",
            why: format!(
                "this writes a workfolder marker below the root, which makes its folder a \
                 workfolder of its own ({shown})"
            ),
        });
    }
    if at_root && name.eq_ignore_ascii_case("LOCAL_MAP.md") {
        return Some(Ask {
            kind: "local-map",
            why: format!("this edits the local map ({shown})"),
        });
    }
    if before.is_some_and(|b| check::anchor_body(b).is_some()) || check::anchor_body(after).is_some() {
        return Some(Ask {
            kind: "anchor",
            why: format!("this edits an anchor ({shown})"),
        });
    }
    tier_change(&name, &shown, before.unwrap_or(""), after, linked)
        .or_else(|| author_change(&name, &shown, before.unwrap_or(""), after, linked))
}

/// An `author:` key added, changed or removed on a crystal, read by the same format-2 readers as
/// the tiers (glyph lines in containers, struck lines and fences included; file crystals by their
/// frontmatter), so the gate and `loci crystals` agree on what is a crystal and what is its key.
/// Compared as a multiset of values, so moving a crystal with its author unchanged is not asked.
fn author_change(name: &str, shown: &str, before: &str, after: &str, linked: bool) -> Option<Ask> {
    let authors = |text: &str| -> Vec<String> {
        let mut v: Vec<String> = read_crystals(name, shown, text, linked)
            .into_iter()
            .filter_map(|c| c.author)
            .collect();
        v.sort();
        v
    };
    (authors(before) != authors(after)).then(|| Ask {
        kind: "author",
        why: format!("this sets, changes or removes who a crystal is attributed to ({shown})"),
    })
}

/// The crystals a `.md` holds as `loci crystals` reads them: glyph lines when it is a container (a
/// root marker, a room file, or a hard-linked `.md`), and a file crystal in any `.md`.
fn read_crystals(name: &str, shown: &str, text: &str, linked: bool) -> Vec<format2::Crystal> {
    if !name.to_lowercase().ends_with(".md") {
        return Vec::new();
    }
    let container = linked
        || palace::MARKERS
            .iter()
            .chain(palace::ROOM_FILES.iter())
            .any(|m| m.eq_ignore_ascii_case(name));
    let mut out = Vec::new();
    if container {
        out.extend(format2::read_lines(text, shown).0);
    }
    out.extend(format2::read_file_crystal(text, shown));
    out
}

/// A ◆ crystal changed, removed, added or promoted, or a crystal raised from ◇ to ◈. Glyph
/// lines are read in the files that hold them (a root marker or a room file); a file crystal in
/// any `.md`. The same readers `loci` uses everywhere, so the gate and `loci crystals` agree.
fn tier_change(name: &str, shown: &str, before: &str, after: &str, linked: bool) -> Option<Ask> {
    if !name.to_lowercase().ends_with(".md") {
        return None;
    }
    let was = read_crystals(name, shown, before, linked);
    let now = read_crystals(name, shown, after, linked);

    let confirmed = |cs: &[format2::Crystal]| -> HashMap<String, usize> {
        let mut m = HashMap::new();
        for c in cs.iter().filter(|c| c.tier == format2::Tier::Confirmed) {
            *m.entry(signature(c)).or_insert(0) += 1;
        }
        m
    };
    let (cw, cn) = (confirmed(&was), confirmed(&now));
    let short = |m: &HashMap<String, usize>, o: &HashMap<String, usize>| {
        m.iter().any(|(k, n)| o.get(k).copied().unwrap_or(0) < *n)
    };
    if short(&cw, &cn) {
        return Some(Ask {
            kind: "confirmed",
            why: format!("this changes or removes a ◆ crystal ({shown})"),
        });
    }
    if short(&cn, &cw) {
        return Some(Ask {
            kind: "confirmed",
            why: format!("this adds or promotes a ◆ crystal ({shown})"),
        });
    }

    let mut highest: HashMap<String, u8> = HashMap::new();
    for c in &was {
        let r = rank(c.tier);
        highest.entry(key(c)).and_modify(|h| *h = (*h).max(r)).or_insert(r);
    }
    let raised = now
        .iter()
        .any(|c| highest.get(&key(c)).is_some_and(|h| rank(c.tier) > *h));
    // A raise under a new name reads as a ◇ gone and a ◈ come: ask for that pair too.
    let of = |cs: &[format2::Crystal], tier| -> HashMap<String, usize> {
        let mut m = HashMap::new();
        for c in cs.iter().filter(|c| c.tier == tier) {
            *m.entry(signature(c)).or_insert(0) += 1;
        }
        m
    };
    let swapped = short(&of(&was, format2::Tier::Exploratory), &of(&now, format2::Tier::Exploratory))
        && short(&of(&now, format2::Tier::Contextual), &of(&was, format2::Tier::Contextual));
    (raised || swapped).then(|| Ask {
        kind: "promotion",
        why: format!("this raises a crystal's tier ({shown})"),
    })
}

fn rank(t: format2::Tier) -> u8 {
    match t {
        format2::Tier::Exploratory => 0,
        format2::Tier::Contextual => 1,
        format2::Tier::Confirmed => 2,
    }
}

/// Which crystal this is, across an edit: its name, or its fact when it has none.
fn key(c: &format2::Crystal) -> String {
    c.name.as_deref().unwrap_or(&c.fact).trim().to_lowercase()
}

/// Everything that makes a crystal what it is, without where it sits in the file.
fn signature(c: &format2::Crystal) -> String {
    format!(
        "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{:?}|{:?}",
        c.name,
        c.fact,
        c.tier,
        c.valid_until,
        c.occurred,
        c.mentioned,
        c.superseded_by,
        c.subtype,
        c.retired,
        c.pinned,
        c.pinned_until,
        c.room,
    )
}

/// The file after the change, and whether an edit's text was not found. An edit applies as the host would: the first match, or every
/// match with `replace_all`. Against a file that could not be read, the new text alone stands in
/// for the result, so what the edit adds is still judged.
fn apply(change: &Change, before: Option<&str>) -> (String, bool) {
    match change {
        Change::Write(s) => (s.clone(), false),
        Change::Edits(edits) => match before {
            Some(text) => {
                let mut t = text.to_string();
                let mut missed = false;
                for (old, new, all) in edits {
                    if old.is_empty() || !t.contains(old.as_str()) {
                        // The host may match looser than bytes (line endings, quotes): when a
                        // looser match would land, what it replaces is unknown, so the caller is
                        // told. With no match at all the host refuses the edit; nothing changes.
                        missed |= !old.is_empty() && loose(&t).contains(&loose(old));
                        continue;
                    }
                    t = if *all { t.replace(old, new) } else { t.replacen(old, new, 1) };
                }
                (t, missed)
            }
            None => (edits.iter().map(|(_, n, _)| n.as_str()).collect::<Vec<_>>().join("\n"), false),
        },
    }
}

/// Text with line endings and typographic quotes folded, as a host's loose match might.
fn loose(s: &str) -> String {
    s.replace("\r\n", "\n")
        .replace(['\u{2018}', '\u{2019}'], "'")
        .replace(['\u{201c}', '\u{201d}'], "\"")
}

/// `p` made absolute against the host's working folder, a leading `~` read as the home folder.
fn joined(p: &Path, cwd: Option<&Path>) -> Option<PathBuf> {
    if let Ok(rest) = p.strip_prefix("~") {
        return Some(dirs::home_dir()?.join(rest));
    }
    if p.is_absolute() {
        return Some(p.to_path_buf());
    }
    Some(
        cwd.map(Path::to_path_buf)
            .or_else(|| std::env::current_dir().ok())?
            .join(p),
    )
}

/// [`joined`], with `.` and `..` resolved by name.
pub(crate) fn lexical(p: &Path, cwd: Option<&Path>) -> Option<PathBuf> {
    let base = joined(p, cwd)?;
    let mut out = PathBuf::new();
    for c in base.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    Some(out)
}

/// `p` with every link resolved: the file itself when it exists, else its nearest existing
/// folder with the rest appended.
fn resolved(p: &Path) -> Option<PathBuf> {
    if let Ok(r) = std::fs::canonicalize(p) {
        return Some(r);
    }
    let mut head = p.to_path_buf();
    let mut tail = Vec::new();
    loop {
        tail.push(head.file_name()?.to_os_string());
        head.pop();
        if let Ok(r) = std::fs::canonicalize(&head) {
            let mut out = r;
            for t in tail.iter().rev() {
                out.push(t);
            }
            return Some(out);
        }
    }
}

/// The nearest workfolder holding `p`, or the given one when `p` is inside it.
pub(crate) fn workfolder_of(p: &Path, root_override: Option<&Path>) -> Option<PathBuf> {
    if let Some(r) = root_override {
        let r = palace::validate(r)?.root;
        for candidate in [Some(r.clone()), std::fs::canonicalize(&r).ok()].into_iter().flatten() {
            if p.starts_with(&candidate) {
                return Some(candidate);
            }
        }
        return None;
    }
    let mut d = p.parent()?.to_path_buf();
    loop {
        if let Some(wf) = palace::validate(&d) {
            return Some(wf.root);
        }
        if !d.pop() {
            return None;
        }
    }
}

/// One log line for an ask (`ask` set) or a payload the gate could not read (`ask` unset). A log
/// that cannot be written does not stop the ask: the person's prompt matters more than the line.
fn record(args: &hook::Args, root: &Path, session: Option<String>, ask: Option<&Ask>, rel: Option<&str>) {
    let path = match args.log.clone() {
        Some(p) => p,
        None => match hook::default_log_path() {
            Ok(p) => p,
            Err(_) => return,
        },
    };
    let now = tokens::epoch_now();
    let line = hook::gate_line(
        now,
        session,
        root.display().to_string(),
        ask.map_or("error", |a| a.kind),
        rel.map(str::to_string),
    );
    let _ = hook::append(&path, &line);
}

/// `s` with every control character written as its escape (`\n`, `\u{1b}`), the rest as is.
fn printable(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { c.escape_debug().to_string() } else { c.to_string() })
        .collect()
}

fn emit(host: hook::Host, ask: &Ask) {
    use std::io::Write;
    // The path in the reason is the agent's choice: escape control characters (line breaks,
    // terminal escapes) so it cannot write its own lines into the prompt meant to check it.
    let reason = format!(
        "loci: {}. Gated acts in this workfolder wait for your yes.",
        printable(&ask.why)
    );
    let mut out = std::io::stdout().lock();
    let _ = match host {
        hook::Host::Text => writeln!(out, "ask: {reason}"),
        hook::Host::ClaudeCode => {
            let v = serde_json::json!({
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "ask",
                    "permissionDecisionReason": reason,
                }
            });
            writeln!(out, "{v}")
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(rel: &str, before: Option<&str>, after: &str) -> Option<&'static str> {
        classify(Path::new(rel), before, after, false).map(|a| a.kind)
    }

    #[test]
    fn entry_file_at_the_root_any_case() {
        assert_eq!(kind("CLAUDE.md", Some("x"), "y"), Some("entry"));
        assert_eq!(kind("claude.md", Some("x"), "y"), Some("entry"));
        assert_eq!(kind("AGENTS.md", None, "y"), Some("entry"));
        // A room's CLAUDE.md is not the entry file; only its crystals are judged.
        assert_eq!(kind("rooms/work/CLAUDE.md", Some("x"), "y"), None);
    }

    #[test]
    fn a_root_only_marker_below_the_root_is_asked_by_exact_name() {
        assert_eq!(kind("a/WORKFOLDER.md", None, "# a\n"), Some("entry"));
        assert_eq!(kind("rooms/work/PALACE.md", Some("x"), "y"), Some("entry"));
        assert_eq!(kind("rooms/work/palace.md", None, "y"), None);
        assert_eq!(kind("rooms/work/Workfolder.md", None, "y"), None);
        // CLAUDE.md and AGENTS.md are room files too: below the root only their crystals count.
        assert_eq!(kind("rooms/work/AGENTS.md", None, "y"), None);
    }

    #[test]
    fn local_map_only_at_the_root() {
        assert_eq!(kind("LOCAL_MAP.md", Some("x"), "y"), Some("local-map"));
        assert_eq!(kind("notes/LOCAL_MAP.md", Some("x"), "y"), None);
    }

    #[test]
    fn anchor_before_or_after() {
        let a = "---\ntype: anchor\n---\nbody\n";
        assert_eq!(kind("notes/state.md", Some(a), "plain"), Some("anchor"));
        assert_eq!(kind("notes/new.md", None, a), Some("anchor"));
        assert_eq!(kind("notes/plain.md", Some("one"), "two"), None);
    }

    #[test]
    fn confirmed_crystal_lines() {
        let f = "rooms/work/CLAUDE.md";
        let base = "# Work\n\n◇ Lead: maybe Ada\n";
        // Adding a ◇ is not gated.
        assert_eq!(kind(f, Some(base), &format!("{base}◇ Next: Bo\n")), None);
        // Adding a ◆ is.
        assert_eq!(kind(f, Some(base), &format!("{base}◆ Owner: Ada\n")), Some("confirmed"));
        // Promoting ◇ to ◆.
        assert_eq!(kind(f, Some(base), "# Work\n\n◆ Lead: maybe Ada\n"), Some("confirmed"));
        // Promoting ◇ to ◈.
        assert_eq!(kind(f, Some(base), "# Work\n\n◈ Lead: maybe Ada\n"), Some("promotion"));
        // Changing or removing a ◆.
        let firm = "◆ Owner: Ada\n";
        assert_eq!(kind(f, Some(firm), "◆ Owner: Bo\n"), Some("confirmed"));
        assert_eq!(kind(f, Some(firm), ""), Some("confirmed"));
        // Moving a ◆ within the file, unchanged, is not.
        assert_eq!(kind(f, Some("◆ Owner: Ada\n◇ x: y\n"), "◇ x: y\n◆ Owner: Ada\n"), None);
        // A ◆ in a fence is an example, not a crystal.
        assert_eq!(kind(f, Some(base), &format!("{base}```\n◆ Example: x\n```\n")), None);
    }

    #[test]
    fn an_author_key_is_asked_when_it_appears_changes_or_goes() {
        let f = "rooms/work/CLAUDE.md";
        let base = "# Work\n\n◇ Lead: maybe Ada\n";
        let mine = "# Work\n\n◇ Lead: maybe Ada\nauthor: Ada\n";
        assert_eq!(kind(f, Some(base), mine), Some("author"));
        assert_eq!(kind(f, Some(mine), "# Work\n\n◇ Lead: maybe Ada\nauthor: Bo\n"), Some("author"));
        assert_eq!(kind(f, Some(mine), base), Some("author"));
        // The fact changing under an unchanged author is not this rule's business.
        assert_eq!(kind(f, Some(mine), "# Work\n\n◇ Lead: Ada\nauthor: Ada\n"), None);
        // Prose, a key after a blank line, and fenced examples are not key positions.
        assert_eq!(kind(f, Some(base), &format!("{base}\nauthor: Ada wrote this\n")), None);
        assert_eq!(kind(f, Some(base), &format!("{base}```\n◇ x: y\nauthor: Z\n```\n")), None);
        // A file crystal's frontmatter counts.
        let fc = "---\ntype: crystal\ntier: ◇\n---\nbody\n";
        assert_eq!(kind("notes/a.md", Some(fc), "---\ntype: crystal\ntier: ◇\nauthor: Ada\n---\nbody\n"), Some("author"));
        // Read as `loci crystals` reads: a struck line's keys, a `~~~` fence, any spelling of a
        // frontmatter key, and only a real file crystal's frontmatter.
        let struck = "~~\u{25c7} Old: x~~\nretired: 2026-01-01\n";
        assert_eq!(kind(f, Some(struck), &format!("{struck}author: Ada\n")), Some("author"));
        let tilde = "~~~\n```\n~~~\n\u{25c7} Real: x\n";
        assert_eq!(kind(f, Some(tilde), &format!("{tilde}author: Ada\n")), Some("author"));
        assert_eq!(kind(f, Some(base), &format!("{base}~~~\n\u{25c7} x: y\nauthor: Z\n~~~\n")), None);
        let up = "---\ntype: crystal\nAuthor: Ada\n---\n# C\nfact\n";
        assert_eq!(kind("notes/c.md", Some(up), &up.replace("Ada", "Bo")), Some("author"));
        let post = "---\ntitle: T\nauthor: A\n---\nbody\n";
        assert_eq!(kind("notes/post.md", Some(post), &post.replace("author: A", "author: B")), None);
        // A ◆ change is still reported as the ◆ change it is.
        assert_eq!(kind(f, Some(base), "# Work\n\n◆ Lead: Ada\nauthor: Ada\n"), Some("confirmed"));
    }

    #[test]
    fn a_raise_under_a_new_name_is_a_promotion() {
        let f = "rooms/work/CLAUDE.md";
        assert_eq!(kind(f, Some("◇ Next: Bo\n"), "◈ Next up: Bo\n"), Some("promotion"));
        // A new ◈ beside an untouched ◇ is not.
        assert_eq!(kind(f, Some("◇ Next: Bo\n"), "◇ Next: Bo\n◈ Other: x\n"), None);
    }

    #[test]
    fn file_path_is_found_in_a_cut_payload() {
        let head = br#"{"tool_name":"Write","tool_input":{"file_path" : "/w/CLAUDE.md","content":"xxxx"#;
        assert_eq!(strings_in(head, "file_path"), vec![PathBuf::from("/w/CLAUDE.md")]);
        assert!(strings_in(b"{\"content\":\"x", "file_path").is_empty());
        // A decoy inside a value, then a nested decoy key, then the real one: all keys are found.
        let head = br#"{"content":"a \"file_path","x":{"file_path":"/tmp/no.md"},"file_path":"/w/AGENTS.md","c":"xx"#;
        assert_eq!(
            strings_in(head, "file_path"),
            vec![PathBuf::from("/tmp/no.md"), PathBuf::from("/w/AGENTS.md")]
        );
    }

    #[test]
    fn glyph_lines_count_only_in_container_files() {
        assert_eq!(kind("notes/draft.md", Some(""), "◆ Owner: Ada\n"), None);
    }

    #[test]
    fn file_crystal_tier() {
        let f = "garden/owner.md";
        let low = "---\ntype: crystal\ntier: exploratory\n---\n# Owner\n\nAda.\n";
        let mid = low.replace("exploratory", "contextual");
        let top = low.replace("exploratory", "confirmed");
        assert_eq!(kind(f, Some(low), &mid), Some("promotion"));
        assert_eq!(kind(f, Some(low), &top), Some("confirmed"));
        assert_eq!(kind(f, None, &top), Some("confirmed"));
        assert_eq!(kind(f, Some(&mid), low), None);
    }

    #[test]
    fn edits_apply_like_the_host() {
        let c = Change::Edits(vec![("a".into(), "b".into(), false)]);
        assert_eq!(apply(&c, Some("a a")), ("b a".to_string(), false));
        let c = Change::Edits(vec![("a".into(), "b".into(), true)]);
        assert_eq!(apply(&c, Some("a a")), ("b b".to_string(), false));
        assert_eq!(apply(&c, None), ("b".to_string(), false));
        assert_eq!(apply(&c, Some("x")), ("x".to_string(), false), "no match at all: the host refuses");
        let c = Change::Edits(vec![("it's\nok".into(), "b".into(), false)]);
        assert!(apply(&c, Some("it\u{2019}s\r\nok")).1, "a looser match would land");
    }

    #[test]
    fn lexical_resolves_dots() {
        let p = lexical(Path::new("/w/rooms/../CLAUDE.md"), None).unwrap();
        assert_eq!(p, PathBuf::from("/w/CLAUDE.md"));
        let p = lexical(Path::new("x/./y.md"), Some(Path::new("/w"))).unwrap();
        assert_eq!(p, PathBuf::from("/w/x/y.md"));
    }
}
