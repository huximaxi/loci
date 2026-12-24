//! `names:` in a root marker's frontmatter: folders a workfolder keeps under its own names, one
//! indented `key: folder` line each. A named folder is read beside the usual ones, never in their
//! place, so a wrong name hides nothing. The list may be someone else's: a value stays inside the
//! workfolder, links followed. loci itself uses `handovers`; `synthesis` is for a program that asks
//! `loci check --json`, so that nothing else has to parse the list.

use crate::{format2, gated, palace};
use std::collections::BTreeMap;
use std::fs::canonicalize;
use std::path::Path;

const KEYS: [&str; 2] = ["handovers", "synthesis"];

#[derive(Default)]
pub struct Names {
    /// The names in use: key to folder, relative to the root.
    pub used: BTreeMap<&'static str, String>,
    /// Each line that is not used: its marker, its number, and what is wrong with it.
    pub problems: Vec<(&'static str, usize, String)>,
}

/// The `names:` lists of the root markers, or `None` when no marker has one.
pub fn read(p: &palace::Palace) -> Option<Names> {
    let mut names = Names::default();
    let mut seen = Vec::new();
    for marker in palace::MARKERS {
        // Two markers can be one file (a link, or a disk that ignores case): read it once.
        let Some(real) = canonicalize(p.root.join(marker)).ok().filter(|r| !seen.contains(r)) else { continue };
        let text = format2::read_capped(&real, gated::FRONTMATTER_CAP).unwrap_or_default().0;
        seen.push(real);
        for (line, entry) in entries(&text) {
            if let Err(why) = entry.and_then(|[key, value]| names.take(p, &key, &value)) {
                let said = format!("{why}. This line is not used; the usual folders still are.");
                names.problems.push((marker, line, said));
            }
        }
    }
    (!names.used.is_empty() || !names.problems.is_empty()).then_some(names)
}

impl Names {
    /// Whether `file` is kept in the folder named for handovers: a link to a file elsewhere is not.
    pub fn is_handovers(&self, p: &palace::Palace, file: &Path) -> bool {
        let named = self.used.get("handovers").and_then(|rel| canonicalize(p.root.join(rel)).ok());
        named.is_some_and(|dir| canonicalize(file).is_ok_and(|f| f.parent() == Some(&*dir)))
    }

    /// Puts one line of the list to use, or says why not. The first marker to give a key wins.
    fn take(&mut self, p: &palace::Palace, key: &str, value: &str) -> Result<(), String> {
        let Some(known) = KEYS.into_iter().find(|k| k.eq_ignore_ascii_case(key)) else {
            return Err(format!("`{key}` is not a name loci knows: it knows `{}`", KEYS.join("` and `")));
        };
        if self.used.contains_key(known) {
            return Err(format!("`{known}` is named twice: the first one counts"));
        }
        self.used.insert(known, folder(p, value).map_err(|why| format!("`{known}: {value}` {why}"))?);
        Ok(())
    }
}

/// The folder a value names, relative to the root, or why it is not used.
fn folder(p: &palace::Palace, value: &str) -> Result<String, &'static str> {
    if value.is_empty() || value.starts_with(['/', '~']) || value.contains(['\\', ':']) {
        return Err("is not a path from the workfolder root, with `/` between folders");
    }
    let rel = value.trim_start_matches("./").trim_end_matches('/');
    let mut path = p.root.clone();
    for part in rel.split('/') {
        path.push(part);
        let skipped = part.is_empty() || part.starts_with('.') || ["node_modules", "target"].contains(&part);
        if skipped || part.eq_ignore_ascii_case("templates") || palace::nested_workfolder(&path, p) {
            return Err("is not a folder loci searches: not `..`, nor one that is hidden, called \
                        `templates`, `node_modules` or `target`, or in another workfolder");
        }
    }
    let real = canonicalize(&path).ok().filter(|r| r.is_dir()).ok_or("is not a folder that is there")?;
    let inside = canonicalize(&p.root).is_ok_and(|root| real != root && real.starts_with(&root));
    inside.then(|| rel.to_string()).ok_or("is a link that leads out of the workfolder, or to its root")
}

/// The lines of a marker's `names:` list, each a key and a value or what is wrong with it.
fn entries(text: &str) -> Vec<(usize, Result<[String; 2], String>)> {
    let mut out = Vec::new();
    let mut lines = text.lines().enumerate();
    if lines.next().map(|(_, l)| l.trim_end()) != Some("---") {
        return out;
    }
    // In the list; and nothing is under it yet, which is itself said unless a line follows.
    let (mut inside, mut empty) = (false, false);
    for (i, line) in lines.take_while(|(_, l)| l.trim_end() != "---") {
        let bare = gated::strip_comment(line).trim();
        if bare.is_empty() {
            continue;
        }
        let (key, value) = line.trim().split_once(':').unwrap_or((bare, ""));
        if line.starts_with([' ', '\t', '-']) {
            if inside {
                if std::mem::take(&mut empty) {
                    out.pop();
                }
                let read = gated::scalar(value).map(|v| [key.trim().to_string(), v]);
                out.push((i + 1, read.map_err(|why| format!("`{bare}` cannot be read: {why}"))));
            }
            continue;
        }
        let value = gated::strip_comment(value).trim();
        inside = key.trim().eq_ignore_ascii_case("names") && value != "~" && !value.eq_ignore_ascii_case("null");
        if inside {
            out.push((i + 1, Err("`names:` takes one `key: folder` line for each name, indented under it".to_string())));
            empty = value.is_empty();
        }
    }
    out
}
