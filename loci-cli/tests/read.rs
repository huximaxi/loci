//! `loci read` finds every file crystal `loci crystals` lists, the root `garden/` included.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_loci");

fn scratch(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("loci-read-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn read(root: &PathBuf, slug: &str) -> (Option<i32>, String) {
    let o = Command::new(BIN)
        .args(["read", slug, "--workfolder"])
        .arg(root)
        .env_remove("LOCI_WORKFOLDER")
        .env_remove("LOCI_PALACE")
        .env("HOME", root)
        .output()
        .unwrap();
    (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned())
}

#[test]
fn a_garden_crystal_reads_by_its_slug() {
    let root = scratch("garden");
    fs::write(root.join("PALACE.md"), "# w\n").unwrap();
    fs::create_dir_all(root.join("rooms/work")).unwrap();
    fs::write(root.join("rooms/work/AGENTS.md"), "# work\n").unwrap();
    fs::create_dir_all(root.join("garden")).unwrap();
    fs::write(
        root.join("garden/first-crystal.md"),
        "---\ntype: crystal\ntier: \"◇\"\n---\n# First crystal\nA hypothesis worth watering.\n",
    )
    .unwrap();
    let (code, out) = read(&root, "first-crystal");
    let (room_code, _) = read(&root, "no-such-slug");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("A hypothesis worth watering."), "{out}");
    assert_eq!(room_code, Some(2));
}

/// A slug a room already has keeps resolving to the room's file, as before `garden/` was read.
#[test]
fn a_room_crystal_wins_over_a_garden_one_with_the_same_slug() {
    let root = scratch("both");
    fs::write(root.join("PALACE.md"), "# w\n").unwrap();
    fs::create_dir_all(root.join("rooms/work")).unwrap();
    fs::write(root.join("rooms/work/AGENTS.md"), "# work\n").unwrap();
    fs::write(root.join("rooms/work/same.md"), "# Room one\nfrom the room\n").unwrap();
    fs::create_dir_all(root.join("garden")).unwrap();
    fs::write(root.join("garden/same.md"), "# Garden one\nfrom the garden\n").unwrap();
    let (code, out) = read(&root, "same");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("from the room"), "{out}");
}

/// A `names:` list adds a folder for `loci handover` and `loci check`; without one neither says a
/// word about it; a link that leads out, or to the root, is refused out loud by both.
#[cfg(unix)]
#[test]
fn a_names_list_adds_a_folder_inside_the_workfolder() {
    let root = scratch("names");
    fs::create_dir_all(root.join("work")).unwrap();
    fs::create_dir(root.join("notes")).unwrap();
    fs::write(root.join("work/AGENTS.md"), "---\ntype: anchor\n---\n2026-11-01: a draft went out to Bo\n").unwrap();
    fs::write(root.join("notes/2026-11-20.md"), "from notes\n").unwrap();
    let elsewhere = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/check/names.folder/clean/notes");
    for (to, link) in [("notes", "log"), (elsewhere, "out"), (".", "self"), ("PALACE.md", "CLAUDE.md"),
        ("../out/2026-11-20.md", "notes/2026-11-22.md"), ("nowhere", "notes/2026-11-21.md")] {
        std::os::unix::fs::symlink(to, root.join(link)).unwrap();
    }
    let run = |args: &[&str]| {
        let o = Command::new(BIN).args(args).arg("--workfolder").arg(&root).env("HOME", &root).output().unwrap();
        [o.stdout, o.stderr].map(|b| String::from_utf8_lossy(&b).into_owned())
    };
    for (list, found, names) in [
        ("title: a", false, "null"),
        ("names:\n  handovers: notes/", true, r#"{"handovers":"notes"}"#),
        ("names:\n  handovers: log", true, r#"{"handovers":"log"}"#),
        ("names:\n  handovers: out", false, "{}"),
        ("names:\n  handovers: self", false, "{}"), ("names:\n  handovers: work/../notes", false, "{}"),
    ] {
        fs::write(root.join("PALACE.md"), format!("---\n{list}\n---\n# w\n")).unwrap();
        let [out, err] = run(&["handover"]);
        let json = &run(&["check", "--json", "--as-of", "2026-11-24"])[0];
        let report: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(out, if found { "from notes\n" } else { "" }, "{list}");
        assert_eq!(report["names"].to_string(), names, "{list}");
        assert_eq!(json.contains("\"names"), names != "null", "{list}: {json}");
        let said = [err.starts_with("loci: PALACE.md:3: "), report["findings"].to_string().contains("names.folder")];
        assert_eq!(said, [names == "{}"; 2], "{list}: {err}");
        assert_eq!(json.contains("latest handover (2026-11-20)"), found, "{list}: {json}");
    }
    let _ = fs::remove_dir_all(&root);
}

/// A workfolder that came from someone else: a room and one good handover, and beside the root a
/// folder with a secret in it. Returns the folder that holds both.
#[cfg(unix)]
fn from_someone_else(name: &str) -> PathBuf {
    let top = scratch(name);
    for dir in ["w/rooms/work", "w/handovers", "outside"] {
        fs::create_dir_all(top.join(dir)).unwrap();
    }
    fs::write(top.join("w/PALACE.md"), "# w\n").unwrap();
    fs::write(top.join("w/rooms/work/AGENTS.md"), "---\ntype: anchor\n---\n2026-11-01: a draft went out to Bo\n").unwrap();
    fs::write(top.join("outside/HANDOVER-2026-11-22.md"), "SECRET\n").unwrap();
    let good = top.join("w/handovers/2026-11-20.md");
    fs::write(&good, "good\n").unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    fs::File::options().write(true).open(&good).unwrap().set_modified(old).unwrap();
    top
}

/// Runs a command on `top/w`: exit code, stdout, stderr. One that hangs is stopped after 10 seconds
/// and has no exit code.
#[cfg(unix)]
fn run_on(top: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
    let mut child = Command::new(BIN)
        .args(args)
        .arg("--workfolder")
        .arg(top.join("w"))
        .env("HOME", top)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    for _ in 0..100 {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let _ = child.kill();
    let o = child.wait_with_output().unwrap();
    let [out, err] = [o.stdout, o.stderr].map(|b| String::from_utf8_lossy(&b).into_owned());
    (o.status.code(), out, err)
}

/// A linked file or folder that leads out is neither printed nor dated; a link inside still counts.
#[cfg(unix)]
#[test]
fn a_handover_link_that_leads_out_is_skipped_and_said() {
    use std::os::unix::fs::symlink;
    for (link, to) in [
        ("handovers/2026-11-22.md", "../../outside/HANDOVER-2026-11-22.md"),
        ("handovers/more", "../../outside"),
        ("rooms/work/HANDOVER-2026-11-22.md", "../../../outside/HANDOVER-2026-11-22.md"),
    ] {
        let top = from_someone_else("leads-out");
        symlink(to, top.join("w").join(link)).unwrap();
        let said = format!("loci: {link} is a link that leads out of the workfolder. It is skipped.\n");
        assert_eq!(run_on(&top, &["handover"]), (Some(0), "good\n".into(), said), "{link}");
        let (_, out, err) = run_on(&top, &["check", "--as-of", "2026-11-24"]);
        assert!(out.contains("latest handover (2026-11-20)"), "{link}: {out}");
        assert!(err.starts_with(&format!("loci: {link}")) && err.lines().count() == 1, "{link}: {err}");
        let _ = fs::remove_dir_all(&top);
    }
    // The usual folder is itself the link: nothing is left to print.
    let top = from_someone_else("leads-out");
    fs::remove_dir_all(top.join("w/handovers")).unwrap();
    symlink("../outside", top.join("w/handovers")).unwrap();
    let (code, out, err) = run_on(&top, &["handover"]);
    assert_eq!((code, out.as_str()), (Some(2), ""), "{err}");
    assert!(err.starts_with("loci: handovers is a link that leads out"), "{err}");
    // A link to a file or a folder inside the workfolder is followed, and nothing is said.
    fs::remove_file(top.join("w/handovers")).unwrap();
    fs::create_dir_all(top.join("w/kept")).unwrap();
    fs::write(top.join("w/kept/2026-11-23.md"), "kept\n").unwrap();
    symlink("kept", top.join("w/handovers")).unwrap();
    assert_eq!(run_on(&top, &["handover"]), (Some(0), "kept\n".into(), String::new()));
    fs::remove_file(top.join("w/handovers")).unwrap();
    symlink("kept/2026-11-23.md", top.join("w/HANDOVER.md")).unwrap();
    assert_eq!(run_on(&top, &["handover"]), (Some(0), "kept\n".into(), String::new()));
    let _ = fs::remove_dir_all(&top);
}

/// A `_palace/` at the root may be a link to a folder elsewhere: its handovers count, and where it leads
/// is said, cleaned. A link out from inside that folder, or a `_palace` deeper down, is still skipped.
#[cfg(unix)]
#[test]
fn a_palace_folder_that_is_a_link_is_followed_and_said() {
    use std::os::unix::fs::symlink;
    let top = from_someone_else("palace-link");
    let garden = top.join("gar\u{1b}den");
    fs::create_dir_all(garden.join("handovers")).unwrap();
    fs::write(garden.join("handovers/2026-11-21.md"), "garden\n").unwrap();
    fs::rename(top.join("w/rooms/work"), garden.join("work")).unwrap();
    symlink(&garden, top.join("w/_palace")).unwrap();
    let real = fs::canonicalize(&garden).unwrap().display().to_string().replace('\u{1b}', " ");
    let said = format!("loci: _palace is a link that leads out of the workfolder, to {real}. It is followed.\n");
    let agrees = |skipped: &str, check_says: usize| {
        let want = (Some(0), "garden\n".into(), format!("{said}{skipped}"));
        assert_eq!(run_on(&top, &["handover"]), want);
        let (_, out, err) = run_on(&top, &["check", "--as-of", "2026-11-24"]);
        assert!(out.contains("latest handover (2026-11-21)"), "{out}");
        assert_eq!(err.lines().count(), check_says, "{err}");
    };
    agrees("", 0);
    let skip = |link: &str| format!("loci: {link} is a link that leads out of the workfolder. It is skipped.\n");
    symlink(&garden, top.join("w/handovers/_palace")).unwrap();
    symlink(garden.join("handovers/2026-11-21.md"), top.join("w/HANDOVER.md")).unwrap();
    agrees(&(skip("HANDOVER.md") + &skip("handovers/_palace")), 0);
    fs::remove_file(top.join("w/HANDOVER.md")).unwrap();
    fs::remove_file(top.join("w/handovers/_palace")).unwrap();
    symlink(top.join("outside/HANDOVER-2026-11-22.md"), garden.join("handovers/2026-11-22.md")).unwrap();
    symlink(top.join("outside"), garden.join("more")).unwrap();
    agrees(&(skip("_palace/handovers/2026-11-22.md") + &skip("_palace/more")), 1);
    let _ = fs::remove_dir_all(&top);
}

/// One broken link does not take the other handovers with it. Its name cannot write to the terminal.
#[cfg(unix)]
#[test]
fn a_broken_handover_link_is_skipped_and_said() {
    let top = from_someone_else("broken");
    std::os::unix::fs::symlink("nowhere", top.join("w/handovers/\u{1b}[2J.md")).unwrap();
    let said = "loci: handovers/ [2J.md is a broken link. It is skipped.\n";
    assert_eq!(run_on(&top, &["handover"]), (Some(0), "good\n".into(), said.into()));
    let _ = fs::remove_dir_all(&top);
}

/// A named pipe is never opened: reading one waits for a writer that does not come. The same holds in
/// a folder the `names:` list gives.
#[cfg(unix)]
#[test]
fn a_named_pipe_is_not_a_handover() {
    let top = from_someone_else("pipe");
    fs::write(top.join("w/PALACE.md"), "---\nnames:\n  handovers: notes\n---\n# w\n").unwrap();
    fs::create_dir(top.join("w/notes")).unwrap();
    for pipe in ["handovers/2026-11-23.md", "notes/2026-11-23.md"] {
        let made = Command::new("mkfifo").arg(top.join("w").join(pipe)).status().unwrap();
        assert!(made.success());
        let said = format!("loci: {pipe} is not a regular file. It is skipped.\n");
        assert_eq!(run_on(&top, &["handover"]), (Some(0), "good\n".into(), said), "{pipe}");
        fs::remove_file(top.join("w").join(pipe)).unwrap();
    }
    let _ = fs::remove_dir_all(&top);
}

/// `loci read` never opens a named pipe, and a broken link is named; a good file in another room
/// with the same slug is still read.
#[cfg(unix)]
#[test]
fn read_skips_a_broken_link_and_a_named_pipe_and_says_so() {
    let top = from_someone_else("read-skips");
    let work = top.join("w/rooms/work");
    std::os::unix::fs::symlink("nowhere", work.join("gone.md")).unwrap();
    assert!(Command::new("mkfifo").arg(work.join("pipe.md")).status().unwrap().success());
    for (slug, why) in [("gone", "is a broken link"), ("pipe", "is not a regular file")] {
        let said = format!("loci: rooms/work/{slug}.md {why}. It is skipped.\n");
        let none = format!("{said}loci: no crystal with slug '{slug}'\n");
        assert_eq!(run_on(&top, &["read", slug]), (Some(2), String::new(), none));
        fs::create_dir_all(top.join("w/rooms/zoo")).unwrap();
        fs::write(top.join("w/rooms/zoo/AGENTS.md"), "# zoo\n").unwrap();
        fs::write(top.join("w/rooms/zoo").join(format!("{slug}.md")), "kept\n").unwrap();
        assert_eq!(run_on(&top, &["read", slug]), (Some(0), "kept\n".into(), said));
    }
    let _ = fs::remove_dir_all(&top);
}

/// Links that lead back up, or to each other, end: each folder is searched once.
#[cfg(unix)]
#[test]
fn links_that_loop_do_not_hang_a_command() {
    let top = from_someone_else("loops");
    let work = top.join("w/rooms/work");
    fs::write(work.join("note.md"), "a note\n").unwrap();
    for (to, link) in [(".", "a"), (".", "b"), ("..", "c"), ("../../handovers", "d")] {
        std::os::unix::fs::symlink(to, work.join(link)).unwrap();
    }
    std::os::unix::fs::symlink("../rooms/work", top.join("w/handovers/e")).unwrap();
    for (args, want) in [
        (vec!["handover"], "good\n"),
        (vec!["read", "note"], "a note\n"),
        (vec!["status"], "files      : 3 .md files\n"),
        (vec!["crystals", "--json"], "\"note\""),
    ] {
        let (code, out, err) = run_on(&top, &args);
        assert_eq!((code, err.as_str()), (Some(0), ""), "{args:?}");
        assert!(out.contains(want), "{args:?}: {out}");
    }
    let _ = fs::remove_dir_all(&top);
}
