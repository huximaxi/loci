//! Workfolder detection + read primitives for the CLI.
//!
//! Accepts three layouts:
//!   * legacy:        marker at root + `_palace/` subdir holding rooms.
//!   * rooms-dir:     marker at root + `rooms/` subdir holding rooms
//!                    (the shape the templates kit and the setup guides build).
//!   * rooms-at-root: marker at root + sibling dirs each holding a room file.
//!
//! The marker is `PALACE.md`. `WORKFOLDER.md`, `CLAUDE.md` and `AGENTS.md` are still read as
//! markers through 2.x, with a `marker.legacy` warning from `loci check`; 3.0 reads `PALACE.md`
//! only (see `MARKERS`).
//! A room is a directory holding `CLAUDE.md` or `AGENTS.md` (see `ROOM_FILES`).
//!
//! `rooms/` is checked before rooms-at-root because an explicit rooms directory
//! is the stronger signal.
//!
//! Plain stdlib + std::fs, no shared crate.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

const SKIP_DIRS: &[&str] = &["_palace", "node_modules", "target", "cron"];

pub enum Layout {
    PalaceSubdir,
    RoomsDir,
    RoomsAtRoot,
}

pub struct Palace {
    pub root: PathBuf,
    pub scan_root: PathBuf,
    pub layout: Layout,
}

pub struct Room {
    pub name: String,
    pub path: PathBuf,
    pub crystal_count: usize,
}

/// The root marker files, canonical spelling first. `PALACE.md` is the one marker a workfolder
/// is nested on. The other three are legacy markers: still read the same way through 2.x, each
/// named by `marker.legacy` when no `PALACE.md` sits beside it, and dropped in 3.0. `CLAUDE.md`
/// and `AGENTS.md` stay what they also are: entry pointers and room files.
pub const MARKERS: [&str; 4] = ["PALACE.md", "WORKFOLDER.md", "CLAUDE.md", "AGENTS.md"];

/// The one marker from 3.0 on.
pub const MARKER: &str = "PALACE.md";

/// True when `root` holds a regular file named exactly `PALACE.md`. The name is read from the
/// directory, so on a case-insensitive disk a note called `palace.md` does not count.
pub fn holds_marker(root: &Path) -> bool {
    let Ok(entries) = fs::read_dir(root) else {
        return false;
    };
    entries
        .filter_map(|e| e.ok())
        .any(|e| e.file_name() == MARKER && e.path().is_file())
}

/// The files that make a directory a room. Either one is enough; a room may hold both.
pub const ROOM_FILES: [&str; 2] = ["CLAUDE.md", "AGENTS.md"];

pub fn is_marker(file_name: &str) -> bool {
    MARKERS.contains(&file_name)
}

/// The markers that only ever sit at a workfolder's root. `CLAUDE.md` and `AGENTS.md` are left out
/// on purpose: they are room files too, and a room may hold rooms.
pub(crate) const ROOT_ONLY_MARKERS: [&str; 2] = ["PALACE.md", "WORKFOLDER.md"];

/// True when `dir` holds a file named exactly `WORKFOLDER.md` or `PALACE.md`. The names are read
/// from the directory, not looked up, so on a case-insensitive disk a note called `palace.md` is
/// still a note.
pub fn holds_root_only_marker(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(|e| e.ok()).any(|e| {
        ROOT_ONLY_MARKERS.iter().any(|m| e.file_name() == *m) && e.path().is_file()
    })
}

/// True when `dir`, a folder a walk of workfolder `p` reaches below where it started, is a
/// workfolder of its own: it holds `WORKFOLDER.md` or `PALACE.md` and passes [`validate`] (a copied kit, its test
/// fixtures, a seed, a workfolder kept for reference). Its files belong to it, so the walk stops
/// there, and it is not one of `p`'s rooms. `p`'s own scan root is never one: in the legacy
/// layout that is `_palace`, which may hold the `PALACE.md` of the folder it links to. The scan
/// root is matched as the same directory on disk, not by spelling, so `_Palace/` on a
/// case-insensitive disk is still it. Detection (`validate`) does not use this: a folder that was
/// a workfolder stays one, and a nested one still reads as itself when a command is pointed at it.
pub fn nested_workfolder(dir: &Path, p: &Palace) -> bool {
    if same_dir(dir, &p.scan_root) {
        return false;
    }
    // A marker alone is not enough: the folder must be a workfolder of its own with a room (the
    // legacy check in `validate` accepts an empty `_palace/`, so the room is looked for here), or
    // its notes would belong to no workfolder at all. A drafts folder holding a stray
    // `WORKFOLDER.md` stays part of this one.
    holds_root_only_marker(dir) && validate(dir).is_some_and(|w| has_room_in(&w.scan_root))
}

/// Whether two paths name the same directory on disk, links followed.
/// True when `a` and `b` are the same file on disk (the same inode on unix, so a hard link counts).
pub fn same_file(a: &Path, b: &Path) -> bool {
    same_dir(a, b)
}

fn same_dir(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(x), Ok(y)) = (fs::metadata(a), fs::metadata(b)) {
            return x.dev() == y.dev() && x.ino() == y.ino();
        }
        false
    }
    #[cfg(not(unix))]
    {
        matches!(
            (fs::canonicalize(a), fs::canonicalize(b)),
            (Ok(x), Ok(y)) if x == y
        )
    }
}

/// True when `dir` is a directory holding at least one room file.
pub fn is_room_dir(dir: &Path) -> bool {
    dir.is_dir() && ROOM_FILES.iter().any(|f| dir.join(f).exists())
}

/// The room files a room holds, in `ROOM_FILES` order. A file that is a link to another one already
/// listed (the `ln -s CLAUDE.md AGENTS.md` migration) is listed once, so its crystals count once.
pub fn room_files(dir: &Path) -> Vec<PathBuf> {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut out = Vec::new();
    for f in ROOM_FILES {
        let p = dir.join(f);
        if fs::symlink_metadata(&p).is_err() {
            continue;
        }
        let key = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        out.push(p);
    }
    out
}

/// An environment variable is set but names no workfolder. Detection stops here instead of
/// falling back to the current directory, so a typo never silently points the CLI at a different
/// workfolder. `var` is the variable that was read, so the message names the right one.
pub struct BadEnv {
    pub var: &'static str,
    pub path: PathBuf,
}

/// Resolution order: explicit override (`--workfolder`, alias `--palace`), then `$LOCI_WORKFOLDER`,
/// then `$LOCI_PALACE`, then walk up from cwd. An empty variable counts as unset. When both
/// variables are set, `$LOCI_WORKFOLDER` wins and nothing is printed about the other.
pub fn detect(override_path: Option<PathBuf>) -> Result<Option<Palace>, BadEnv> {
    detect_from(
        override_path,
        std::env::var_os("LOCI_WORKFOLDER"),
        std::env::var_os("LOCI_PALACE"),
        std::env::current_dir().ok(),
    )
}

fn detect_from(
    override_path: Option<PathBuf>,
    workfolder_env: Option<std::ffi::OsString>,
    palace_env: Option<std::ffi::OsString>,
    cwd: Option<PathBuf>,
) -> Result<Option<Palace>, BadEnv> {
    if let Some(p) = override_path {
        return Ok(validate(&p));
    }
    let env = workfolder_env
        .filter(|e| !e.is_empty())
        .map(|e| ("LOCI_WORKFOLDER", e))
        .or_else(|| {
            palace_env
                .filter(|e| !e.is_empty())
                .map(|e| ("LOCI_PALACE", e))
        });
    if let Some((var, env)) = env {
        let path = PathBuf::from(env);
        return match validate(&path) {
            Some(palace) => Ok(Some(palace)),
            None => Err(BadEnv { var, path }),
        };
    }
    let Some(mut cwd) = cwd else {
        return Ok(None);
    };
    loop {
        if let Some(p) = validate(&cwd) {
            return Ok(Some(p));
        }
        if !cwd.pop() {
            return Ok(None);
        }
    }
}

pub fn validate(root: &Path) -> Option<Palace> {
    if !root.is_dir() {
        return None;
    }
    if !MARKERS.iter().any(|m| root.join(m).exists()) {
        return None;
    }
    let palace_dir = root.join("_palace");
    if palace_dir.is_dir() {
        return Some(Palace {
            root: root.to_path_buf(),
            scan_root: palace_dir,
            layout: Layout::PalaceSubdir,
        });
    }
    let rooms_dir = root.join("rooms");
    if rooms_dir.is_dir() && has_room_in(&rooms_dir) {
        return Some(Palace {
            root: root.to_path_buf(),
            scan_root: rooms_dir,
            layout: Layout::RoomsDir,
        });
    }
    if has_room_in(root) {
        return Some(Palace {
            root: root.to_path_buf(),
            scan_root: root.to_path_buf(),
            layout: Layout::RoomsAtRoot,
        });
    }
    None
}

/// True when `dir` holds at least one non-skipped subdirectory that is a room.
fn has_room_in(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        if should_skip(&entry.file_name().to_string_lossy()) {
            continue;
        }
        let p = entry.path();
        if is_room_dir(&p) {
            return true;
        }
    }
    false
}

fn should_skip(name: &str) -> bool {
    name.starts_with('.') || SKIP_DIRS.contains(&name)
}

pub fn list_rooms(p: &Palace) -> Vec<Room> {
    let mut rooms = Vec::new();
    let Ok(entries) = fs::read_dir(&p.scan_root) else {
        return rooms;
    };
    let mut dirs: Vec<_> = entries.filter_map(|e| e.ok()).collect();
    dirs.sort_by_key(|e| e.file_name());
    for entry in dirs {
        let name = entry.file_name().to_string_lossy().to_string();
        if should_skip(&name) {
            continue;
        }
        let room_path = entry.path();
        if !is_room_dir(&room_path) || nested_workfolder(&room_path, p) {
            continue;
        }
        let crystal_count = count_md_files(p, &room_path);
        rooms.push(Room {
            name,
            path: room_path,
            crystal_count,
        });
    }
    rooms
}

/// The `.md` files of a folder and the folders in it, sorted: hidden names, `node_modules`, `target`
/// and nested workfolders are left out. Links are followed; a folder reached twice is searched once,
/// under its own name when it has one here, so links that loop end.
pub(crate) fn md_paths(p: &Palace, dir: &Path) -> Vec<PathBuf> {
    let (mut stack, mut linked, mut out) = (vec![dir.to_path_buf()], Vec::new(), Vec::new());
    let mut seen = HashSet::new();
    while let Some(d) = stack.pop().or_else(|| linked.pop()) {
        if fs::canonicalize(&d).is_ok_and(|real| !seen.insert(real)) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&d) else {
            continue;
        };
        for entry in entries.filter_map(|e| e.ok()) {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                if !nested_workfolder(&path, p) {
                    if is_link(&path) { linked.push(path) } else { stack.push(path) }
                }
            } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink())
}

/// Why `path` cannot be read as a file, if it cannot. It is not opened, so a named pipe cannot hang it.
pub(crate) fn not_a_file(path: &Path) -> Option<&'static str> {
    match fs::metadata(path) {
        Err(_) if is_link(path) => Some("is a broken link"),
        Err(_) => Some("cannot be read"),
        Ok(real) => (!real.is_file()).then_some("is not a regular file"),
    }
}

pub fn count_md_files(p: &Palace, dir: &Path) -> usize {
    md_paths(p, dir).len()
}

/// Find a crystal (`.md` file) by slug. If `room` is given, search only that room.
/// Slug = filename stem, case-insensitive. Returns up to a handful of matches so
/// the caller can disambiguate without re-scanning.
pub fn find_crystal(p: &Palace, slug: &str, room: Option<&str>) -> Vec<PathBuf> {
    let slug_lc = slug.to_lowercase();
    let mut hits = Vec::new();
    let roots: Vec<PathBuf> = if let Some(r) = room {
        let path = p.scan_root.join(r);
        if path.is_dir() && !nested_workfolder(&path, p) {
            vec![path]
        } else {
            return hits;
        }
    } else {
        list_rooms(p).into_iter().map(|r| r.path).collect()
    };
    for r in roots {
        walk_for_slug(p, &r, &slug_lc, &mut hits);
    }
    // `garden/` at the root holds file crystals too (format 2 reads it, and `loci crystals` lists
    // them with a slug). Read only when no room has the slug, so a slug that resolved before still
    // resolves to the same file. Skipped as every walk skips it when it sits under the scan root
    // already or is a workfolder of its own.
    if hits.is_empty() && room.is_none() {
        let garden = p.root.join("garden");
        if garden.is_dir() && !garden.starts_with(&p.scan_root) && !nested_workfolder(&garden, p) {
            walk_for_slug(p, &garden, &slug_lc, &mut hits);
        }
    }
    hits
}

fn walk_for_slug(pal: &Palace, dir: &Path, slug_lc: &str, hits: &mut Vec<PathBuf>) {
    let is_slug = |f: &PathBuf| f.file_stem().and_then(|s| s.to_str()).is_some_and(|s| s.to_lowercase() == slug_lc);
    hits.extend(md_paths(pal, dir).into_iter().filter(is_slug));
}

/// Whether `name` has the word "template" in it: the name is cut at `-`, `_`, `.` and spaces, and
/// one of the pieces (the first and the last included) is `template` or `templates`, in any ASCII
/// case. `handover-template.md`, `template-handover.md` and `HANDOVER_TEMPLATE.md` count;
/// `contemplate.md` does not, because it only contains the letters, and neither do
/// `HandoverTemplate.md` (no separator) or `template2.md` (a digit glued on).
pub(crate) fn says_template(name: &str) -> bool {
    name.split(['-', '_', '.', ' '])
        .any(|w| w.eq_ignore_ascii_case("template") || w.eq_ignore_ascii_case("templates"))
}

/// Whether a candidate replaces the best handover so far: it is newer, or it has the same
/// modification time and the greater path (`PathBuf` order, directory by directory). The winner is
/// then the maximum of (time, path), whatever order the disk lists the files in.
fn beats(
    modified: std::time::SystemTime,
    path: &Path,
    best: &(std::time::SystemTime, PathBuf),
) -> bool {
    modified > best.0 || (modified == best.0 && path > best.1.as_path())
}

/// Where the `_palace/` at the root leads, when it is a link to a folder outside the workfolder. The
/// person set up that link in the legacy layout, so it is the one link out that is followed.
pub(crate) fn linked_palace(p: &Palace) -> Option<PathBuf> {
    let real = fs::canonicalize(p.root.join("_palace")).ok().filter(|r| r.is_dir())?;
    (!real.starts_with(fs::canonicalize(&p.root).ok()?)).then_some(real)
}

/// Whether `path`, links followed, is in the workfolder. A broken link is not. A path under a
/// `_palace/` that is a link (see [`linked_palace`]) may also be in the folder that one leads to.
pub(crate) fn stays_inside(p: &Palace, path: &Path) -> bool {
    let Ok(real) = fs::canonicalize(path) else { return false };
    let first = path.strip_prefix(&p.root).ok().and_then(|rel| rel.components().next());
    let in_palace = first.is_some_and(|c| c.as_os_str().eq_ignore_ascii_case("_palace"));
    fs::canonicalize(&p.root).is_ok_and(|root| real.starts_with(root))
        || in_palace && linked_palace(p).is_some_and(|dir| real.starts_with(dir))
}

/// The name under `_palace/` of a file that another link reached first, when `_palace/` is a link (see
/// [`linked_palace`]): a walk that lists a folder once may list it by a name that is not followed.
pub(crate) fn name_in_palace(p: &Palace, path: &Path) -> Option<PathBuf> {
    let own = p.root.join("_palace");
    if path.starts_with(&own) || stays_inside(p, path) {
        return None;
    }
    let real = fs::canonicalize(path).ok()?;
    Some(own.join(real.strip_prefix(linked_palace(p)?).ok()?))
}

/// The handovers of a workfolder, in no particular order.
pub struct Handovers {
    /// Each handover with its mtime.
    pub found: Vec<(std::time::SystemTime, PathBuf)>,
    /// Each path that has a handover's name, or is a linked folder, and is not used, with why.
    pub skipped: Vec<(PathBuf, &'static str)>,
}

impl Handovers {
    /// The newest one. Two files with the same mtime resolve to the greater path (see [`beats`]), so
    /// the answer does not depend on the order the disk lists them.
    pub fn newest(self) -> Option<PathBuf> {
        let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
        for (modified, path) in self.found {
            match &best {
                Some(b) if !beats(modified, &path, b) => {}
                _ => best = Some((modified, path)),
            }
        }
        best.map(|(_, p)| p)
    }
}

/// Every handover in the workfolder: an `.md` file with HANDOVER in its name (any case), or one that sits
/// directly in a `handovers/` directory (any case) or in the folder the workfolder's `names:` list
/// gives for `handovers` (see [`crate::names`]). Hidden files and directories, `node_modules`,
/// `target` and a directory named `templates` (any case) are not searched.
/// A template is not a handover: a file with the word "template" in its name is skipped (see
/// [`says_template`]), so a freshly copied `handover-template.md` cannot win on mtime. A real
/// handover named that way, or kept under `templates/`, is skipped too and an older one is returned.
/// The workfolder may be someone else's: only a regular file whose real path is inside it counts, and
/// a linked folder that leads out is not entered, but for a `_palace/` at the root (see
/// [`linked_palace`]). What is skipped for that is listed, never opened.
pub fn handovers(p: &Palace) -> Handovers {
    const LEADS_OUT: &str = "is a link that leads out of the workfolder";
    let (mut found, mut skipped) = (Vec::new(), Vec::new());
    let names = crate::names::read(p);
    // As in [`md_paths`], a folder is searched once, and once more under the name `handovers`.
    let (mut stack, mut linked, mut seen) = (vec![p.root.clone()], Vec::new(), HashSet::new());
    while let Some(d) = stack.pop().or_else(|| linked.pop()) {
        let usual = d.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase() == "handovers");
        if fs::canonicalize(&d).is_ok_and(|real| !seen.insert((real, usual))) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&d) else {
            continue;
        };
        for entry in entries.filter_map(|e| e.ok()) {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }
            let path = entry.path();
            // Only a link can lead out: the walk starts at the root and enters no folder outside it.
            let link = is_link(&path);
            if path.is_dir() {
                if !name.eq_ignore_ascii_case("templates") && !nested_workfolder(&path, p) {
                    if link && !stays_inside(p, &path) {
                        skipped.push((path, LEADS_OUT));
                    } else if link {
                        linked.push(path);
                    } else {
                        stack.push(path);
                    }
                }
                continue;
            }
            let is_md = path.extension().and_then(|e| e.to_str()) == Some("md");
            if !is_md || says_template(&name) {
                continue;
            }
            let looks_like_handover = name.to_uppercase().contains("HANDOVER")
                || usual
                || names.as_ref().is_some_and(|n| n.is_handovers(p, &path));
            if !looks_like_handover {
                continue;
            }
            let out = || (link && !stays_inside(p, &path)).then_some(LEADS_OUT);
            let why = not_a_file(&path).or_else(out);
            if let Some(why) = why {
                skipped.push((path, why));
                continue;
            }
            if let Ok(meta) = entry.metadata() {
                if let Ok(modified) = meta.modified() {
                    found.push((modified, path));
                }
            }
        }
    }
    skipped.sort();
    Handovers { found, skipped }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fresh scratch dir per test, keyed by name + pid so parallel tests never collide.
    fn scratch(name: &str) -> PathBuf {
        let p =
            std::env::temp_dir().join(format!("loci_cli_palace_{}_{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn room(dir: &Path, name: &str) {
        let r = dir.join(name);
        fs::create_dir_all(&r).unwrap();
        fs::write(r.join("CLAUDE.md"), "# room\n").unwrap();
        fs::write(r.join("note.md"), "crystal\n").unwrap();
    }

    /// Write `rel` under `root` with the given modification time.
    fn stamped(root: &Path, rel: &str, t: std::time::SystemTime) -> PathBuf {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "# note\n").unwrap();
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(t)
            .unwrap();
        path
    }

    /// Like `stamped`, with the time given as an age in seconds (larger is older).
    fn aged(root: &Path, rel: &str, age_secs: u64) -> PathBuf {
        let t = std::time::SystemTime::now() - std::time::Duration::from_secs(age_secs);
        stamped(root, rel, t)
    }

    fn workfolder(name: &str) -> (PathBuf, Palace) {
        let root = scratch(name);
        fs::write(root.join("PALACE.md"), "# workfolder\n").unwrap();
        room(&root.join("_palace"), "ideas-room");
        let p = validate(&root).expect("workfolder detected");
        (root, p)
    }

    #[test]
    fn a_newer_template_never_wins_over_the_real_handover() {
        let (root, p) = workfolder("handover_template");
        let real = aged(&root, "handovers/HANDOVER_2026-11-24.md", 3600);
        // Newer than the handover, and named or placed like a handover. The first is caught by
        // either rule, the second by the name rule alone; the directory rule has its own test.
        aged(&root, "templates/handover-template.md", 10);
        aged(&root, "handovers/HANDOVER-TEMPLATE.md", 20);
        assert_eq!(handovers(&p).newest(), Some(real.clone()));

        // With the real handover gone the templates alone are no handover.
        fs::remove_file(&real).unwrap();
        assert_eq!(handovers(&p).newest(), None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_templates_directory_is_skipped_whatever_its_case() {
        // Its own workfolder, so no lowercase `templates/` exists to absorb the name on a
        // case-insensitive disk.
        let (root, p) = workfolder("handover_template_case");
        let real = aged(&root, "handovers/HANDOVER_2026-11-24.md", 3600);
        aged(&root, "TEMPLATES/HANDOVER_blank.md", 30);
        assert_eq!(handovers(&p).newest(), Some(real));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_newest_handover_wins_and_a_tie_resolves_to_the_later_path() {
        let (root, p) = workfolder("handover_order");
        aged(&root, "handovers/HANDOVER_2026-11-20.md", 7200);
        let newer = aged(&root, "handovers/HANDOVER_2026-11-24.md", 60);
        assert_eq!(handovers(&p).newest(), Some(newer));

        // Same mtime, end to end: the later name wins. Whether this alone would catch a
        // first-listed-wins walk depends on the order this disk lists the files in, so the tie
        // rule is also tested directly, in `beats_is_newest_then_greatest_path`.
        let (root2, p2) = workfolder("handover_tie");
        let t = std::time::SystemTime::now() - std::time::Duration::from_secs(500);
        stamped(&root2, "handovers/HANDOVER_2026-11-20.md", t);
        stamped(&root2, "handovers/HANDOVER_2026-11-22.md", t);
        let later = stamped(&root2, "handovers/HANDOVER_2026-11-24.md", t);
        assert_eq!(handovers(&p2).newest(), Some(later));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&root2);
    }

    #[test]
    fn beats_is_newest_then_greatest_path() {
        use std::time::{Duration, SystemTime};
        let t = SystemTime::now() - Duration::from_secs(500);
        let older = t - Duration::from_secs(60);
        let newer = t + Duration::from_secs(60);
        let best = (t, PathBuf::from("/r/handovers/HANDOVER_2026-11-22.md"));
        // A tie goes to the greater path and never to the earlier one, whichever is the best so far.
        assert!(beats(
            t,
            Path::new("/r/handovers/HANDOVER_2026-11-24.md"),
            &best
        ));
        assert!(!beats(
            t,
            Path::new("/r/handovers/HANDOVER_2026-11-20.md"),
            &best
        ));
        // The same file again is not a replacement.
        assert!(!beats(t, best.1.as_path(), &best));
        // Time comes first, whatever the path.
        assert!(beats(
            newer,
            Path::new("/r/handovers/HANDOVER_2026-11-01.md"),
            &best
        ));
        assert!(!beats(
            older,
            Path::new("/r/handovers/HANDOVER_2026-11-30.md"),
            &best
        ));
        // Across directories the paths are compared directory by directory: `a` sorts before `a-b`,
        // although as plain text `/r/a/` sorts after `/r/a-b`.
        let in_a = (t, PathBuf::from("/r/a/HANDOVER.md"));
        assert!(beats(t, Path::new("/r/a-b/HANDOVER.md"), &in_a));
        assert!(!beats(
            t,
            in_a.1.as_path(),
            &(t, PathBuf::from("/r/a-b/HANDOVER.md"))
        ));
    }

    #[test]
    fn the_word_template_is_skipped_but_the_letters_are_not() {
        for yes in [
            "handover-template.md",
            "HANDOVER-TEMPLATE.md",
            "HANDOVER_templates.md",
            "handover-annex.template.md",
            "template-handover.md",
            "handover template.md",
        ] {
            assert!(says_template(yes), "{yes}");
        }
        for no in [
            "HANDOVER_2026-11-24.md",
            "HANDOVER_contemplate.md",
            "handover-templated.md",
            "HANDOVER.md",
            // The documented limits: no separator, or a digit glued on.
            "HandoverTemplate.md",
            "template2.md",
        ] {
            assert!(!says_template(no), "{no}");
        }
    }

    #[test]
    fn a_handover_that_only_contains_the_letters_is_still_found() {
        let (root, p) = workfolder("handover_letters");
        aged(&root, "handovers/HANDOVER_2026-11-20.md", 7200);
        let newest = aged(&root, "handovers/HANDOVER_2026-11-26_contemplate.md", 30);
        assert_eq!(handovers(&p).newest(), Some(newest));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_directory_that_only_contains_the_letters_is_still_searched() {
        let (root, p) = workfolder("handover_dir_letters");
        aged(&root, "handovers/HANDOVER_2026-11-20.md", 7200);
        aged(&root, "templated/HANDOVER_2026-11-25.md", 600);
        let newest = aged(&root, "contemplate/HANDOVER_2026-11-26.md", 30);
        assert_eq!(handovers(&p).newest(), Some(newest));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn palace_subdir_layout() {
        let root = scratch("subdir");
        fs::write(root.join("PALACE.md"), "# workfolder\n").unwrap();
        room(&root.join("_palace"), "ideas-room");
        let p = validate(&root).expect("workfolder detected");
        assert!(matches!(p.layout, Layout::PalaceSubdir));
        assert_eq!(p.scan_root, root.join("_palace"));
        assert_eq!(list_rooms(&p).len(), 1);
        let _ = fs::remove_dir_all(&root);
    }

    /// The scan root is matched as the same folder on disk: in the legacy layout `_palace` may be a
    /// link to a folder that is also reached by its own name, and holds PALACE.md and a room.
    #[cfg(unix)]
    #[test]
    fn the_scan_root_is_exempt_under_any_name() {
        let root = scratch("linked_scan_root");
        fs::write(root.join("CLAUDE.md"), "# w\n").unwrap();
        fs::create_dir_all(root.join("store/work")).unwrap();
        fs::write(root.join("store/PALACE.md"), "# p\n").unwrap();
        fs::write(root.join("store/work/CLAUDE.md"), "# work\n").unwrap();
        std::os::unix::fs::symlink(root.join("store"), root.join("_palace")).unwrap();
        let p = validate(&root).unwrap();
        let exempt = !nested_workfolder(&root.join("store"), &p);
        let _ = fs::remove_dir_all(&root);
        assert!(exempt);
    }

    /// The file count and the slug lookup stop at a nested workfolder, as the crystal reading does;
    /// a sub-room (a room file alone) is still part of the room.
    #[test]
    fn counts_and_lookups_stop_at_a_nested_workfolder() {
        for (marker, nested) in [
            ("WORKFOLDER.md", true),
            ("PALACE.md", true),
            ("CLAUDE.md", false),
        ] {
            let root = scratch(&format!("nested_{marker}"));
            fs::write(root.join("WORKFOLDER.md"), "# w\n").unwrap();
            room(&root.join("rooms"), "work-room");
            let kit = root.join("rooms/work-room/kit");
            fs::create_dir_all(&kit).unwrap();
            fs::write(kit.join(marker), "# kit\n").unwrap();
            fs::write(kit.join("note.md"), "a fixture\n").unwrap();
            // A room, so a kit with a root-only marker is a workfolder of its own.
            fs::create_dir_all(kit.join("rooms/a")).unwrap();
            fs::write(kit.join("rooms/a/CLAUDE.md"), "# a\n").unwrap();
            let p = validate(&root).unwrap();
            let count = list_rooms(&p)[0].crystal_count;
            let found = find_crystal(&p, "note", None).len();
            let _ = fs::remove_dir_all(&root);
            // The room holds CLAUDE.md and note.md; the kit adds its marker, note.md and its room's
            // CLAUDE.md.
            let (want_count, want_found) = if nested { (2, 1) } else { (5, 2) };
            assert_eq!(count, want_count, "{marker}: count");
            assert_eq!(found, want_found, "{marker}: lookup");
        }
    }

    #[test]
    fn rooms_dir_layout_as_built_by_the_kit() {
        let root = scratch("roomsdir");
        fs::write(root.join("CLAUDE.md"), "# master\n").unwrap();
        fs::create_dir_all(root.join("soul")).unwrap();
        fs::write(root.join("soul").join("SOUL.md"), "# soul\n").unwrap();
        fs::create_dir_all(root.join("_templates")).unwrap();
        fs::write(root.join("_templates").join("CLAUDE-master.md"), "# tpl\n").unwrap();
        room(&root.join("rooms"), "work-room");
        room(&root.join("rooms"), "writing-room");
        let p = validate(&root).expect("kit workfolder detected");
        assert!(matches!(p.layout, Layout::RoomsDir));
        assert_eq!(p.scan_root, root.join("rooms"));
        let names: Vec<String> = list_rooms(&p).into_iter().map(|r| r.name).collect();
        assert_eq!(names, vec!["work-room", "writing-room"]);
        assert_eq!(find_crystal(&p, "note", Some("work-room")).len(), 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rooms_at_root_layout() {
        let root = scratch("atroot");
        fs::write(root.join("CLAUDE.md"), "# master\n").unwrap();
        room(&root, "creative-room");
        room(&root, "research-room");
        let p = validate(&root).expect("workfolder detected");
        assert!(matches!(p.layout, Layout::RoomsAtRoot));
        assert_eq!(p.scan_root, root);
        assert_eq!(list_rooms(&p).len(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_rooms_dir_is_not_a_palace() {
        let root = scratch("emptyrooms");
        fs::write(root.join("CLAUDE.md"), "# master\n").unwrap();
        fs::create_dir_all(root.join("rooms")).unwrap();
        assert!(validate(&root).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn bad_env_stops_instead_of_falling_back_to_cwd() {
        let good = scratch("env_good");
        fs::write(good.join("CLAUDE.md"), "# master\n").unwrap();
        room(&good, "work-room");
        let missing = good.join("no-such-workfolder");
        // cwd holds a valid workfolder, but the env var names a bad path: stop, do not fall back.
        let r = detect_from(
            None,
            None,
            Some(missing.clone().into_os_string()),
            Some(good.clone()),
        );
        match r {
            Err(BadEnv { var, path }) => {
                assert_eq!(path, missing);
                assert_eq!(var, "LOCI_PALACE");
            }
            _ => panic!("a bad LOCI_PALACE must not fall back to the cwd workfolder"),
        }
        // Empty env counts as unset: the cwd walk finds the workfolder.
        let r = detect_from(None, None, Some("".into()), Some(good.clone()));
        assert!(matches!(r, Ok(Some(_))));
        // A good env wins over cwd; an explicit override wins over env.
        assert!(matches!(
            detect_from(None, None, Some(good.clone().into_os_string()), None),
            Ok(Some(_))
        ));
        assert!(matches!(
            detect_from(
                Some(missing.clone()),
                None,
                Some(good.clone().into_os_string()),
                None
            ),
            Ok(None)
        ));
        let _ = fs::remove_dir_all(&good);
    }

    #[test]
    fn workfolder_md_is_a_marker_like_the_other_two() {
        for marker in MARKERS {
            let root = scratch("marker");
            fs::write(root.join(marker), "# w\n").unwrap();
            room(&root.join("rooms"), "work-room");
            assert!(validate(&root).is_some(), "{marker} must mark a workfolder");
            let _ = fs::remove_dir_all(&root);
        }
        // The marker alone, with no room, is still not a workfolder.
        let root = scratch("marker_alone");
        fs::write(root.join("WORKFOLDER.md"), "# w\n").unwrap();
        assert!(validate(&root).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_room_is_a_folder_with_claude_md_or_agents_md() {
        let root = scratch("agents_rooms");
        fs::write(root.join("AGENTS.md"), "# w\n").unwrap();
        for (name, files) in [
            ("claude", &["CLAUDE.md"][..]),
            ("agents", &["AGENTS.md"][..]),
            ("both", &["CLAUDE.md", "AGENTS.md"][..]),
            ("neither", &["README.md"][..]),
        ] {
            let r = root.join("rooms").join(name);
            fs::create_dir_all(&r).unwrap();
            for f in files {
                fs::write(r.join(f), "# r\n").unwrap();
            }
        }
        let p = validate(&root).expect("an AGENTS.md marker with rooms is a workfolder");
        let names: Vec<String> = list_rooms(&p).into_iter().map(|r| r.name).collect();
        assert_eq!(names, vec!["agents", "both", "claude"]);
        assert_eq!(room_files(&root.join("rooms/both")).len(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_agents_md_is_one_room_file_not_two() {
        let root = scratch("agents_link");
        let r = root.join("rooms/work");
        fs::create_dir_all(&r).unwrap();
        fs::write(r.join("CLAUDE.md"), "# r\n").unwrap();
        std::os::unix::fs::symlink("CLAUDE.md", r.join("AGENTS.md")).unwrap();
        assert_eq!(room_files(&r), vec![r.join("CLAUDE.md")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn workfolder_env_wins_and_the_old_name_still_works() {
        let good = scratch("env_pair");
        fs::write(good.join("WORKFOLDER.md"), "# w\n").unwrap();
        room(&good, "work-room");
        let other = scratch("env_pair_other");
        fs::write(other.join("CLAUDE.md"), "# o\n").unwrap();
        room(&other, "other-room");
        let os = |p: &PathBuf| Some(p.clone().into_os_string());
        // Either name alone resolves.
        let a = detect_from(None, os(&good), None, None)
            .ok()
            .flatten()
            .expect("LOCI_WORKFOLDER");
        let b = detect_from(None, None, os(&good), None)
            .ok()
            .flatten()
            .expect("LOCI_PALACE");
        assert_eq!(a.root, b.root);
        // Both set: the new name wins, with no error about the old one.
        let both = detect_from(None, os(&good), os(&other), None)
            .ok()
            .flatten()
            .unwrap();
        assert_eq!(both.root, good);
        // An empty new name falls through to the old one.
        let r = detect_from(None, Some("".into()), os(&other), None)
            .ok()
            .flatten()
            .unwrap();
        assert_eq!(r.root, other);
        // A bad new name stops, naming itself, even though the old one is good.
        let missing = good.join("nope");
        match detect_from(None, os(&missing), os(&good), None) {
            Err(BadEnv { var, .. }) => assert_eq!(var, "LOCI_WORKFOLDER"),
            _ => panic!("a bad LOCI_WORKFOLDER must not fall through to LOCI_PALACE"),
        }
        let _ = fs::remove_dir_all(&good);
        let _ = fs::remove_dir_all(&other);
    }

    #[test]
    fn no_marker_file_is_not_a_palace() {
        let root = scratch("nomarker");
        room(&root.join("rooms"), "work-room");
        assert!(validate(&root).is_none());
        let _ = fs::remove_dir_all(&root);
    }
}
