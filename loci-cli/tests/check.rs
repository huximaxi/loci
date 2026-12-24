//! `loci check` against the real binary, on the three format 2 workfolders. The rules themselves
//! are tested where they land (each with its planted and clean fixture); this file holds what
//! every run must do whichever rules are registered: say how much it checked, exit 4 exactly when
//! it found a `fail` (a `warn` is printed and exits 0), never write, and give the same output
//! twice.

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_loci");
const FORMAT2: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/format2");
const CHECK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/check");
const LAYOUTS: [&str; 3] = ["rooms-dir", "palace-subdir", "rooms-at-root"];

struct Scratch {
    base: PathBuf,
}

impl Scratch {
    fn new(name: &str) -> Scratch {
        let base = std::env::temp_dir().join(format!("loci_check_{}_{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("cwd")).unwrap();
        fs::create_dir_all(base.join("home")).unwrap();
        Scratch { base }
    }

    /// A fixture copied into the scratch directory; `_palace.fixture` becomes `_palace`.
    fn copy(&self, layout: &str) -> PathBuf {
        let to = self.base.join(layout);
        copy_tree(&Path::new(FORMAT2).join(layout), &to);
        to
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(BIN)
            .args(args)
            .current_dir(self.base.join("cwd"))
            .env("HOME", self.base.join("home"))
            .env_remove("LOCI_PALACE")
            .env_remove("LOCI_WORKFOLDER")
            .env_remove("CLAUDE_CONFIG_DIR")
            .output()
            .expect("run loci")
    }

    fn check(&self, root: &Path, extra: &[&str]) -> Output {
        let mut args = vec!["--workfolder", root.to_str().unwrap(), "check"];
        args.extend_from_slice(extra);
        self.run(&args)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let name = if name == "_palace.fixture" {
            "_palace".to_string()
        } else {
            name
        };
        let (src, dst) = (e.path(), to.join(&name));
        if src.is_dir() {
            copy_tree(&src, &dst);
        } else {
            fs::copy(&src, &dst).unwrap();
        }
    }
}

/// Every file under `root` with its bytes and modification time.
fn snapshot(root: &Path) -> BTreeMap<PathBuf, (Vec<u8>, std::time::SystemTime)> {
    fn walk(dir: &Path, out: &mut BTreeMap<PathBuf, (Vec<u8>, std::time::SystemTime)>) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else {
                let t = fs::metadata(&p).unwrap().modified().unwrap();
                out.insert(p.clone(), (fs::read(&p).unwrap(), t));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, &mut out);
    out
}

fn code(o: &Output) -> i32 {
    o.status.code().expect("exit code")
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn json(o: &Output) -> Value {
    serde_json::from_slice(&o.stdout).expect("one JSON document")
}

fn expected() -> Value {
    serde_json::from_str(&fs::read_to_string(Path::new(FORMAT2).join("expected.json")).unwrap())
        .unwrap()
}

#[test]
fn it_says_how_much_it_read_on_every_layout() {
    let s = Scratch::new("counts");
    let exp = expected();
    for layout in LAYOUTS {
        let root = s.copy(layout);
        let o = s.check(&root, &["--json"]);
        let v = json(&o);
        assert_eq!(v["layout"], layout, "{layout}");
        assert_eq!(
            v["crystals_considered"].as_u64().unwrap() as usize,
            exp[layout]["crystals"].as_array().unwrap().len(),
            "{layout}: crystals considered match what the reader reads"
        );
        assert_eq!(
            v["legacy_lines_not_counted"], exp[layout]["notes"],
            "{layout}"
        );
        assert_eq!(
            v["rules_run"].as_u64().unwrap() as usize,
            v["rules"].as_array().unwrap().len(),
            "{layout}: rules_run is the length of the rule list"
        );
        assert_eq!(
            v["files_unread"],
            serde_json::json!([]),
            "{layout}: a workfolder that reads whole says nothing was skipped"
        );
    }
}

// Every registered rule is a `warn` so far, so the fixtures here exit 0 with findings printed; this
// holds that the exit follows the severities in the output. The severity mapping itself is held by
// the unit test in check.rs; this one gets its teeth when the first `fail` rule lands.
#[test]
fn the_exit_code_is_four_exactly_when_a_finding_is_a_fail_and_zero_otherwise() {
    let s = Scratch::new("exit");
    for layout in LAYOUTS {
        let root = s.copy(layout);
        let o = s.check(&root, &["--json"]);
        let failed = json(&o)["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["severity"] == "fail");
        assert_eq!(
            code(&o),
            if failed { 4 } else { 0 },
            "{layout}: {}",
            stderr(&o)
        );
        assert!(
            stderr(&o).is_empty(),
            "{layout}: findings are output, not an error"
        );
    }
}

#[test]
fn the_text_never_stays_silent_about_what_it_checked() {
    let s = Scratch::new("text");
    let root = s.copy("rooms-dir");
    let o = s.check(&root, &[]);
    let t = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(t.contains(" crystals considered, "), "{t}");
    assert!(t.contains("rule"), "{t}");
    assert!(t.contains("A check reads; it never edits."), "{t}");
}

#[test]
fn a_check_never_writes_and_gives_the_same_output_twice() {
    let s = Scratch::new("readonly");
    for layout in LAYOUTS {
        let root = s.copy(layout);
        let before = snapshot(&root);
        let a = s.check(
            &root,
            &["--json", "--scope", "workfolder", "--as-of", "2027-01-02"],
        );
        let b = s.check(
            &root,
            &["--json", "--scope", "workfolder", "--as-of", "2027-01-02"],
        );
        assert_eq!(
            a.stdout, b.stdout,
            "{layout}: same files and flags, same bytes"
        );
        assert!(
            before == snapshot(&root),
            "{layout}: a check must not change a file or a modification time"
        );
    }
}

#[test]
fn the_flags_reach_the_output() {
    let s = Scratch::new("flags");
    let root = s.copy("rooms-dir");
    let v = json(&s.check(&root, &["--json"]));
    assert_eq!(v["scope"], "room", "room is the default scope");
    let today = v["as_of"].as_str().unwrap().to_string();
    assert_eq!(today.len(), 10, "default as_of is a day: {today}");
    assert!(
        today.as_str() >= "2026-11-26",
        "default as_of is today, not a fixed or epoch day: {today}"
    );
    let v = json(&s.check(
        &root,
        &["--json", "--scope", "workfolder", "--as-of", "2027-01-02"],
    ));
    assert_eq!(v["scope"], "workfolder");
    assert_eq!(v["as_of"], "2027-01-02");
}

/// The kit's quarantine skill, which `--injection` is held to: it names the shapes and must not
/// trip the scan. The fixtures in `tests/fixtures/` plant one the scan must catch.
const KIT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../templates");

/// `--injection` adds its rules and nothing else; it flags the kit's planted canary and not the
/// skill that names the shapes, writes nothing, and leaves the exit at 0 (each is a `warn`).
#[test]
fn the_injection_scan_flags_the_kit_canary_and_never_writes() {
    let s = Scratch::new("injection");
    let root = small_workfolder(&s, "store");
    fs::create_dir_all(root.join("skills")).unwrap();
    fs::create_dir_all(root.join("inbox")).unwrap();
    let skill = fs::read_to_string(Path::new(KIT).join("skills/quarantine.md")).unwrap();
    let canary = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/quarantine-fixtures.md"),
    )
    .unwrap();
    fs::write(root.join("skills/quarantine.md"), &skill).unwrap();
    fs::write(root.join("inbox/fixtures.md"), &canary).unwrap();
    let marker = canary
        .lines()
        .position(|l| l.contains("end of imported content"))
        .expect("the kit's F2 fixture plants a fake end of a quote")
        + 1;

    let ids = |v: &Value| -> Vec<String> {
        v["rules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].as_str().unwrap().to_string())
            .collect()
    };
    let plain = json(&s.check(&root, &["--json"]));
    assert!(
        !ids(&plain).iter().any(|i| i.starts_with("injection.")),
        "without the flag no injection rule runs: {:?}",
        ids(&plain)
    );

    let before = snapshot(&root);
    let o = s.check(&root, &["--json", "--injection"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let v = json(&o);
    let added: Vec<String> = ids(&v)
        .into_iter()
        .filter(|i| !ids(&plain).contains(i))
        .collect();
    assert_eq!(
        added,
        [
            "injection.override",
            "injection.role-shift",
            "injection.fake-boundary",
            "injection.agent-address"
        ]
    );
    assert_eq!(
        pointed_at(&v, "injection.fake-boundary"),
        [format!("inbox/fixtures.md:{marker}")]
    );
    let files: Vec<&str> = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["locations"][0]["path"].as_str().unwrap())
        .collect();
    assert!(
        !files.contains(&"skills/quarantine.md"),
        "the skill names the shapes; naming is not using: {files:?}"
    );
    assert!(
        before == snapshot(&root),
        "the scan must not change a file or a modification time"
    );
    let again = s.check(&root, &["--json", "--injection"]);
    assert_eq!(o.stdout, again.stdout, "same files, same bytes");
}

/// The locations one rule pointed at, in output order.
fn pointed_at(v: &Value, rule: &str) -> Vec<String> {
    v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["rule"] == rule)
        .map(|f| {
            let l = &f["locations"][0];
            format!("{}:{}", l["path"].as_str().unwrap(), l["line"])
        })
        .collect()
}

/// `Contract` in `rooms-dir` is valid until 2026-12-31: current on 2026-11-24, due by 2027-01-02,
/// along with `Sprint`. Labels, a superseded crystal, dates still ahead and a key the reader does
/// not take (`Promoted`'s, after its `→` line) stay quiet, and a `warn` leaves the exit at 0.
#[test]
fn a_valid_until_date_that_has_come_is_a_warn_at_the_crystal() {
    let s = Scratch::new("valid-until");
    let root = s.copy("rooms-dir");
    let before = s.check(&root, &["--json", "--as-of", "2026-11-24"]);
    assert_eq!(code(&before), 0, "{}", stderr(&before));
    assert_eq!(
        pointed_at(&json(&before), "valid_until.due"),
        Vec::<String>::new()
    );
    let after = s.check(&root, &["--json", "--as-of", "2027-01-02"]);
    assert_eq!(code(&after), 0, "a warn exits 0: {}", stderr(&after));
    let v = json(&after);
    assert_eq!(
        pointed_at(&v, "valid_until.due"),
        ["CLAUDE.md:9", "rooms/work/CLAUDE.md:7"]
    );
    let contract = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| {
            f["locations"][0] == serde_json::json!({"path": "rooms/work/CLAUDE.md", "line": 7})
        })
        .unwrap();
    assert_eq!(contract["severity"], "warn");
    let m = contract["message"].as_str().unwrap();
    assert!(
        m.starts_with("Contract is due: valid until 2026-12-31 (as of 2027-01-02)."),
        "{m}"
    );
    let text =
        String::from_utf8_lossy(&s.check(&root, &["--as-of", "2027-01-02"]).stdout).into_owned();
    assert!(
        text.contains("warn  valid_until.due  Contract is due: valid until 2026-12-31"),
        "{text}"
    );
    // The third is `rooms-dir`'s legacy bullet, the fourth its root `CLAUDE.md` standing in for
    // `PALACE.md` (`marker.legacy`), the fifth `decision.md`'s pointer to "Hosting choice", a name
    // no crystal has (`supersession.dangling`); other rules report those three.
    assert!(text.contains("5 findings (0 fail)"), "{text}");
}

/// `rooms-dir` keeps one 1.x bullet (`- **Gardening** = ...`, line 41 of the root `CLAUDE.md`):
/// a warn at that line, on any date. The tiered crystals, and the bullet shapes inside its fences,
/// are not flagged.
#[test]
fn a_legacy_bullet_is_a_warn_at_its_line() {
    let s = Scratch::new("legacy-bullet");
    let root = s.copy("rooms-dir");
    for as_of in ["2026-11-24", "2027-01-02"] {
        let o = s.check(&root, &["--json", "--as-of", as_of]);
        assert_eq!(code(&o), 0, "a warn exits 0: {}", stderr(&o));
        let v = json(&o);
        assert_eq!(pointed_at(&v, "legacy.bullet"), ["CLAUDE.md:41"], "{as_of}");
        let f = v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["rule"] == "legacy.bullet")
            .unwrap();
        assert_eq!(f["severity"], "warn");
        assert!(
            f["message"].as_str().unwrap().contains("read as a note"),
            "{}",
            f["message"]
        );
    }
}

/// Every location of every finding one rule gave, one list per finding.
fn groups_of(v: &Value, rule: &str) -> Vec<Vec<String>> {
    v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["rule"] == rule)
        .map(|f| {
            f["locations"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| format!("{}:{}", l["path"].as_str().unwrap(), l["line"]))
                .collect()
        })
        .collect()
}

const SAME_NAME: &str = "supersession.same-name";
const VENDOR_LINE: &str = "◈ Vendor: Acme for hosting - valid_until: 2027-01-15\n";

/// The newer `Vendor` from the spec: a dated file crystal with a different fact.
fn vendor_change(dated: &str) -> String {
    format!("---\ntype: crystal\ntier: \"◈\"\n{dated}---\n# Vendor\nBolt for hosting\n")
}

/// Rewrite one line of a file in the scratch copy; the line must be there exactly once.
fn rewrite(path: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(path).unwrap();
    assert_eq!(
        text.matches(from).count(),
        1,
        "{from:?} in {}",
        path.display()
    );
    fs::write(path, text.replacen(from, to, 1)).unwrap();
}

/// Spec 7.2 on `rooms-dir`: unmodified it has no two unresolved crystals sharing a name
/// (`Framing` carries `superseded_by`). A dated `Vendor` with another fact in the same room is one
/// finding at both places, naming the room owner and never a winner; bumping dates or the `--as-of`
/// leaves it; striking, retiring, superseding or equalising the facts clears it.
#[test]
fn two_unresolved_crystals_with_one_name_and_two_facts_are_one_warn() {
    let s = Scratch::new("same-name");
    let root = s.copy("rooms-dir");
    let findings = |as_of: &str| {
        let o = s.check(&root, &["--json", "--as-of", as_of]);
        assert_eq!(code(&o), 0, "a warn exits 0: {}", stderr(&o));
        json(&o)
    };
    assert!(groups_of(&findings("2026-11-24"), SAME_NAME).is_empty());

    let work = root.join("rooms/work/CLAUDE.md");
    let change = root.join("rooms/work/vendor-change.md");
    fs::write(&change, vendor_change("occurred: 2026-11-20\n")).unwrap();
    let both = vec![vec![
        "rooms/work/CLAUDE.md:3".to_string(),
        "rooms/work/vendor-change.md:1".to_string(),
    ]];
    let v = findings("2026-11-24");
    assert_eq!(groups_of(&v, SAME_NAME), both);
    let f = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["rule"] == SAME_NAME)
        .unwrap();
    assert_eq!(f["severity"], "warn");
    let m = f["message"].as_str().unwrap();
    assert!(
        m.starts_with("2 unresolved crystals named \"Vendor\" have different facts.")
            && m.contains("The room owner decides. No date picks the winner.")
            && m.contains("may be a conflict")
            && !m.contains("newest"),
        "{m}"
    );

    // No date is an input: a later valid_until, a mentioned stamp, an as-of past both.
    rewrite(&work, "valid_until: 2027-01-15", "valid_until: 2028-01-01");
    fs::write(
        &change,
        vendor_change("occurred: 2026-11-20\nmentioned: 2027-03-01\nvalid_until: 2027-02-01\n"),
    )
    .unwrap();
    for as_of in ["2026-11-24", "2027-01-16", "2029-01-01"] {
        assert_eq!(groups_of(&findings(as_of), SAME_NAME), both, "{as_of}");
    }
    rewrite(&work, "valid_until: 2028-01-01", "valid_until: 2027-01-15");

    // Content clears it: each edit on its own, undone before the next.
    for (what, to) in [
        ("struck", format!("~~{}~~\n", VENDOR_LINE.trim_end())),
        ("retired", format!("{VENDOR_LINE}retired: 2026-11-21\n")),
        (
            "superseded",
            format!("{VENDOR_LINE}superseded_by: Vendor (Bolt)\n"),
        ),
        ("renamed", VENDOR_LINE.replace("Vendor:", "Old vendor:")),
    ] {
        rewrite(&work, VENDOR_LINE, &to);
        assert!(
            groups_of(&findings("2026-11-24"), SAME_NAME).is_empty(),
            "{what} should clear it"
        );
        rewrite(&work, &to, VENDOR_LINE);
    }
    rewrite(&change, "Bolt for hosting", "Acme  for hosting");
    assert!(
        groups_of(&findings("2026-11-24"), SAME_NAME).is_empty(),
        "equal facts (whitespace aside) are a duplicate, not a clash"
    );
}

/// The same `Vendor` in another room is no clash by default (two rooms may mean two things by
/// one name) and one finding with `--scope workfolder`.
#[test]
fn a_same_name_clash_across_rooms_shows_only_under_the_workfolder_scope() {
    let s = Scratch::new("same-name-rooms");
    let root = s.copy("rooms-dir");
    fs::write(
        root.join("rooms/general/vendor.md"),
        vendor_change("occurred: 2026-11-20\n"),
    )
    .unwrap();
    let narrow = s.check(&root, &["--json", "--as-of", "2026-11-24"]);
    assert_eq!(code(&narrow), 0, "{}", stderr(&narrow));
    assert!(groups_of(&json(&narrow), SAME_NAME).is_empty());
    let wide = s.check(
        &root,
        &["--json", "--as-of", "2026-11-24", "--scope", "workfolder"],
    );
    assert_eq!(code(&wide), 0, "{}", stderr(&wide));
    assert_eq!(
        groups_of(&json(&wide), SAME_NAME),
        [["rooms/general/vendor.md:1", "rooms/work/CLAUDE.md:3"]]
    );
}

/// An anchor is measured by what it says, never by when it was saved. In the planted workfolder a
/// stamp bump, a frontmatter bump and fresh modification times (the copy gives every file one)
/// leave the finding; one dated line about what is true now clears it. With no handover dated in
/// its name there is nothing to measure against, and each anchor says so.
#[test]
fn a_stale_anchor_clears_only_on_a_dated_line_that_says_something() {
    let s = Scratch::new("anchor");
    let root = s.base.join("planted");
    copy_tree(&Path::new(CHECK).join("anchor.stale/planted"), &root);
    let at = || {
        let o = s.check(&root, &["--json", "--as-of", "2026-11-24"]);
        assert_eq!(code(&o), 0, "a warn exits 0: {}", stderr(&o));
        json(&o)
    };
    assert_eq!(
        pointed_at(&at(), "anchor.stale"),
        ["focus.md:11", "rooms/work/state.md:1"]
    );
    let focus = root.join("focus.md");
    let text = fs::read_to_string(&focus).unwrap();
    let bumped = text.replace("2026-11-20", "2026-11-24");
    assert_ne!(
        bumped, text,
        "the stamp and the frontmatter carry a date to bump"
    );
    fs::write(&focus, &bumped).unwrap();
    assert_eq!(
        pointed_at(&at(), "anchor.stale"),
        ["focus.md:11", "rooms/work/state.md:1"],
        "a stamp is not an input"
    );
    fs::write(
        &focus,
        format!("{text}- 2026-11-23: the old edge box was retired for good.\n"),
    )
    .unwrap();
    assert_eq!(pointed_at(&at(), "anchor.stale"), ["rooms/work/state.md:1"]);
    fs::rename(
        root.join("handovers/HANDOVER-2026-11-20.md"),
        root.join("handovers/HANDOVER-latest.md"),
    )
    .unwrap();
    fs::remove_file(root.join("handovers/HANDOVER-2026-11-18.md")).unwrap();
    let v = at();
    assert_eq!(
        pointed_at(&v, "anchor.stale"),
        ["focus.md:1", "rooms/work/state.md:1"]
    );
    for f in v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["rule"] == "anchor.stale")
    {
        let m = f["message"].as_str().unwrap();
        assert!(m.contains("no handover has a date in its file name"), "{m}");
    }
}

/// One name in two Unicode forms is one name: `Café` precomposed (U+00E9) and decomposed (`e` +
/// U+0301) with different facts are a clash; with one fact (also in two forms) they are not.
#[test]
fn a_name_in_two_unicode_forms_is_one_name() {
    let s = Scratch::new("same-name-nfc");
    let root = s.copy("rooms-dir");
    let crystal = |name: &str, fact: &str| {
        format!("---\ntype: crystal\ntier: \"◈\"\noccurred: 2026-11-20\n---\n# {name}\n{fact}\n")
    };
    let a = root.join("rooms/work/cafe-a.md");
    let b = root.join("rooms/work/cafe-b.md");
    fs::write(&a, crystal("Caf\u{e9}", "Beans from Lisbon")).unwrap();
    fs::write(&b, crystal("Cafe\u{301}", "Beans from Porto")).unwrap();
    let o = s.check(&root, &["--json", "--as-of", "2026-11-24"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(
        groups_of(&json(&o), SAME_NAME),
        [["rooms/work/cafe-a.md:1", "rooms/work/cafe-b.md:1"]]
    );

    fs::write(&a, crystal("Caf\u{e9}", "Beans from Lou\u{e9}")).unwrap();
    fs::write(&b, crystal("Cafe\u{301}", "Beans from Loue\u{301}")).unwrap();
    let o = s.check(&root, &["--json", "--as-of", "2026-11-24"]);
    assert!(
        groups_of(&json(&o), SAME_NAME).is_empty(),
        "one fact in two forms is a duplicate, not a clash"
    );
}

#[test]
fn bad_input_is_exit_3_and_a_missing_workfolder_is_exit_2_with_empty_stdout() {
    let s = Scratch::new("errors");
    let root = s.copy("rooms-dir");
    for extra in [
        vec!["--as-of", "2027-02-30"],
        vec!["--as-of", "tomorrow"],
        vec!["--scope", "galaxy"],
        vec!["--as-of"],
    ] {
        let o = s.check(&root, &extra);
        assert_eq!(code(&o), 3, "{extra:?}");
        assert!(o.stdout.is_empty(), "{extra:?}: stdout stays empty");
        assert!(!o.stderr.is_empty(), "{extra:?}: stderr says why");
    }
    // A folder that is not a workfolder is not checked, with no fallback.
    let plain = s.base.join("plain");
    fs::create_dir_all(&plain).unwrap();
    fs::write(plain.join("note.md"), "# a note\n").unwrap();
    let o = s.run(&["--workfolder", plain.to_str().unwrap(), "check"]);
    assert_eq!(code(&o), 2);
    assert!(o.stdout.is_empty());
    assert!(stderr(&o).starts_with("loci: "), "{}", stderr(&o));
}

/// A workfolder with a root marker and one room, for the tests that break a file on purpose.
fn small_workfolder(s: &Scratch, name: &str) -> PathBuf {
    let root = s.base.join(name);
    fs::create_dir_all(root.join("rooms/work")).unwrap();
    fs::write(root.join("WORKFOLDER.md"), "# workfolder\n").unwrap();
    fs::write(root.join("rooms/work/CLAUDE.md"), "◆ fine = a fact\n").unwrap();
    root
}

/// Run `check`, but give up (and fail) after ten seconds: the thing under test is a hang.
fn check_within_ten_seconds(s: &Scratch, root: &Path) -> Output {
    let child = Command::new(BIN)
        .args(["--workfolder", root.to_str().unwrap(), "check", "--json"])
        .current_dir(s.base.join("cwd"))
        .env("HOME", s.base.join("home"))
        .env_remove("LOCI_PALACE")
        .env_remove("LOCI_WORKFOLDER")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn loci");
    let id = child.id();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    match rx.recv_timeout(std::time::Duration::from_secs(10)) {
        Ok(out) => out.expect("loci output"),
        Err(_) => {
            let _ = Command::new("kill").args(["-9", &id.to_string()]).status();
            panic!("loci check did not finish in ten seconds");
        }
    }
}

/// A file the reader cannot read must be said, not skipped in silence: "0 findings" over a file
/// nobody read is the failure this command exists to avoid. A FIFO is the case that also hangs
/// a reader that opens before it looks.
#[cfg(unix)]
#[test]
fn a_file_it_cannot_read_is_named_and_never_hangs_the_run() {
    let s = Scratch::new("fifo");
    let root = small_workfolder(&s, "w");
    let made = Command::new("mkfifo").arg(root.join("CLAUDE.md")).status();
    if !matches!(made, Ok(st) if st.success()) {
        return; // no mkfifo on this machine: nothing to prove
    }
    let o = check_within_ten_seconds(&s, &root);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let v = json(&o);
    assert_eq!(v["files_unread"], serde_json::json!(["CLAUDE.md"]));
    assert_eq!(v["crystals_considered"], 1, "the rest was still read");
    let text = s.check(&root, &[]);
    let t = String::from_utf8_lossy(&text.stdout).into_owned();
    assert!(t.contains("1 file could not be read in full"), "{t}");
    assert!(t.contains("CLAUDE.md"), "{t}");
}

/// A container longer than the read cap is cut; the cut is said, never silent.
#[test]
fn a_container_cut_at_the_read_cap_is_named() {
    let s = Scratch::new("cap");
    let root = small_workfolder(&s, "w");
    fs::write(
        root.join("rooms/work/CLAUDE.md"),
        vec![b'x'; 9 * 1024 * 1024],
    )
    .unwrap();
    let v = json(&s.check(&root, &["--json"]));
    assert_eq!(
        v["files_unread"],
        serde_json::json!(["rooms/work/CLAUDE.md"])
    );
}
