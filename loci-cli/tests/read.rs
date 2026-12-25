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
