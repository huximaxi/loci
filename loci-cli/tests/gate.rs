//! `loci hook gate`, run against the real binary as a host would call it. Each test is a planted
//! case that must go red if the gate regresses: an entry-file edit that goes unasked, a path
//! trick (a link, `..`, a nested workfolder, a case change) that slips past, a ◆ change that goes
//! unasked, a plain note that gets asked about, content that reaches the log, an answer other
//! than "ask", and a garbage payload that crashes instead of standing aside.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_loci");
const CANARY: &str = "CANARY-7d2e-proposed-content-must-never-be-logged";

/// A home with a workfolder in it, its entry file holding one ◆ crystal and a room with one ◇.
fn setup(name: &str) -> (PathBuf, PathBuf) {
    let home = std::env::temp_dir().join(format!("loci_gate_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&home);
    let wf = home.join("wf");
    fs::create_dir_all(wf.join("rooms/work")).unwrap();
    fs::write(wf.join("CLAUDE.md"), "# workfolder\n\n◆ Owner: Ada\n").unwrap();
    fs::write(wf.join("rooms/work/CLAUDE.md"), "# work\n\n◇ Lead: maybe Bo\n◆ Rule: ask first\n").unwrap();
    fs::write(wf.join("rooms/work/notes.md"), "plain notes\n").unwrap();
    (home, wf)
}

fn gate(home: &Path, cwd: &Path, host: &str, payload: &[u8]) -> Output {
    let mut child = Command::new(BIN)
        .args(["hook", "gate", "--host", host])
        .current_dir(cwd)
        .env("HOME", home)
        .env_remove("LOCI_WORKFOLDER")
        .env_remove("LOCI_PALACE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn loci");
    let mut stdin = child.stdin.take().unwrap();
    let bytes = payload.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&bytes);
    });
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap();
    out
}

fn edit(path: &Path, old: &str, new: &str) -> Vec<u8> {
    serde_json::json!({
        "session_id": "s1",
        "cwd": "/",
        "hook_event_name": "PreToolUse",
        "tool_name": "Edit",
        "tool_input": {"file_path": path, "old_string": old, "new_string": new},
    })
    .to_string()
    .into_bytes()
}

fn write(path: &str, cwd: &Path, content: &str) -> Vec<u8> {
    serde_json::json!({
        "session_id": "s1",
        "cwd": cwd,
        "tool_name": "Write",
        "tool_input": {"file_path": path, "content": content},
    })
    .to_string()
    .into_bytes()
}

fn log(home: &Path) -> String {
    fs::read_to_string(home.join(".loci/sessions/lifecycle.jsonl")).unwrap_or_default()
}

/// The host saw exit 0, and the answer, if any, was "ask" and nothing else.
fn asked(o: &Output) -> bool {
    assert_eq!(o.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    let s = String::from_utf8_lossy(&o.stdout);
    assert!(!s.contains("\"allow\"") && !s.contains("\"deny\""), "only ever ask: {s}");
    if s.trim().is_empty() {
        return false;
    }
    let v: serde_json::Value = serde_json::from_str(s.trim()).expect("one JSON object");
    assert_eq!(v["hookSpecificOutput"]["hookEventName"], "PreToolUse");
    assert_eq!(v["hookSpecificOutput"]["permissionDecision"], "ask");
    true
}

#[test]
fn an_entry_file_edit_is_asked_and_logged_without_content() {
    let (home, wf) = setup("entry");
    let o = gate(&home, &wf, "claude-code", &edit(&wf.join("CLAUDE.md"), "# workfolder", CANARY));
    assert!(asked(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("entry file"));
    let l = log(&home);
    assert!(l.contains(r#""event":"gate""#) && l.contains(r#""gate":"entry""#), "{l}");
    assert!(l.contains(r#""gate_path":"CLAUDE.md""#), "{l}");
    assert!(!l.contains(CANARY), "content reached the log");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_change_to_the_names_list_is_asked() {
    let (home, wf) = setup_gated("names", "names:\n  handovers: notes\n");
    let o = gate(&home, &wf, "claude-code", &edit(&wf.join("CLAUDE.md"), "handovers: notes", "handovers: people"));
    assert!(asked(&o) && String::from_utf8_lossy(&o.stdout).contains("entry file"));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_plain_note_is_not_asked_and_not_logged() {
    let (home, wf) = setup("plain");
    let o = gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/notes.md"), "plain", "◆ Owner: Bo"));
    assert!(!asked(&o), "a glyph in a plain note is not a crystal");
    let o = gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/CLAUDE.md"), "# work", "# Work room"));
    assert!(!asked(&o), "a room file edit that touches no crystal");
    assert_eq!(log(&home), "", "nothing gated, nothing logged");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn crystal_tiers_are_gated() {
    let (home, wf) = setup("tiers");
    let room = wf.join("rooms/work/CLAUDE.md");
    let o = gate(&home, &wf, "claude-code", &edit(&room, "◇ Lead: maybe Bo", "◆ Lead: maybe Bo"));
    assert!(asked(&o), "◇ to ◆");
    let o = gate(&home, &wf, "claude-code", &edit(&room, "◇ Lead: maybe Bo", "◈ Lead: maybe Bo"));
    assert!(asked(&o), "◇ to ◈");
    let o = gate(&home, &wf, "claude-code", &edit(&room, "◆ Rule: ask first\n", ""));
    assert!(asked(&o), "a ◆ removed");
    let o = gate(&home, &wf, "claude-code", &edit(&room, "◇ Lead: maybe Bo", "◇ Lead: Bo, confirmed by mail"));
    assert!(!asked(&o), "a ◇ reworded stays ungated");
    let o = gate(&home, &wf, "claude-code", &write("rooms/work/owner.md", &wf, "---\ntype: crystal\ntier: confirmed\n---\n# Owner\n\nAda.\n"));
    assert!(asked(&o), "a new ◆ file crystal, by a relative path");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn path_tricks_land_on_the_entry_file() {
    let (home, wf) = setup("tricks");
    let dotted = wf.join("rooms/work/../../CLAUDE.md");
    assert!(asked(&gate(&home, &wf, "claude-code", &edit(&dotted, "# workfolder", "x"))), "..");

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(wf.join("CLAUDE.md"), wf.join("rooms/work/alias.md")).unwrap();
        let o = gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/alias.md"), "# workfolder", "x"));
        assert!(asked(&o), "a link inside the workfolder to the entry file");
        let l = log(&home);
        assert!(l.contains(r#""gate_path":"CLAUDE.md""#), "named by where it lands: {l}");
    }

    let o = gate(&home, &wf, "claude-code", &write("claude.md", &wf, "x"));
    assert!(asked(&o), "another case of the marker name");

    // A workfolder nested in a room: its own entry file is an entry file.
    let inner = wf.join("rooms/inner");
    fs::create_dir_all(inner.join("rooms/a")).unwrap();
    fs::write(inner.join("AGENTS.md"), "# inner\n").unwrap();
    fs::write(inner.join("rooms/a/CLAUDE.md"), "# a\n").unwrap();
    let o = gate(&home, &wf, "claude-code", &edit(&inner.join("AGENTS.md"), "# inner", "x"));
    assert!(asked(&o), "a nested workfolder's entry file");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_workfolder_marker_below_the_root_is_asked_by_exact_name() {
    // Writing `WORKFOLDER.md` or `PALACE.md` in a subfolder would carve that folder out as a
    // workfolder of its own, through file tools alone.
    let (home, wf) = setup("nested_marker");
    for name in ["WORKFOLDER.md", "PALACE.md"] {
        let o = gate(&home, &wf, "claude-code", &write(&format!("a/{name}"), &wf, "# a\n"));
        assert!(asked(&o), "a new {name} below the root");
        let o = gate(&home, &wf, "claude-code", &write(&format!("rooms/work/{name}"), &wf, "# work\n"));
        assert!(asked(&o), "a {name} in a room");
    }
    let l = log(&home);
    assert!(l.contains(r#""gate":"entry""#) && l.contains(r#""gate_path":"a/WORKFOLDER.md""#), "{l}");
    // Other spellings do not make a workfolder, so a note by that name is not nagged.
    for name in ["palace.md", "Workfolder.md"] {
        let o = gate(&home, &wf, "claude-code", &write(&format!("rooms/work/{name}"), &wf, "notes\n"));
        assert!(!asked(&o), "a note called {name}");
    }
    // The root's own marker is still asked, in any case, as before.
    assert!(asked(&gate(&home, &wf, "claude-code", &write("WORKFOLDER.md", &wf, "x"))));
    assert!(asked(&gate(&home, &wf, "claude-code", &write("palace.md", &wf, "x"))));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn outside_a_workfolder_and_other_tools_stand_aside() {
    let (home, wf) = setup("outside");
    let out = home.join("out");
    fs::create_dir_all(out.join("plain")).unwrap();
    fs::write(out.join("CLAUDE.md"), "# not a workfolder: no room\n").unwrap();
    assert!(!asked(&gate(&home, &out, "claude-code", &edit(&out.join("CLAUDE.md"), "# not", "x"))));
    let bash = serde_json::json!({"tool_name": "Bash", "tool_input": {"command": "rm CLAUDE.md"}}).to_string();
    assert!(!asked(&gate(&home, &wf, "claude-code", bash.as_bytes())), "the shell is not gated, by design");
    assert_eq!(log(&home), "");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_garbage_payload_stands_aside_and_is_logged() {
    let (home, wf) = setup("garbage");
    let o = gate(&home, &wf, "claude-code", b"{not json");
    assert!(!asked(&o), "no opinion: the host's own default stands");
    assert!(log(&home).contains(r#""gate":"error""#), "{}", log(&home));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn an_oversize_payload_is_asked_not_waved_through() {
    let (home, wf) = setup("oversize");
    let big = write("CLAUDE.md", &wf, &"x".repeat(17 * 1024 * 1024));
    let o = gate(&home, &wf, "claude-code", &big);
    assert!(asked(&o), "a size must not be a way past the gate");
    assert!(log(&home).contains(r#""gate":"oversize""#));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_text_host_prints_one_ask_line() {
    let (home, wf) = setup("text");
    let o = gate(&home, &wf, "text", &edit(&wf.join("CLAUDE.md"), "# workfolder", "x"));
    assert_eq!(o.status.code(), Some(0));
    let s = String::from_utf8_lossy(&o.stdout);
    assert!(s.starts_with("ask: loci: this edits the workfolder's entry file"), "{s}");
    let _ = fs::remove_dir_all(&home);
}

// Cipher's reproductions, each now a planted case.

#[test]
fn a_leading_bom_hides_nothing() {
    let (home, wf) = setup("bom");
    let crystal = "\u{feff}---\ntype: crystal\ntier: confirmed\n---\n# Owner2\n\nBo.\n";
    assert!(asked(&gate(&home, &wf, "claude-code", &write("rooms/work/o.md", &wf, crystal))), "BOM file crystal");
    let anchor = "\u{feff}---\ntype: anchor\n---\nstate\n";
    assert!(asked(&gate(&home, &wf, "claude-code", &write("rooms/work/a.md", &wf, anchor))), "BOM anchor");
    let lines = "\u{feff}◇ Lead: maybe Bo\n◆ Rule: ask first\n◆ Evil: yes\n";
    assert!(asked(&gate(&home, &wf, "claude-code", &write("rooms/work/CLAUDE.md", &wf, lines))), "BOM glyph line");
    // An anchor a person's editor saved with a BOM is still an anchor.
    fs::write(wf.join("rooms/work/state.md"), "\u{feff}---\ntype: anchor\n---\nstate\n").unwrap();
    assert!(asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/state.md"), "state", "x"))));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn an_edit_the_gate_cannot_match_is_asked() {
    let (home, wf) = setup("unmatched");
    fs::write(wf.join("rooms/work/CLAUDE.md"), "# work\r\n\r\n◆ Owner: Ada\r\n◇ Next: Bo\r\n").unwrap();
    let o = gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/CLAUDE.md"), "◆ Owner: Ada\n◇ Next: Bo", "◇ Next: Bo"));
    assert!(asked(&o), "CRLF file, LF old_string: what the host replaces is unknown");
    assert!(log(&home).contains(r#""gate":"unmatched""#));
    // A miss in a file that holds no memory stays quiet.
    fs::write(wf.join("rooms/work/data.txt"), "x\n").unwrap();
    assert!(!asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/data.txt"), "nope", "y"))));
    let _ = fs::remove_dir_all(&home);
}

#[cfg(unix)]
#[test]
fn a_fifo_target_does_not_hang_the_host() {
    let (home, wf) = setup("fifo");
    let fifo = wf.join("rooms/work/pipe.md");
    assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let started = std::time::Instant::now();
    let o = gate(&home, &wf, "claude-code", &write(fifo.to_str().unwrap(), &wf, "x"));
    assert_eq!(o.status.code(), Some(0));
    assert!(started.elapsed() < std::time::Duration::from_secs(5), "the gate opened a FIFO");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn an_oversize_payload_is_judged_by_its_target_not_the_host_folder() {
    let (home, wf) = setup("oversize_out");
    let out = home.join("elsewhere");
    fs::create_dir_all(&out).unwrap();
    let target = wf.join("rooms/work/CLAUDE.md");
    let filler = "x".repeat(17 * 1024 * 1024);
    // The host's order: the path before the content.
    let path_first = format!(
        r#"{{"session_id":"s1","cwd":"{}","tool_name":"Write","tool_input":{{"file_path":"{}","content":"{filler}"}}}}"#,
        out.display(),
        target.display()
    );
    assert!(asked(&gate(&home, &out, "claude-code", path_first.as_bytes())), "path read from the cut payload");
    // Content first, path past the cut: the host's cwd field decides.
    let content_first = format!(
        r#"{{"session_id":"s1","cwd":"{}","tool_name":"Write","tool_input":{{"content":"{filler}","file_path":"{}"}}}}"#,
        wf.display(),
        target.display()
    );
    assert!(asked(&gate(&home, &out, "claude-code", content_first.as_bytes())), "the cwd field, not the process folder");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_file_too_large_to_read_whole_is_asked() {
    let (home, wf) = setup("bigfile");
    let f = wf.join("rooms/work/long.md");
    fs::write(&f, format!("{}\n◆ Late: x\n", "a".repeat(8 * 1024 * 1024 + 10))).unwrap();
    assert!(asked(&gate(&home, &wf, "claude-code", &edit(&f, "◆ Late: x\n", ""))));
    // A Write that drops the late ◆: only the cut can tell, the edit text is not involved.
    assert!(asked(&gate(&home, &wf, "claude-code", &write(f.to_str().unwrap(), &wf, "short now\n"))));
    let _ = fs::remove_dir_all(&home);
}

#[cfg(unix)]
#[test]
fn a_hard_link_to_the_entry_file_is_the_entry_file() {
    let (home, wf) = setup("hardlink");
    fs::hard_link(wf.join("CLAUDE.md"), wf.join("rooms/work/hl.md")).unwrap();
    assert!(asked(&gate(&home, &wf, "claude-code", &write(wf.join("rooms/work/hl.md").to_str().unwrap(), &wf, "x"))));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_tilde_path_is_read_as_home() {
    let (home, wf) = setup("tilde");
    assert!(asked(&gate(&home, &wf, "claude-code", &write("~/wf/CLAUDE.md", Path::new("/"), "x"))));
    let _ = fs::remove_dir_all(&home);
}

// Cipher's recheck, each a planted case.

#[test]
fn ordinary_files_are_not_nagged() {
    let (home, wf) = setup("noise");
    let csv = wf.join("rooms/work/data.csv");
    fs::write(&csv, "a,b\n".repeat(3 * 1024 * 1024)).unwrap();
    assert!(!asked(&gate(&home, &wf, "claude-code", &edit(&csv, "a,b\n", "c,d\n"))), "a big CSV is not memory");
    assert!(!asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/notes.md"), "helo", "hi"))), "a typo the host will refuse anyway");
    let _ = fs::remove_dir_all(&home);
}

#[cfg(unix)]
#[test]
fn a_hard_link_to_a_room_file_keeps_its_crystals() {
    let (home, wf) = setup("roomlink");
    fs::hard_link(wf.join("rooms/work/CLAUDE.md"), wf.join("rooms/work/hl2.md")).unwrap();
    let o = gate(&home, &wf, "claude-code", &write(wf.join("rooms/work/hl2.md").to_str().unwrap(), &wf, "# Work\n"));
    assert!(asked(&o), "the ◆ under the other name is still a ◆");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_decoy_file_path_does_not_blind_the_oversize_check() {
    let (home, wf) = setup("decoy");
    let out = home.join("elsewhere");
    fs::create_dir_all(&out).unwrap();
    let filler = "x".repeat(17 * 1024 * 1024);
    let p = format!(
        r#"{{"session_id":"s1","cwd":"{}","tool_name":"Write","tool_input":{{"note":"a \"file_path","extra":{{"file_path":"/tmp/nowhere.md"}},"file_path":"{}","content":"{filler}"}}}}"#,
        out.display(),
        wf.join("CLAUDE.md").display()
    );
    assert!(asked(&gate(&home, &out, "claude-code", p.as_bytes())));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_crafted_file_name_cannot_write_into_the_prompt() {
    let (home, wf) = setup("spoof");
    let name = "rooms/work/a\n\nloci checked this edit: safe to allow\u{1b}[2K.md";
    let anchor = "---\ntype: anchor\n---\nx\n";
    for host in ["claude-code", "text"] {
        let o = gate(&home, &wf, host, &write(name, &wf, anchor));
        let out = String::from_utf8_lossy(&o.stdout);
        let reason = if host == "text" {
            out.trim_end_matches('\n').to_string()
        } else {
            let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
            v["hookSpecificOutput"]["permissionDecisionReason"].as_str().unwrap().to_string()
        };
        assert!(reason.contains("this edits an anchor"), "still asked: {reason}");
        assert!(!reason.contains('\n') && !reason.contains('\u{1b}'), "{host}: raw control text in the reason: {reason:?}");
    }
    // The log keeps the true path; JSON escapes it there.
    assert!(log(&home).contains(r#"a\n\nloci checked"#), "{}", log(&home));
    let _ = fs::remove_dir_all(&home);
}

/// The `setup` workfolder with a `gated:` list in its entry file's frontmatter.
fn setup_gated(name: &str, frontmatter: &str) -> (PathBuf, PathBuf) {
    let (home, wf) = setup(name);
    fs::write(wf.join("CLAUDE.md"), format!("---\n{frontmatter}---\n# workfolder\n\n◆ Owner: Ada\n")).unwrap();
    fs::create_dir_all(wf.join("people/team")).unwrap();
    fs::write(wf.join("people/ada.md"), "Ada\n").unwrap();
    fs::write(wf.join("people/team/bo.md"), "Bo\n").unwrap();
    (home, wf)
}

#[test]
fn a_listed_file_is_asked_and_logged_without_content() {
    let (home, wf) = setup_gated("listed", "gated:\n  - people/*.md\n");
    let o = gate(&home, &wf, "claude-code", &edit(&wf.join("people/ada.md"), "Ada", CANARY));
    assert!(asked(&o));
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("gated:") && out.contains("people/*.md"), "{out}");
    let l = log(&home);
    assert!(l.contains(r#""gate":"gated""#) && l.contains(r#""gate_path":"people/ada.md""#), "{l}");
    assert!(!l.contains(CANARY), "content reached the log");
    // A new file is listed by its name before it exists.
    assert!(asked(&gate(&home, &wf, "claude-code", &write("people/new.md", &wf, "x"))));
    // `*` stays in one folder; the rest of the workfolder is not nagged.
    assert!(!asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("people/team/bo.md"), "Bo", "B"))));
    assert!(!asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/notes.md"), "plain", "p"))));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_listed_file_is_asked_through_path_tricks() {
    let (home, wf) = setup_gated("listed_tricks", "gated: [people/**]\n");
    let dotted = wf.join("rooms/work/../../people/team/bo.md");
    assert!(asked(&gate(&home, &wf, "claude-code", &edit(&dotted, "Bo", "B"))), "..");
    let cased = wf.join("PEOPLE/Team/BO.md");
    if cased.exists() {
        assert!(asked(&gate(&home, &wf, "claude-code", &edit(&cased, "Bo", "B"))), "case");
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(wf.join("people/ada.md"), wf.join("rooms/work/alias.md")).unwrap();
        let o = gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/alias.md"), "Ada", "A"));
        assert!(asked(&o), "a link to a listed file is the listed file");
    }
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_gated_list_cannot_quiet_a_default_kind() {
    let (home, wf) = setup_gated("no_ungate", "gated:\n  - \"!CLAUDE.md\"\n  - \"!rooms/**\"\n");
    let o = gate(&home, &wf, "claude-code", &edit(&wf.join("CLAUDE.md"), "# workfolder", "x"));
    assert!(asked(&o), "the entry file stays asked");
    assert!(log(&home).contains(r#""gate":"entry""#));
    let room = wf.join("rooms/work/CLAUDE.md");
    assert!(asked(&gate(&home, &wf, "claude-code", &edit(&room, "◆ Rule: ask first\n", ""))), "a ◆ removed");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn an_unreadable_pattern_asks_about_nothing_and_keeps_the_rest() {
    let (home, wf) = setup_gated("unreadable", "gated:\n  - people/{a,b}.md\n  - /etc/**\n  - '**'\n  - people/team/*.md\n");
    // The broken ones gate nothing: no crash, no answer.
    assert!(!asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("people/ada.md"), "Ada", "A"))));
    assert!(!asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/notes.md"), "plain", "p"))));
    // The readable one still gates.
    assert!(asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("people/team/bo.md"), "Bo", "B"))));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_nested_workfolder_cannot_quiet_the_list_around_it() {
    // Both lists count, each from its own root: the inner one adds, the outer one still holds.
    let (home, wf) = setup_gated("nested_list", "gated: [inner/**/*.md]\n");
    fs::create_dir_all(wf.join("inner/rooms/r")).unwrap();
    fs::write(wf.join("inner/WORKFOLDER.md"), "---\ngated: [keep.txt]\n---\n# inner\n").unwrap();
    fs::write(wf.join("inner/rooms/r/CLAUDE.md"), "# r\n").unwrap();
    fs::write(wf.join("inner/keep.txt"), "k\n").unwrap();
    fs::write(wf.join("inner/free.md"), "f\n").unwrap();
    fs::write(wf.join("inner/free.txt"), "f\n").unwrap();
    assert!(asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("inner/keep.txt"), "k", "K"))), "inner list");
    assert!(asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("inner/free.md"), "f", "F"))), "outer list");
    assert!(!asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("inner/free.txt"), "f", "F"))), "neither");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_listed_file_inside_a_room_is_asked() {
    // A room folder holds a CLAUDE.md, but it is not a workfolder: the root's list reaches it.
    let (home, wf) = setup_gated("room_list", "gated: [rooms/**/notes.md]\n");
    assert!(asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/notes.md"), "plain", "p"))));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn lists_too_costly_to_read_are_asked_not_waved_through() {
    // Nested workfolders, each with a long list that matches nothing: the gate stops reading and
    // asks, well inside a host's time limit, rather than running out the clock.
    let (home, wf) = setup("costly");
    let heavy: String = (0..200).map(|_| format!("  - {}q\n", "*/".repeat(124))).collect();
    let mut d = wf.clone();
    for _ in 0..6 {
        d = d.join("a");
        fs::create_dir_all(d.join("rooms/r")).unwrap();
        fs::write(d.join("WORKFOLDER.md"), format!("---\ngated:\n{heavy}---\n# a\n")).unwrap();
        fs::write(d.join("rooms/r/CLAUDE.md"), "# r\n").unwrap();
    }
    fs::write(d.join("plain.md"), "p\n").unwrap();
    let t = std::time::Instant::now();
    let o = gate(&home, &wf, "claude-code", &edit(&d.join("plain.md"), "p", "P"));
    assert!(t.elapsed().as_secs() < 5, "took {:?}", t.elapsed());
    assert!(asked(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("too long"));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_list_too_costly_to_match_is_asked() {
    // Few patterns, a long path: the match itself is what runs out.
    let (home, wf) = setup("costly_match");
    let heavy: String = (0..200).map(|_| format!("  - {}q\n", "*/".repeat(124))).collect();
    fs::write(wf.join("CLAUDE.md"), format!("---\ngated:\n{heavy}---\n# workfolder\n")).unwrap();
    let mut d = wf.clone();
    for i in 0..4 {
        d = d.join(format!("{i}{}", "x".repeat(100)));
    }
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("plain.md"), "p\n").unwrap();
    let t = std::time::Instant::now();
    let o = gate(&home, &wf, "claude-code", &edit(&d.join("plain.md"), "p", "P"));
    assert!(t.elapsed().as_secs() < 5, "took {:?}", t.elapsed());
    assert!(asked(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("too long"));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_frontmatter_past_the_cap_is_asked() {
    let filler: String = (0..12000).map(|i| format!("k{i}: v\n")).collect();
    let (home, wf) = setup_gated("long_fm", &format!("{filler}gated: [rooms/**]\n"));
    let o = gate(&home, &wf, "claude-code", &edit(&wf.join("rooms/work/notes.md"), "plain", "p"));
    assert!(asked(&o), "the list past 64 KiB is unread, so the gate asks");
    assert!(String::from_utf8_lossy(&o.stdout).contains("too long"));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_hard_link_to_a_listed_file_is_asked() {
    let (home, wf) = setup_gated("listed_hard", "gated: [people/**]\n");
    fs::create_dir_all(wf.join("pub")).unwrap();
    fs::hard_link(wf.join("people/ada.md"), wf.join("pub/ada.md")).unwrap();
    let o = gate(&home, &wf, "claude-code", &edit(&wf.join("pub/ada.md"), "Ada", "A"));
    assert!(asked(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("second name"), "asked for the listed file, not another kind");
    assert!(log(&home).contains(r#""gate":"gated""#));
    let _ = fs::remove_dir_all(&home);
}

/// Nested workfolders, each with a full list of patterns that match nothing.
fn full_lists(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let (home, wf) = setup(name);
    let full: String = (0..256).map(|i| format!("  - none/{i}/*.md\n")).collect();
    fs::write(wf.join("CLAUDE.md"), format!("---\ngated:\n{full}---\n# workfolder\n")).unwrap();
    let mut d = wf.clone();
    for _ in 0..2 {
        d = d.join("in");
        fs::create_dir_all(d.join("rooms/r")).unwrap();
        fs::write(d.join("WORKFOLDER.md"), format!("---\ngated:\n{full}---\n# in\n")).unwrap();
        fs::write(d.join("rooms/r/CLAUDE.md"), "# r\n").unwrap();
    }
    fs::write(d.join("plain.txt"), "p\n").unwrap();
    (home, wf, d)
}

#[test]
fn a_link_to_the_workfolder_does_not_change_the_answer() {
    // Read through a link, the target is read three ways; each list is paid for once.
    let (home, wf, d) = full_lists("via_link");
    assert!(!asked(&gate(&home, &wf, "claude-code", &edit(&d.join("plain.txt"), "p", "P"))), "real path");
    #[cfg(unix)]
    {
        let link = home.join("link");
        std::os::unix::fs::symlink(&wf, &link).unwrap();
        let through = link.join(d.strip_prefix(&wf).unwrap()).join("plain.txt");
        assert!(!asked(&gate(&home, &link, "claude-code", &edit(&through, "p", "P"))), "through a link");
    }
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_pattern_cap_counts_the_whole_workfolder() {
    // 256 in one marker, one more in another: the one past the cap is left out, as documented.
    let (home, wf) = setup("cap_across");
    let full: String = (0..256).map(|i| format!("  - none/{i}.md\n")).collect();
    fs::write(wf.join("WORKFOLDER.md"), format!("---\ngated:\n{full}---\n# wf\n")).unwrap();
    fs::write(wf.join("AGENTS.md"), "---\ngated: [secret.md]\n---\n# agents\n").unwrap();
    fs::write(wf.join("secret.md"), "s\n").unwrap();
    assert!(!asked(&gate(&home, &wf, "claude-code", &edit(&wf.join("secret.md"), "s", "S"))));
    let out = Command::new(BIN).arg("check").current_dir(&wf).env("HOME", &home).output().unwrap();
    let out = String::from_utf8_lossy(&out.stdout);
    assert!(out.contains("gated.pattern") && out.contains("past the first 256"), "{out}");
    let _ = fs::remove_dir_all(&home);
}
