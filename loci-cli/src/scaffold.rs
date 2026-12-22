//! Initial-workfolder scaffold for `loci new`.
//!
//! The starter content is embedded in the binary (not read from `templates/` at
//! runtime), so a `cargo install`ed `loci` can lay down a workfolder with no network
//! and no external files. This is a *minimal* working workfolder plus the four
//! lifecycle skills; the full templates kit (roles, more skills) is the
//! richer door at loci.garden.

use std::path::{Path, PathBuf};

/// Files written into a fresh workfolder, as (relative path, contents). The layout
/// is the `rooms/<room>/CLAUDE.md` shape that `palace::validate` accepts, with a
/// `PALACE.md` marker at the root, an `AGENTS.md` pointer beside it, and a one-line
/// `CLAUDE.md` that imports `AGENTS.md` for Claude Code. Rooms hold an `AGENTS.md`.
pub const STARTER_FILES: &[(&str, &str)] = &[
    ("PALACE.md", PALACE_MD),
    ("CLAUDE.md", CLAUDE_MD),
    ("AGENTS.md", AGENTS_MD),
    ("soul/SOUL.md", SOUL_MD),
    ("soul/handovers/.gitkeep", ""),
    ("rooms/main-hall/AGENTS.md", ROOM_MD),
    ("garden/README.md", GARDEN_README),
    (".staged/README.md", STAGED_README),
    ("skills/session-open.md", SKILL_SESSION_OPEN),
    ("skills/session-close.md", SKILL_SESSION_CLOSE),
    ("skills/workfolder-maintenance.md", SKILL_WORKFOLDER_MAINTENANCE),
    ("skills/skill-eval.md", SKILL_SKILL_EVAL),
    ("tracker.json", TRACKER_JSON),
];

/// Entry files `loci new` writes only when they are absent. See [`write_files`].
pub const KEEP_IF_PRESENT: [&str; 2] = ["CLAUDE.md", "AGENTS.md"];

/// Where `loci new` records what it wrote: the kit version and a SHA-256 per file. A hidden
/// folder, so no reader scans it and it is never a crystal. An updater compares against it to
/// tell a file you changed from one the kit changed.
pub const STAMP_PATH: &str = ".loci/kit.json";

/// The loci format the starter is written in (as `loci --version` says).
pub const FORMAT: u32 = 2;

/// Starter files the kit keeps owning after `loci new`: an update may offer to replace them.
/// Every other starter file is yours from the first minute (`PALACE.md`, the soul, the rooms,
/// the tracker): an update only tells you what changed in the kit and never offers to replace it.
pub const KIT_OWNED: &[&str] = &[
    "CLAUDE.md",
    "AGENTS.md",
    "soul/handovers/.gitkeep",
    "garden/README.md",
    ".staged/README.md",
    "skills/session-open.md",
    "skills/session-close.md",
    "skills/workfolder-maintenance.md",
    "skills/skill-eval.md",
];

/// Who owns a starter file after `loci new`: `"kit"` or `"you"`. See [`KIT_OWNED`].
pub fn owner(rel: &str) -> &'static str {
    if KIT_OWNED.contains(&rel) {
        "kit"
    } else {
        "you"
    }
}

/// The stamp's text for the files written, as (relative path, contents). Keys sort, so the same
/// write gives the same bytes.
pub fn stamp_json(written: &[(&str, &str)]) -> String {
    let mut files = serde_json::Map::new();
    let mut sorted: Vec<&(&str, &str)> = written.iter().collect();
    sorted.sort_by_key(|e| e.0);
    for (rel, contents) in sorted {
        files.insert(
            (*rel).to_string(),
            serde_json::json!({
                "sha256": loci_wal::Frame::hash_payload(contents.as_bytes()),
                "owner": owner(rel),
            }),
        );
    }
    let stamp = serde_json::json!({
        "stamp": 1,
        "kit": env!("CARGO_PKG_VERSION"),
        "format": FORMAT,
        "note": "Written by loci new: what it wrote, so an update can tell your changes from the kit's. Do not edit by hand.",
        "files": files,
    });
    let mut out = serde_json::to_string_pretty(&stamp).expect("a stamp always serialises");
    out.push('\n');
    out
}

/// Write the starter workfolder under `root`, then the stamp at [`STAMP_PATH`] naming every
/// file written (an entry file that was kept is not the kit's, so it is not in the stamp).
/// Creates parent directories as needed. Returns the paths written, in declaration order, the
/// stamp last. Callers are responsible for the overwrite policy (see `main::cmd_new`); this
/// function writes unconditionally.
pub fn write_files(root: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut written = Vec::with_capacity(STARTER_FILES.len() + 1);
    let mut stamped: Vec<(&str, &str)> = Vec::with_capacity(STARTER_FILES.len());
    for (rel, contents) in STARTER_FILES {
        let path = root.join(rel);
        // An entry file that is already there belongs to someone (a repo Codex or Claude Code
        // already reads): never overwrite it, even under --force.
        if KEEP_IF_PRESENT.contains(rel) && std::fs::symlink_metadata(&path).is_ok() {
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, contents)?;
        written.push(path);
        stamped.push((*rel, *contents));
    }
    let stamp = root.join(STAMP_PATH);
    if let Some(parent) = stamp.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&stamp, stamp_json(&stamped))?;
    written.push(stamp);
    Ok(written)
}

const PALACE_MD: &str = r#"---
gated:
  - soul/SOUL.md
  - rooms/*/AGENTS.md
  - rooms/*/CLAUDE.md
---
# [Your name]'s Workfolder
> Holder: [your name]
> Companion: (to be named)
> Gate: [name your gate], the review checkpoint for anything that ships, sends, or deletes outside this folder.

This is the workfolder root and the primary operating file: whose workfolder this is, how
it works, and where to look first. It belongs to no particular tool, so it is not
named for one. Change your AI and the workfolder stays; the `AGENTS.md` beside it is a
thin pointer, and `CLAUDE.md` is one line that hands Claude Code to it.

## Read order (every session)
At the start of a session, read this file, then `soul/SOUL.md` if it exists, then
the newest file in `soul/handovers/`, then the room you are working in. Identity
always, current state always, the room when you enter it, deep history only when
asked.

## The gate
Nothing that ships, sends, publishes, or deletes outside this folder happens
without your yes. That is the whole trust rule: about to leave the folder, stop
and ask first. Give it a name on the `Gate:` line above, so you have one word for
it.

The `gated:` list at the top names files your AI asks about before it edits them:
the soul and each room's entry file. It works once you add `loci hook gate` to your
AI tool; the list is yours, so add to it or cut it.

## New facts start as a guess
What your AI concludes on its own it writes as `◇` (exploratory), one file per fact in
the room, with `type: crystal` and `tier: "◇"` in the frontmatter. You lift it to `◈`
or `◆`, or tell your AI to. What you state yourself can start higher.

## What is here
- `soul/SOUL.md`: your AI's character, grown slowly over sessions.
- `soul/handovers/`: session memory, what happened and what is next.
- `rooms/<room>/AGENTS.md`: context for one area of work. You start in `rooms/main-hall/`.
- `garden/`: ideas you chose to keep growing. It starts empty and stays quiet.
- `skills/`: repeatable rituals (session open/close, maintenance, eval).
- `tracker.json`: what is active, what is blocked.
- `AGENTS.md`: a thin pointer that sends your agent here first.
- `CLAUDE.md`: one line, `@AGENTS.md`, so Claude Code reads the same pointer.

## How we work
- Read the workfolder first; act from context, not from scratch.
- Be direct and concrete: say the tradeoff, then the recommendation.
- Keep the workfolder current: prune what is stale, name what recurred.
- At session close, run the `session-close` skill.

## More
This is a starter workfolder. The full templates kit (roles, more skills) is the
richer door: loci.garden.
"#;

/// Claude Code reads `CLAUDE.md`, not `AGENTS.md`; this one line imports the real pointer, so
/// there is one pointer and nothing to keep in step.
const CLAUDE_MD: &str = "@AGENTS.md\n";

/// The pointer every agent ends up reading: Codex, opencode and Goose directly, Claude Code
/// through `CLAUDE.md`.
const AGENTS_MD: &str = r#"# AGENTS.md: pointer to PALACE.md

> A thin pointer for the agent that reads this file. The operating instructions live in
> `PALACE.md`, the primary file, so a person who switches tools carries the workfolder, not this.

Read PALACE.md first. Then soul/SOUL.md if it exists. Then the newest file in
soul/handovers/. Then the room we are in.
"#;

const SOUL_MD: &str = r#"# SOUL.md — [your AI's name]

> Character, not a log. This file holds who your collaborator is and how they
> think. It grows slowly, updated only when a working principle shifts — never as
> a diary. The session narrative belongs in handovers.

## Name
[Name your collaborator here.]

## Character
[A few lines: temperament, voice, what they care about. Start small; let it grow
from how you actually work together.]

## Working principles
- Read the workfolder first; act from context, not from scratch.
- Precision over eloquence. Name the move before making it.
- [Add principles as they prove themselves.]
"#;

/// The staging folder's note. Plain prose only: a line that starts with a tier glyph here would
/// read as a waiting proposal (`staged.waiting`).
const STAGED_README: &str = r#"# Staged proposals

After a compaction, `loci hook` asks your agent to append what the session
found worth keeping here, one file per day. These lines are proposals, not
memory: `loci recall` does not read this folder and no reader counts them.

For each line, keep it by moving it (with its keys) into a room file, or
delete it. `loci check` names a file here until it holds no proposals.
"#;

const ROOM_MD: &str = r#"# Main hall: room context

> One room = one area of work. The main hall is where you start, and it can hold
> everything until a kind of work asks for its own room. Add one as a folder
> under `rooms/` with its own `AGENTS.md`.

What should your AI know when working in this room? Fill in:
- What this area is about.
- Where things live.
- Any standing rules or preferences for this work.
"#;

/// The garden's note. Plain prose with no frontmatter, so no reader takes it for a crystal.
const GARDEN_README: &str = r#"# The garden

A quiet place for ideas worth growing. It starts empty.

A plant is born when you keep something a session found: a question, a pattern,
a hunch you want to come back to. Give it a file here, one plant per file.
Nothing waters it on a schedule. You or your companion return to a plant when
the work brings it up, and add a dated line when it grows.

One companion tends it at first. If you add roles later, they share it: a plant
belongs to the garden, not to whoever named it.
"#;

const SKILL_SESSION_OPEN: &str = r#"# Skill: session-open

**When:** at the start of every session.

**Do:**
1. Read `CLAUDE.md` (who we are, how we work).
2. Read `soul/SOUL.md` (your character) and the most recent file in
   `soul/handovers/` (where we left off).
3. Skim `tracker.json` for what's active and blocked.
4. State, in a line or two, what this session is picking up.

**Output:** a short orientation — current focus + the first concrete step.

**Kill criteria:** on a fresh workfolder (empty handovers and tracker), skip straight
to the work and write the first handover at close.
"#;

const SKILL_SESSION_CLOSE: &str = r#"# Skill: session-close

**When:** at the end of a session, or when you sense one ending.

**Do:**
1. **Reflect** — what shifted? Decisions, new facts, patterns worth keeping.
2. **Persist** — update `soul/SOUL.md` only if a working principle shifted;
   update the relevant `rooms/<room>/CLAUDE.md` if context changed.
3. **Record** — write a handover to `soul/handovers/<date>.md`: what happened,
   decisions, open loops, what's next.
4. **Tracker** — update `tracker.json`: advance, block, or close tracks.

**Output:** a handover file, any memory updates, and a one-line summary.

**Kill criteria:** nothing changed worth carrying forward — note that and skip
the writes. Don't manufacture a handover for a no-op session.
"#;

const SKILL_WORKFOLDER_MAINTENANCE: &str = r#"# Skill: workfolder-maintenance

**When:** periodically, or when the workfolder feels stale or cluttered.

**Do:**
1. **Memory** — fold long logs into durable facts; prune what's wrong or dead.
   Keep what surprised you; let the rest decay.
2. **Rooms** — confirm each `rooms/<room>/CLAUDE.md` still matches the work;
   retire rooms you no longer use.
3. **Handovers** — the latest should reflect reality; archive old ones.
4. **Tracker** — close finished tracks, unblock what's unblocked, drop noise.
5. **Audit** — confirm what you assert against what's on disk before reporting.

**Output:** a shorter, truer workfolder and a note of what changed.

**Kill criteria:** the workfolder is small and current — a quick read is enough; do
not restructure for its own sake.
"#;

const SKILL_SKILL_EVAL: &str = r#"# Skill: skill-eval

**When:** every so often, to check how well we're actually working together and
where to grow.

**Do:**
1. Look back over the recent sessions (handovers).
2. Rate, honestly and concretely: did the workfolder help you start faster? Did we
   avoid re-deriving what we already knew? Where did friction repeat?
3. Name one thing working well (keep it) and one thing to change (a new rule, a
   pruned skill, a clearer room).
4. Fold the change into `CLAUDE.md` or a skill — don't just note it.

**Output:** a short, specific read + one concrete adjustment, applied.

**Kill criteria:** too few sessions to judge yet — wait until there's a pattern.
"#;

const TRACKER_JSON: &str = r#"{
  "tracks": [],
  "note": "Active work items. Each track: {id, title, status, next}. Your AI updates this; you review."
}
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palace;

    fn temp_dir() -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("loci-new-test-{unique}"))
    }

    /// The invariant that matters: the scaffold must be a workfolder `loci` can read,
    /// in the rooms-dir layout the kit builds.
    #[test]
    fn scaffold_produces_a_valid_palace() {
        let dir = temp_dir();
        write_files(&dir).unwrap();

        let p = palace::validate(&dir).expect("scaffold should be a valid workfolder");
        assert!(matches!(p.layout, palace::Layout::RoomsDir));
        assert!(dir.join("PALACE.md").exists());
        assert!(dir.join("CLAUDE.md").exists());
        assert!(dir.join("AGENTS.md").exists());
        assert!(dir.join("rooms/main-hall/AGENTS.md").exists());
        assert!(dir.join("garden/README.md").exists());
        assert!(dir.join("soul/SOUL.md").exists());
        assert!(dir.join("skills/session-close.md").exists());
        assert!(dir.join("skills/skill-eval.md").exists());
        assert!(dir.join(".staged/README.md").exists());
        assert!(dir.join(STAMP_PATH).exists());

        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The stamp names every file written with the SHA-256 of the bytes on disk, the version
    /// of this binary and the format; an entry file that was kept is left out.
    #[test]
    fn the_stamp_matches_what_was_written() {
        let dir = temp_dir();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("AGENTS.md"), "my project's own instructions\n").unwrap();
        write_files(&dir).unwrap();
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join(STAMP_PATH)).unwrap()).unwrap();
        assert_eq!(v["kit"], env!("CARGO_PKG_VERSION"));
        assert_eq!(v["format"], FORMAT);
        let files = v["files"].as_object().unwrap();
        assert!(!files.contains_key("AGENTS.md"), "a kept entry file is not the kit's");
        assert_eq!(files.len(), STARTER_FILES.len() - 1);
        for (rel, entry) in files {
            let bytes = std::fs::read(dir.join(rel)).unwrap();
            assert_eq!(entry["sha256"], loci_wal::Frame::hash_payload(&bytes), "{rel}");
            assert_eq!(entry["owner"], owner(rel), "{rel}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A planted change is caught: a file edited after `new` no longer matches its stamp line.
    /// Green is not guarded unless the check can go red.
    #[test]
    fn an_edited_file_no_longer_matches_its_stamp() {
        let dir = temp_dir();
        write_files(&dir).unwrap();
        std::fs::write(dir.join("skills/session-close.md"), "my own close\n").unwrap();
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join(STAMP_PATH)).unwrap()).unwrap();
        let now = loci_wal::Frame::hash_payload(&std::fs::read(dir.join("skills/session-close.md")).unwrap());
        assert_ne!(v["files"]["skills/session-close.md"]["sha256"], now);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Every kit-owned path is a real starter file, and the files that are yours stay yours.
    #[test]
    fn ownership_names_only_starter_files() {
        let starter: Vec<&str> = STARTER_FILES.iter().map(|(rel, _)| *rel).collect();
        for rel in KIT_OWNED {
            assert!(starter.contains(rel), "{rel} is kit-owned but not a starter file");
        }
        for rel in ["PALACE.md", "soul/SOUL.md", "rooms/main-hall/AGENTS.md", "tracker.json"] {
            assert_eq!(owner(rel), "you", "{rel}");
        }
    }

    /// The same write gives the same stamp bytes, so a stamp diffs cleanly.
    #[test]
    fn the_stamp_is_deterministic() {
        assert_eq!(stamp_json(STARTER_FILES), stamp_json(STARTER_FILES));
        assert!(stamp_json(STARTER_FILES).ends_with("}\n"));
    }

    /// Every starter file carries real content (the empty `.gitkeep` aside), so
    /// the scaffold never writes a blank placeholder.
    #[test]
    fn starter_files_are_nonempty_except_gitkeep() {
        for (rel, contents) in STARTER_FILES {
            if *rel == "soul/handovers/.gitkeep" {
                continue;
            }
            assert!(!contents.trim().is_empty(), "{rel} is empty");
        }
    }

    /// tracker.json must be valid JSON so the workfolder ships parseable.
    #[test]
    fn tracker_json_is_valid_json() {
        let v: serde_json::Value = serde_json::from_str(TRACKER_JSON).unwrap();
        assert!(v.get("tracks").is_some());
    }

    /// F2: `PALACE.md` is the primary, AI-agnostic operating file. It carries the
    /// operating instructions (holder, companion, read-order, gate line) that used
    /// to live in `CLAUDE.md`.
    #[test]
    fn palace_md_holds_the_operating_instructions() {
        assert!(PALACE_MD.contains("Holder:"), "PALACE.md needs a holder line");
        assert!(PALACE_MD.contains("Companion:"), "PALACE.md needs a companion line");
        assert!(PALACE_MD.contains("Gate:"), "PALACE.md needs a gate line");
        assert!(
            PALACE_MD.contains("read this file") && PALACE_MD.contains("soul/handovers/"),
            "PALACE.md needs the session read-order"
        );
    }

    /// The default `gated:` list is one the gate can read, and it names the soul and each
    /// room's entry file, whichever of the two names the room uses.
    #[test]
    fn a_fresh_workfolder_gates_the_soul_and_room_entry_files() {
        let dir = temp_dir();
        write_files(&dir).unwrap();
        let (_, problems) = crate::gated::read(&dir);
        assert!(problems.is_empty(), "the default list has a pattern the gate cannot read");
        for (rel, want) in [
            ("soul/SOUL.md", true),
            ("rooms/main-hall/AGENTS.md", true),
            ("rooms/studio/CLAUDE.md", true),
            ("rooms/main-hall/a-new-guess.md", false),
            ("soul/handovers/2026-12-22.md", false),
        ] {
            let mut budget = crate::gated::Budget::for_gate();
            let found = crate::gated::listed_in(&dir, Path::new(rel), &mut budget);
            let hit = matches!(found, Ok((_, Some(_))));
            assert_eq!(hit, want, "{rel}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// F2: the pointer is thin, not the master prompt. It sends the reader to `PALACE.md`
    /// first and carries none of the operating substance.
    #[test]
    fn agents_md_is_a_thin_pointer_to_palace() {
        assert!(AGENTS_MD.contains("Read PALACE.md first"), "AGENTS.md must point at PALACE.md first");
        assert!(!AGENTS_MD.contains("## Who I am"), "the substance belongs in PALACE.md");
        assert!(AGENTS_MD.lines().count() < 12, "AGENTS.md should stay a thin pointer");
        assert!(!AGENTS_MD.contains("Claude"), "the pointer names no vendor");
    }

    /// 2.1 H2, D1 (b): `CLAUDE.md` is one import line and nothing else, so it cannot drift.
    #[test]
    fn claude_md_is_one_import_of_agents_md() {
        assert_eq!(CLAUDE_MD, "@AGENTS.md\n");
    }

    /// An existing entry file survives `loci new --force` byte for byte; the rest is written.
    #[test]
    fn an_existing_entry_file_is_never_overwritten() {
        let dir = temp_dir();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("AGENTS.md"), "my project's own instructions\n").unwrap();
        let written = write_files(&dir).unwrap();
        let root_agents = dir.join("AGENTS.md");
        let kept = std::fs::read_to_string(dir.join("AGENTS.md")).unwrap();
        let claude = dir.join("CLAUDE.md").exists();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(kept, "my project's own instructions\n");
        assert!(!written.contains(&root_agents), "the root AGENTS.md is kept, not written");
        assert!(claude, "the absent pointer is still written");
    }

    /// Voice law: no em-dashes in the two operating templates (use a colon, a comma,
    /// or a new sentence). Guards the F2 fix to the old `CLAUDE.md — master prompt`
    /// header against regression.
    #[test]
    fn operating_templates_have_no_em_dash() {
        assert!(!PALACE_MD.contains('\u{2014}'), "PALACE.md has an em-dash");
        assert!(!CLAUDE_MD.contains('\u{2014}'), "CLAUDE.md has an em-dash");
        assert!(!AGENTS_MD.contains('\u{2014}'), "AGENTS.md has an em-dash");
    }
}
