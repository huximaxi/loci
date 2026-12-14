//! `gated:` in a root marker's frontmatter: files a workfolder names for `loci hook gate` to ask
//! about, on top of the kinds it always asks about.
//!
//! ```text
//! ---
//! gated:
//!   - people/*.md
//!   - contracts/**
//! ---
//! ```
//!
//! or inline, `gated: [people/*.md, contracts/**]`. Every root marker is read and its patterns
//! are added together. A pattern is a path relative to the workfolder root, `/` between folders:
//! `*` is any run of characters within one folder name, `?` one character, `**` (a whole segment)
//! any number of folders, none included, and a trailing `/` everything under that folder. Names
//! compare without case, as the gate's other kinds do.
//!
//! `gated:` only adds an ask: there is no negation, so it cannot quiet one of the default kinds.
//! A pattern the gate cannot read is left out of the gate and reported by `loci check` as
//! `gated.pattern`. The list is read, never written.

use crate::{format2, palace};
use std::path::{Path, PathBuf};
use unicode_normalization::UnicodeNormalization;

/// Patterns past this many in one workfolder are left out (a `gated.pattern` finding).
pub const MAX_PATTERNS: usize = 256;
/// A pattern longer than this (in characters) is not read.
pub const MAX_PATTERN_LEN: usize = 512;
/// Only this much of each root marker is read for its frontmatter.
pub const FRONTMATTER_CAP: u64 = 64 * 1024;

/// What one gate call may spend on `gated:` lists, across every enclosing workfolder and every
/// way of reading the target. A call that runs out asks: a list too costly to read is never
/// read as "nothing listed", or a pile of lists could run the hook past the host's time limit,
/// and a hook that times out lets the write through.
pub struct Budget {
    patterns: usize,
    bytes: u64,
    cells: u64,
    /// Lists already read in this call, by the workfolder's real path: a target read three ways
    /// (as written, through its links) pays for each list once, so a link does not change the
    /// answer.
    lists: Vec<(PathBuf, Vec<Pattern>)>,
    /// Matches already made in this call: (list's real path, path inside it) to the pattern.
    matched: Vec<((PathBuf, PathBuf), Option<String>)>,
}

impl Budget {
    pub fn for_gate() -> Self {
        Budget {
            patterns: 4 * MAX_PATTERNS,
            bytes: 2 * 1024 * 1024,
            cells: 16_000_000,
            lists: Vec::new(),
            matched: Vec::new(),
        }
    }
    fn unlimited() -> Self {
        Budget {
            patterns: usize::MAX,
            bytes: u64::MAX,
            cells: u64::MAX,
            lists: Vec::new(),
            matched: Vec::new(),
        }
    }
}

/// The budget ran out: the caller asks.
#[derive(Debug, PartialEq, Eq)]
pub struct Spent;

/// One readable pattern: lowercased, NFC, split into segments.
#[derive(Debug, Clone)]
pub struct Pattern {
    /// As written in the marker, for messages.
    pub raw: String,
    segs: Vec<Seg>,
    /// Characters plus segments: the pattern's side of a match's cost.
    weight: u64,
}

#[derive(Debug, Clone, PartialEq)]
enum Seg {
    /// `**`: any number of whole segments.
    Any,
    /// One segment, `*` and `?` inside.
    One(Vec<char>),
}

/// A pattern the gate leaves out: where it is and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub path: PathBuf,
    pub line: usize,
    pub value: String,
    pub why: String,
    /// The frontmatter runs past what is read: the gate asks about every write in the workfolder.
    pub cut: bool,
}

/// Every pattern under `gated:` in the root markers of `root`, and the ones it could not read,
/// for `loci check`.
pub fn read(root: &Path) -> (Vec<Pattern>, Vec<Problem>) {
    read_within(root, &mut Budget::unlimited()).unwrap_or_default()
}

/// The pattern under `gated:` in the workfolder at `root` that `rel` (a path inside it) matches
/// first, if any, as written in the marker. A list and a match are each paid for once per call.
pub fn listed_in(
    root: &Path,
    rel: &Path,
    budget: &mut Budget,
) -> Result<(bool, Option<String>), Spent> {
    let real = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let key = (real.clone(), rel.to_path_buf());
    let patterns = match budget.lists.iter().find(|(r, _)| *r == real) {
        Some((_, p)) => p.clone(),
        None => {
            let (p, _) = read_within(root, budget)?;
            budget.lists.push((real, p.clone()));
            p
        }
    };
    if let Some((_, m)) = budget.matched.iter().find(|(k, _)| *k == key) {
        return Ok((!patterns.is_empty(), m.clone()));
    }
    let m = matching(&patterns, rel, budget)?.map(|p| p.raw.clone());
    budget.matched.push((key, m.clone()));
    Ok((!patterns.is_empty(), m))
}

/// [`read`], spending from `budget`.
pub fn read_within(
    root: &Path,
    budget: &mut Budget,
) -> Result<(Vec<Pattern>, Vec<Problem>), Spent> {
    let mut patterns = Vec::new();
    let mut problems = Vec::new();
    let mut seen: Vec<PathBuf> = Vec::new();
    // Counted across the workfolder's markers, not per marker.
    let mut here = 0;
    for m in palace::MARKERS {
        let path = root.join(m);
        // On a case-insensitive volume two spellings can be one file: read it once.
        let id = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if seen.contains(&id) {
            continue;
        }
        // A marker with no frontmatter has no list: read no further than its first line's start
        // (a BOM and `---`), and spend nothing on it.
        let Some((head, _)) = format2::read_capped(&path, 6) else {
            continue;
        };
        seen.push(id);
        if !head.starts_with("---") {
            continue;
        }
        let Some((text, cut)) = format2::read_capped(&path, FRONTMATTER_CAP) else {
            continue;
        };
        budget.bytes = budget.bytes.checked_sub(text.len() as u64).ok_or(Spent)?;
        let (items, closed) = entries(&text);
        if cut && closed == Some(false) {
            // The list may go on past what was read.
            problems.push(Problem {
                path: path.clone(),
                line: 1,
                value: "---".to_string(),
                why: "frontmatter that runs past 64 KiB: the gate cannot read all of it"
                    .to_string(),
                cut: true,
            });
            if budget.patterns != usize::MAX {
                return Err(Spent);
            }
        }
        for (line, value, read) in items {
            let read = read.and_then(|v| {
                if here >= MAX_PATTERNS {
                    return Err("past the first 256 patterns, the rest are not read");
                }
                parse(&v)
            });
            match read {
                Ok(p) => {
                    here += 1;
                    budget.patterns = budget.patterns.checked_sub(1).ok_or(Spent)?;
                    patterns.push(p)
                }
                Err(why) => problems.push(Problem {
                    path: path.clone(),
                    line,
                    value,
                    why: why.to_string(),
                    cut: false,
                }),
            }
        }
    }
    Ok((patterns, problems))
}

/// The pattern `rel` (a path inside the workfolder) matches first, if any, spending from
/// `budget`: each pattern tried costs its weight times the path's.
pub fn matching<'a>(
    patterns: &'a [Pattern],
    rel: &Path,
    budget: &mut Budget,
) -> Result<Option<&'a Pattern>, Spent> {
    let parts: Vec<Vec<char>> = rel
        .components()
        .map(|c| fold(&c.as_os_str().to_string_lossy()).chars().collect())
        .collect();
    if parts.is_empty() {
        return Ok(None);
    }
    let weight = parts.iter().map(|p| p.len() as u64 + 1).sum::<u64>();
    for p in patterns {
        let cost = p.weight.saturating_mul(weight);
        budget.cells = budget.cells.checked_sub(cost).ok_or(Spent)?;
        if segs_match(&p.segs, &parts) {
            return Ok(Some(p));
        }
    }
    Ok(None)
}

/// One `gated:` entry: its line, its text as written, and the value or why it cannot be read.
type Item = (usize, String, Result<String, &'static str>);

/// The `gated:` entries in a marker's frontmatter (the block between a first line `---` and the
/// next `---`), and whether that block closed: `None` when there is none.
fn entries(text: &str) -> (Vec<Item>, Option<bool>) {
    let mut out = Vec::new();
    let mut lines = text.lines().enumerate();
    if lines.next().map(|(_, l)| l.trim_end()) != Some("---") {
        return (out, None);
    }
    let mut in_list = false;
    for (i, line) in lines {
        let n = i + 1;
        if line.trim_end() == "---" {
            return (out, Some(true));
        }
        let trimmed = line.trim_start();
        let indented = trimmed.len() != line.len();
        if in_list {
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some(item) = trimmed.strip_prefix('-') {
                if item.is_empty() || item.starts_with([' ', '\t']) {
                    out.push((n, item.trim().to_string(), scalar(item)));
                } else {
                    out.push((
                        n,
                        trimmed.to_string(),
                        Err("a list item reads `- pattern`, with a space after the `-`"),
                    ));
                }
                continue;
            }
            if indented {
                out.push((
                    n,
                    trimmed.to_string(),
                    Err("a list item reads `- pattern`, with a space after the `-`"),
                ));
                continue;
            }
            in_list = false;
        }
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        if !k.trim().eq_ignore_ascii_case("gated") {
            continue;
        }
        if indented {
            out.push((
                n,
                trimmed.to_string(),
                Err("an indented `gated:`: start the line with it"),
            ));
            continue;
        }
        let v = v.trim();
        let bare = strip_comment(v).trim();
        if bare.is_empty() {
            in_list = true;
        } else if bare == "~" || bare.eq_ignore_ascii_case("null") {
            // YAML's empty value: no list.
        } else if v.starts_with('[') {
            match inline(v) {
                Ok(items) => out.extend(items.into_iter().map(|(raw, r)| (n, raw, r))),
                Err(why) => out.push((n, v.to_string(), Err(why))),
            }
        } else {
            out.push((n, v.to_string(), scalar(v)));
        }
    }
    (out, Some(false))
}

/// An inline list, `[a, "b", 'c'] # note`: each item as written and read.
#[allow(clippy::type_complexity)]
fn inline(v: &str) -> Result<Vec<(String, Result<String, &'static str>)>, &'static str> {
    let body = &v[1..];
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut end = None;
    for (i, c) in body.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => {
                quote = None;
                cur.push(c);
            }
            (Some(_), c) => cur.push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                cur.push(c);
            }
            (None, ',') => items.push(std::mem::take(&mut cur)),
            (None, ']') => {
                end = Some(i + 1);
                break;
            }
            (None, c) => cur.push(c),
        }
    }
    let end = end.ok_or("an inline list without its closing `]`")?;
    if !strip_comment(&body[end..]).trim().is_empty() {
        return Err("text after the closing `]`");
    }
    items.push(cur);
    // `[]` holds nothing, and `[a, ]` ends in a comma YAML allows.
    if items.last().is_some_and(|s| s.trim().is_empty()) {
        items.pop();
    }
    Ok(items
        .into_iter()
        .map(|s| (s.trim().to_string(), scalar(&s)))
        .collect())
}

/// One list item or inline value: quotes dropped, a trailing comment cut.
fn scalar(s: &str) -> Result<String, &'static str> {
    let s = s.trim();
    if let Some(q) = s.chars().next().filter(|c| *c == '"' || *c == '\'') {
        let rest = &s[1..];
        let close = rest.find(q).ok_or("a quote with no closing quote")?;
        if !strip_comment(&rest[close + 1..]).trim().is_empty() {
            return Err("text after the closing quote");
        }
        return Ok(rest[..close].to_string());
    }
    Ok(strip_comment(s).trim().to_string())
}

/// A YAML comment starts at a `#` at the start or after whitespace.
fn strip_comment(s: &str) -> &str {
    let mut prev = ' ';
    for (i, c) in s.char_indices() {
        if c == '#' && (prev == ' ' || prev == '\t') {
            return &s[..i];
        }
        prev = c;
    }
    s
}

/// A name as the gate compares it: NFC, lowercased.
fn fold(s: &str) -> String {
    s.nfc().collect::<String>().to_lowercase()
}

fn parse(raw: &str) -> Result<Pattern, &'static str> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("empty");
    }
    if s.chars().count() > MAX_PATTERN_LEN {
        return Err("longer than 512 characters");
    }
    if s.starts_with('!') {
        return Err("`!` does not un-gate: `gated:` only adds files to ask about");
    }
    if s.starts_with('/')
        || s.starts_with('~')
        || (s.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && s.as_bytes().get(1) == Some(&b':'))
    {
        return Err("an absolute path: write it relative to the workfolder root");
    }
    if s.contains('\\') {
        return Err("a `\\`: write folders with `/`");
    }
    // A list or a map written where one path goes (`a, b`, `- a, b`, `path: a`): read as one
    // name, it would match nothing. A `?` matches a comma or a colon in a real name.
    if s.contains(',') {
        return Err(
            "a `,`: write `[a, b]`, or one `- pattern` line each (a `?` matches a comma in a name)",
        );
    }
    if s.contains(": ") || s.ends_with(':') {
        return Err("a `key: value` where a path goes: write the path alone");
    }
    if s.contains(['[', ']', '{', '}']) {
        return Err("`[...]` and `{...}` are not read: use `*`, `?` and `**`");
    }
    if s.chars().any(char::is_control) {
        return Err("a control character");
    }
    let s = s.strip_prefix("./").unwrap_or(s);
    let mut body = s;
    let mut under = false;
    if let Some(b) = body.strip_suffix('/') {
        body = b;
        under = true;
    }
    let mut segs = Vec::new();
    for part in body.split('/') {
        match part {
            "" => return Err("an empty folder name (`//`)"),
            "." | ".." => return Err("a `.` or `..` folder: write the path from the root"),
            "**" => {
                if segs.last() != Some(&Seg::Any) {
                    segs.push(Seg::Any);
                }
            }
            p if p.contains("**") => {
                return Err("`**` joined to other characters: give it its own folder (`a/**/b`)")
            }
            p => segs.push(Seg::One(fold(p).chars().collect())),
        }
    }
    let only_stars = |s: &Seg| match s {
        Seg::Any => true,
        Seg::One(c) => c.iter().all(|c| *c == '*'),
    };
    if (segs.contains(&Seg::Any) || under) && segs.iter().all(only_stars) {
        return Err("this would gate every file (`**`, `**/*`): name a folder or a file");
    }
    if under {
        // `notes/` gates what is under the folder, not a file named `notes`.
        if segs.last() != Some(&Seg::Any) {
            segs.push(Seg::Any);
        }
        segs.push(Seg::One(vec!['*']));
    }
    let weight = raw.chars().count() as u64 + segs.len() as u64 + 1;
    Ok(Pattern {
        raw: raw.trim().to_string(),
        segs,
        weight,
    })
}

/// Whole-path match, `**` over segments. Table, not backtracking: quick on any pattern.
fn segs_match(pat: &[Seg], path: &[Vec<char>]) -> bool {
    let (n, m) = (pat.len(), path.len());
    // ok[i][j]: pat[i..] matches path[j..].
    let mut ok = vec![vec![false; m + 1]; n + 1];
    ok[n][m] = true;
    for i in (0..n).rev() {
        for j in (0..=m).rev() {
            ok[i][j] = match &pat[i] {
                Seg::Any => ok[i + 1][j] || (j < m && ok[i][j + 1]),
                Seg::One(p) => j < m && seg_match(p, &path[j]) && ok[i + 1][j + 1],
            };
        }
    }
    ok[0][0]
}

/// One segment, `*` and `?`. Table, not backtracking.
fn seg_match(p: &[char], s: &[char]) -> bool {
    let (n, m) = (p.len(), s.len());
    let mut ok = vec![vec![false; m + 1]; n + 1];
    ok[n][m] = true;
    for i in (0..n).rev() {
        for j in (0..=m).rev() {
            ok[i][j] = match p[i] {
                '*' => ok[i + 1][j] || (j < m && ok[i][j + 1]),
                '?' => j < m && ok[i + 1][j + 1],
                c => j < m && s[j] == c && ok[i + 1][j + 1],
            };
        }
    }
    ok[0][0]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(pat: &str, path: &str) -> bool {
        let p = parse(pat).unwrap();
        matching(
            std::slice::from_ref(&p),
            Path::new(path),
            &mut Budget::for_gate(),
        )
        .unwrap()
        .is_some()
    }

    #[test]
    fn star_stays_in_one_folder() {
        assert!(m("people/*.md", "people/ada.md"));
        assert!(!m("people/*.md", "people/team/ada.md"));
        assert!(!m("people/*.md", "rooms/people/ada.md"));
    }

    #[test]
    fn double_star_spans_folders_none_included() {
        assert!(m("contracts/**", "contracts/a.md"));
        assert!(m("contracts/**", "contracts/2026/q4/a.md"));
        assert!(m("**/secret.md", "secret.md"));
        assert!(m("**/secret.md", "a/b/secret.md"));
        assert!(m("a/**/b.md", "a/b.md"));
        assert!(!m("contracts/**", "contracts-old/a.md"));
    }

    #[test]
    fn root_relative_not_any_depth() {
        assert!(m("secret.md", "secret.md"));
        assert!(!m("secret.md", "rooms/secret.md"));
    }

    #[test]
    fn question_mark_is_one_character() {
        assert!(m("q?.md", "q4.md"));
        assert!(!m("q?.md", "q.md"));
        assert!(!m("q?.md", "q44.md"));
    }

    #[test]
    fn case_and_form_fold() {
        assert!(m("People/*.MD", "people/Ada.md"));
        // NFD on disk, NFC in the marker.
        assert!(m("caf\u{e9}.md", "cafe\u{301}.md"));
    }

    #[test]
    fn trailing_slash_is_everything_under() {
        assert!(m("notes/", "notes/a.md"));
        assert!(m("notes/", "notes/x/y.md"));
        assert!(!m("notes/", "notes"));
        assert!(m("./notes/a.md", "notes/a.md"));
    }

    #[test]
    fn unreadable_patterns_are_refused() {
        for bad in [
            "",
            "!people/*.md",
            "/etc/passwd",
            "~/x",
            "C:/x",
            "a\\b",
            "a/[ab].md",
            "a/{b,c}.md",
            "a//b",
            "../x",
            "a/./b",
            "a**/b",
            "**",
            "**/**",
            "**/",
            "**/*",
            "*/**",
            "*/",
            "a/**b",
        ] {
            assert!(parse(bad).is_err(), "{bad:?} parsed");
        }
        assert!(parse(&"a".repeat(MAX_PATTERN_LEN + 1)).is_err());
    }

    #[test]
    fn hostile_pattern_stays_quick() {
        let p = parse(&format!("{}b", "*a".repeat(200))).unwrap();
        let name = "a".repeat(400);
        let t = std::time::Instant::now();
        assert_eq!(
            matching(
                std::slice::from_ref(&p),
                Path::new(&name),
                &mut Budget::for_gate()
            )
            .map(|m| m.is_some()),
            Ok(false)
        );
        let deep = format!("{}x", "**/".repeat(100));
        let p = parse(&deep).unwrap();
        let path = "a/".repeat(200) + "y";
        assert_eq!(
            matching(
                std::slice::from_ref(&p),
                Path::new(&path),
                &mut Budget::for_gate()
            )
            .map(|m| m.is_some()),
            Ok(false)
        );
        assert!(t.elapsed().as_secs() < 2);
    }

    /// The values read from a frontmatter, `Err` for each one that cannot be.
    fn vals(text: &str) -> Vec<(usize, Result<String, &'static str>)> {
        entries(text)
            .0
            .into_iter()
            .map(|(n, _, r)| (n, r))
            .collect()
    }

    fn ok(n: usize, s: &str) -> (usize, Result<String, &'static str>) {
        (n, Ok(s.to_string()))
    }

    #[test]
    fn block_and_inline_lists_with_lines() {
        let text = "---\ntitle: x\ngated:\n  - people/*.md\n  - \"contracts/**\" \n\n  # a note\n  - notes/ # comment\nentry_budget: 300\n---\nbody\ngated: [ignored]\n";
        assert_eq!(
            vals(text),
            vec![ok(4, "people/*.md"), ok(5, "contracts/**"), ok(8, "notes/")]
        );
        assert_eq!(entries(text).1, Some(true));
        assert_eq!(
            vals("---\ngated: [a.md, 'b/*.md']\n---\n"),
            vec![ok(2, "a.md"), ok(2, "b/*.md")]
        );
        assert_eq!(
            vals("---\ngated: [a.md] # note\n---\n"),
            vec![ok(2, "a.md")]
        );
        assert_eq!(vals("---\ngated: a.md\n---\n"), vec![ok(2, "a.md")]);
        assert_eq!(
            vals("---\ngated:\n  - 'b/*.md' # why\n---\n"),
            vec![ok(3, "b/*.md")]
        );
        assert_eq!(vals("---\ngated: []\n---\n"), vec![]);
        assert_eq!(vals("---\ngated: ~\n---\n"), vec![]);
        assert_eq!(vals("---\ngated: null # none yet\n---\n"), vec![]);
        assert_eq!(vals("---\ngated: [a.md, ]\n---\n"), vec![ok(2, "a.md")]);
        assert_eq!(
            vals("---\ngated: # later\n  - a.md\n---\n"),
            vec![ok(3, "a.md")]
        );
        // A `#` inside quotes is part of the name.
        assert_eq!(
            vals("---\ngated:\n  - \"plans #2/**\"\n---\n"),
            vec![ok(3, "plans #2/**")]
        );
        assert_eq!(
            vals("---\ngated: ['a #1.md', b.md]\n---\n"),
            vec![ok(2, "a #1.md"), ok(2, "b.md")]
        );
        // A `#` with no space before it is part of the name.
        assert_eq!(
            vals("---\ngated: [notes#1/**]\n---\n"),
            vec![ok(2, "notes#1/**")]
        );
        assert_eq!(
            vals("---\ngated:\n  - notes#1/**\n---\n"),
            vec![ok(3, "notes#1/**")]
        );
        // No frontmatter: nothing, and no block to close.
        assert_eq!(entries("gated: [a.md]\n").1, None);
        assert_eq!(entries("---\ngated: [a.md]\n").1, Some(false));
    }

    #[test]
    fn shapes_a_person_reads_as_gated_are_findings_not_silence() {
        for text in [
            "---\ngated: people/*.md, contracts/**\n---\n",
            "---\ngated:\n  -notes/**\n---\n",
            "---\ngated:\n  notes/**\n---\n",
            "---\n gated: [x.md]\n---\n",
            "---\nother:\n  gated: [x.md]\n---\n",
            "---\ngated: [a.md\n---\n",
            "---\ngated: [a.md] b.md\n---\n",
            "---\ngated:\n  - \"plans/**\n---\n",
            "---\ngated:\n  - \"a.md\" b\n---\n",
        ] {
            let bad = vals(text)
                .into_iter()
                .any(|(_, r)| r.and_then(|v| parse(&v).map(|_| ())).is_err());
            assert!(bad, "{text:?} read as patterns");
        }
        // Read as a value, each of these is a list or a map; as a pattern, it is refused.
        for text in [
            "---\ngated:\n  - a.md, b.md\n---\n",
            "---\ngated:\n  - path: people/*.md\n---\n",
            "---\ngated: \"notes/,drafts/\"\n---\n",
            "---\ngated: [a.md, 'b,c.md']\n---\n",
        ] {
            let bad = vals(text)
                .into_iter()
                .any(|(_, r)| r.and_then(|v| parse(&v).map(|_| ())).is_err());
            assert!(bad, "{text:?} read as patterns");
        }
    }

    #[test]
    fn markers_add_together_and_report_problems() {
        let root = std::env::temp_dir().join(format!("loci_gated_read_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("WORKFOLDER.md"),
            "---\ngated:\n  - a.md\n  - '!b.md'\n---\n",
        )
        .unwrap();
        std::fs::write(root.join("AGENTS.md"), "---\ngated: [c/**]\n---\n").unwrap();
        let (pats, probs) = read(&root);
        let raws: Vec<&str> = pats.iter().map(|p| p.raw.as_str()).collect();
        assert_eq!(raws, ["a.md", "c/**"]);
        assert_eq!(probs.len(), 1);
        assert_eq!(probs[0].line, 4);
        assert_eq!(probs[0].value, "'!b.md'");
        let _ = std::fs::remove_dir_all(&root);
    }
}
