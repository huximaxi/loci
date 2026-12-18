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
