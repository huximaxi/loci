//! `loci hook read` (the egress receipt's host hook), run against the real binary and through the
//! shipped install snippet. Each test is a planted case that must go red if the receipt regresses:
//! a read that leaves no frame, a re-read that floods, a read outside the workfolder that is
//! recorded, a local model classed as cloud, a missing or failing `loci` that blocks the read or
//! leaves no trace, and a path or file content that reaches the log.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_loci");
const CANARY: &str = "CANARY-5e2d-file-content-must-never-be-logged";
const SNIPPET: &str = include_str!("../../templates/hooks/claude-code/receipt.json");

fn scratch(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("loci_receipt_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    fs::canonicalize(&p).unwrap()
}

/// A home with a workfolder (a root `CLAUDE.md` marks one), a room, a note, and a file outside.
fn setup(name: &str) -> (PathBuf, PathBuf) {
    let home = scratch(name);
    let wf = home.join("wf");
    fs::create_dir_all(wf.join("rooms/work")).unwrap();
    fs::write(wf.join("CLAUDE.md"), "# workfolder\n").unwrap();
    fs::write(wf.join("rooms/work/CLAUDE.md"), "# work\n").unwrap();
    fs::write(
        wf.join("rooms/work/note-secret-name.md"),
        format!("{CANARY}\n"),
    )
    .unwrap();
    fs::write(home.join("outside.md"), format!("{CANARY}\n")).unwrap();
    (home, wf)
}

fn read_payload(session: &str, cwd: &Path, file: &Path) -> String {
    serde_json::json!({
        "session_id": session,
        "cwd": cwd,
        "hook_event_name": "PostToolUse",
        "tool_name": "Read",
        "tool_input": { "file_path": file },
        "tool_response": { "type": "text", "file": { "filePath": file, "content": CANARY } }
    })
    .to_string()
}

fn start_payload(session: &str, cwd: &Path) -> String {
    serde_json::json!({ "session_id": session, "cwd": cwd, "hook_event_name": "SessionStart", "source": "startup" })
        .to_string()
}

fn run(home: &Path, payload: &str, env: &[(&str, &str)]) -> Output {
    let mut c = Command::new(BIN);
    c.args(["hook", "read", "--host", "claude-code"]);
    spawn(c, home, payload, env)
}

/// The shipped snippet's command, run by a shell the way the host runs it.
fn run_snippet(home: &Path, path_env: &str, payload: &str) -> Output {
    let v: serde_json::Value = serde_json::from_str(SNIPPET).unwrap();
    let cmd = v["hooks"]["PostToolUse"][0]["hooks"][0]["command"]
        .as_str()
        .unwrap();
    let mut c = Command::new("/bin/sh");
    c.args(["-c", cmd]).env("PATH", path_env);
    spawn(c, home, payload, &[])
}

fn spawn(mut c: Command, home: &Path, payload: &str, env: &[(&str, &str)]) -> Output {
    c.current_dir(home)
        .env("HOME", home)
        .env_remove("LOCI_WAL_DISABLED")
        .env_remove("LOCI_WORKFOLDER")
        .env_remove("LOCI_PALACE")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("CLAUDE_CODE_USE_BEDROCK")
        .env_remove("CLAUDE_CODE_USE_VERTEX")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in env {
        c.env(k, v);
    }
    let mut child = c.spawn().expect("spawn");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn wal(home: &Path) -> PathBuf {
    home.join(".loci/wal/egress.jsonl")
}

fn frames(home: &Path) -> Vec<serde_json::Value> {
    fs::read_to_string(wal(home))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn sha256_hex(bytes: &[u8]) -> String {
    loci_wal::Frame::hash_payload_reader(bytes).unwrap().0
}

#[test]
fn a_read_inside_the_workfolder_writes_one_frame_and_no_path_or_content() {
    let (home, wf) = setup("inside");
    let note = wf.join("rooms/work/note-secret-name.md");
    let o = run(&home, &read_payload("s1", &wf, &note), &[]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let f = frames(&home);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0]["event_type"], "hook.claude-code.read");
    assert_eq!(f[0]["egress_class"], "external_cloud");
    assert_eq!(f[0]["dest_host"], "api.anthropic.com");
    assert_eq!(
        f[0]["payload_hash"],
        sha256_hex(fs::read(&note).unwrap().as_slice())
    );
    let log = fs::read_to_string(wal(&home)).unwrap();
    assert!(!log.contains(CANARY), "file content reached the log");
    assert!(
        !log.contains("note-secret-name"),
        "the path reached the log"
    );
    assert!(o.stdout.is_empty(), "the hook printed to the host");
}

#[test]
fn a_second_read_of_the_same_file_in_the_same_session_writes_none() {
    let (home, wf) = setup("dedupe");
    let note = wf.join("rooms/work/note-secret-name.md");
    run(&home, &read_payload("s1", &wf, &note), &[]);
    run(&home, &read_payload("s1", &wf, &note), &[]);
    run(
        &home,
        &read_payload(
            "s1",
            &wf,
            &wf.join("rooms/work/../work/note-secret-name.md"),
        ),
        &[],
    );
    assert_eq!(
        frames(&home).len(),
        1,
        "a re-read in one session wrote again"
    );
    run(&home, &read_payload("s2", &wf, &note), &[]);
    assert_eq!(
        frames(&home).len(),
        2,
        "a new session's first read was not recorded"
    );
}

#[test]
fn a_read_outside_the_workfolder_writes_none() {
    let (home, wf) = setup("outside");
    let o = run(
        &home,
        &read_payload("s1", &wf, &home.join("outside.md")),
        &[],
    );
    assert_eq!(o.status.code(), Some(0));
    assert!(
        !wal(&home).exists(),
        "a read outside any workfolder was recorded"
    );
}

#[test]
fn a_loopback_model_route_is_classed_local() {
    let (home, wf) = setup("loopback");
    let note = wf.join("rooms/work/note-secret-name.md");
    run(
        &home,
        &read_payload("s1", &wf, &note),
        &[("ANTHROPIC_BASE_URL", "http://127.0.0.1:11434")],
    );
    let f = frames(&home);
    assert_eq!(f[0]["egress_class"], "local");
    assert_eq!(f[0]["dest_host"], "127.0.0.1:11434");
}

#[test]
fn a_missing_loci_does_not_block_the_read_but_leaves_the_degraded_marker() {
    let (home, wf) = setup("missing");
    let note = wf.join("rooms/work/note-secret-name.md");
    // A PATH with the shell's tools but no `loci`.
    let o = run_snippet(&home, "/usr/bin:/bin", &read_payload("s1", &wf, &note));
    assert_eq!(o.status.code(), Some(0), "the snippet blocked the read");
    let marker = fs::read_to_string(home.join(".loci/wal/egress.degraded")).unwrap();
    assert!(marker.trim_end().ends_with(" hook-failed"), "{marker}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(home.join(".loci/wal"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(
            mode, 0o700,
            "the snippet made the log folder readable by others"
        );
    }
}

#[test]
fn the_snippet_with_loci_present_records_and_leaves_no_marker() {
    let (home, wf) = setup("present");
    let note = wf.join("rooms/work/note-secret-name.md");
    let bin_dir = Path::new(BIN).parent().unwrap().display().to_string();
    let o = run_snippet(
        &home,
        &format!("{bin_dir}:/usr/bin:/bin"),
        &read_payload("s1", &wf, &note),
    );
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(frames(&home).len(), 1);
    assert!(!home.join(".loci/wal/egress.degraded").exists());
}

#[test]
fn a_failed_write_does_not_block_the_read_and_leaves_the_degraded_marker() {
    let (home, wf) = setup("failwrite");
    let note = wf.join("rooms/work/note-secret-name.md");
    fs::create_dir_all(home.join(".loci/wal")).unwrap();
    let target = home.join("elsewhere.jsonl");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, wal(&home)).unwrap();
    let o = run(&home, &read_payload("s1", &wf, &note), &[]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "a failed receipt blocked the read"
    );
    assert!(!target.exists(), "the log was written through a link");
    let marker = fs::read_to_string(home.join(".loci/wal/egress.degraded")).unwrap();
    assert_eq!(marker.lines().count(), 1);
}

#[test]
fn session_start_records_each_entry_file_from_the_working_folder_to_the_root() {
    let (home, wf) = setup("start");
    run(&home, &start_payload("s1", &wf.join("rooms/work")), &[]);
    let f = frames(&home);
    assert_eq!(f.len(), 2, "root and room CLAUDE.md");
    assert!(f
        .iter()
        .all(|x| x["event_type"] == "hook.claude-code.start"));
    // A later Read of an entry file already loaded at start is not a second receipt.
    run(&home, &read_payload("s1", &wf, &wf.join("CLAUDE.md")), &[]);
    assert_eq!(frames(&home).len(), 2);
}

#[test]
fn other_tools_and_the_disabled_writer_record_nothing() {
    let (home, wf) = setup("others");
    let note = wf.join("rooms/work/note-secret-name.md");
    let write = read_payload("s1", &wf, &note).replace("\"Read\"", "\"Write\"");
    run(&home, &write, &[]);
    assert!(!wal(&home).exists(), "a Write was receipted as a read");
    let o = run(
        &home,
        &read_payload("s1", &wf, &note),
        &[("LOCI_WAL_DISABLED", "1")],
    );
    assert_eq!(o.status.code(), Some(0));
    assert!(frames(&home).is_empty(), "the disabled writer still wrote");
    assert!(home.join(".loci/wal/egress.disabled").exists());
    // A read the disabled writer skipped is not marked seen: the next enabled read records it.
    run(&home, &read_payload("s1", &wf, &note), &[]);
    assert_eq!(
        frames(&home).len(),
        1,
        "a skipped read was remembered as receipted"
    );
}

#[test]
fn a_file_read_again_after_it_changed_is_receipted_again() {
    let (home, wf) = setup("changed");
    let note = wf.join("rooms/work/note-secret-name.md");
    run(&home, &read_payload("s1", &wf, &note), &[]);
    fs::write(&note, "v2, different bytes\n").unwrap();
    run(&home, &read_payload("s1", &wf, &note), &[]);
    let f = frames(&home);
    assert_eq!(f.len(), 2, "new bytes went to the model with no receipt");
    assert_eq!(f[1]["payload_hash"], sha256_hex(b"v2, different bytes\n"));
}

#[test]
fn session_start_in_a_nested_workfolder_receipts_the_outer_entry_file_too() {
    let (home, wf) = setup("nested");
    let inner = wf.join("inner");
    fs::create_dir_all(inner.join("rooms/b")).unwrap();
    fs::write(inner.join("WORKFOLDER.md"), "# inner\n").unwrap();
    fs::write(inner.join("CLAUDE.md"), "# inner entry\n").unwrap();
    fs::write(inner.join("rooms/b/CLAUDE.md"), "# b\n").unwrap();
    run(&home, &start_payload("s1", &inner.join("rooms/b")), &[]);
    assert_eq!(
        frames(&home).len(),
        3,
        "b, inner, and the outer workfolder's entry file"
    );
}

#[test]
fn a_read_seen_before_it_ran_is_not_receipted() {
    let (home, wf) = setup("pretool");
    let note = wf.join("rooms/work/note-secret-name.md");
    let pre = read_payload("s1", &wf, &note).replace("\"PostToolUse\"", "\"PreToolUse\"");
    let o = run(&home, &pre, &[]);
    assert_eq!(o.status.code(), Some(0));
    assert!(
        !wal(&home).exists(),
        "a Read that may yet be denied was receipted"
    );
}

#[test]
fn only_the_top_level_session_id_keys_the_dedupe() {
    let (home, wf) = setup("toplevel");
    let note = wf.join("rooms/work/note-secret-name.md");
    // A nested `session_id` written before the real one, as a crafted payload could.
    let p = |s: &str| {
        format!(
            r#"{{"tool_input":{{"session_id":"zz","file_path":{f}}},"session_id":"{s}","cwd":{c},"hook_event_name":"PostToolUse","tool_name":"Read"}}"#,
            f = serde_json::json!(note),
            c = serde_json::json!(wf),
        )
    };
    run(&home, &p("s1"), &[]);
    run(&home, &p("s2"), &[]);
    assert_eq!(frames(&home).len(), 2, "two sessions shared one seen-file");
}

#[test]
fn the_snippet_never_writes_its_marker_through_a_link() {
    let (home, wf) = setup("snippetlink");
    let note = wf.join("rooms/work/note-secret-name.md");
    fs::create_dir_all(home.join(".loci/wal")).unwrap();
    let victim = home.join("victim.txt");
    fs::write(&victim, "untouched\n").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&victim, home.join(".loci/wal/egress.degraded")).unwrap();
    let o = run_snippet(&home, "/usr/bin:/bin", &read_payload("s1", &wf, &note));
    assert_eq!(o.status.code(), Some(0), "the snippet blocked the read");
    assert_eq!(fs::read_to_string(&victim).unwrap(), "untouched\n");
}

#[test]
fn a_linked_seen_folder_is_not_written_through() {
    let (home, wf) = setup("seenlink");
    let note = wf.join("rooms/work/note-secret-name.md");
    let elsewhere = home.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::create_dir_all(home.join(".loci/wal")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&elsewhere, home.join(".loci/wal/receipt-seen")).unwrap();
    let o = run(&home, &read_payload("s1", &wf, &note), &[]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(frames(&home).len(), 1, "the receipt itself still lands");
    assert_eq!(
        fs::read_dir(&elsewhere).unwrap().count(),
        0,
        "a seen-file was written through the link"
    );
}

#[test]
fn a_payload_shape_the_hook_does_not_know_leaves_a_degraded_line() {
    let (home, wf) = setup("shape");
    let note = wf.join("rooms/work/note-secret-name.md");
    let marker = home.join(".loci/wal/egress.degraded");
    let lines = || {
        fs::read_to_string(&marker)
            .unwrap_or_default()
            .lines()
            .count()
    };
    let renamed_event = read_payload("s1", &wf, &note).replace("hook_event_name", "event");
    let renamed_path = read_payload("s1", &wf, &note).replace("\"file_path\"", "\"path\"");
    for (n, payload) in [renamed_event, renamed_path, "not json".to_string()]
        .iter()
        .enumerate()
    {
        let o = run(&home, payload, &[]);
        assert_eq!(
            o.status.code(),
            Some(0),
            "an unknown shape blocked the read"
        );
        assert_eq!(lines(), n + 1, "an unknown shape left no trace: {payload}");
    }
    assert!(fs::read_to_string(&marker)
        .unwrap()
        .lines()
        .all(|l| l.ends_with(" payload-unrecognized")));
    assert!(!wal(&home).exists());
    // Nothing on stdin, and a hook event this writer deliberately skips, are not shape changes.
    run(&home, "", &[]);
    run(
        &home,
        &read_payload("s1", &wf, &note).replace("\"PostToolUse\"", "\"PreToolUse\""),
        &[],
    );
    assert_eq!(lines(), 3);
}
