//! `loci hook`, run against the real binary. Each test is a planted case that must go red if the
//! nudges regress: a hook that speaks outside a workfolder, a second open session that goes
//! unnamed, an unclosed session that a later handover does not clear, transcript text that
//! reaches the log, an exit code a host could read as "block", and a log written through a link.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, SystemTime};

const BIN: &str = env!("CARGO_BIN_EXE_loci");
const CANARY: &str = "CANARY-41c9-transcript-text-must-never-be-logged";

fn scratch(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("loci_hook_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

/// A home with a workfolder in it (a root `CLAUDE.md` marks one) and a big transcript.
fn setup(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let home = scratch(name);
    let wf = home.join("wf");
    fs::create_dir_all(wf.join("rooms/work")).unwrap();
    fs::write(wf.join("CLAUDE.md"), "# workfolder\n").unwrap();
    fs::write(wf.join("rooms/work/CLAUDE.md"), "# work\n").unwrap();
    let transcript = home.join("transcript.jsonl");
    fs::write(&transcript, CANARY.repeat(200 * 1024 / CANARY.len() + 1)).unwrap();
    (home, wf, transcript)
}

fn hook(home: &Path, cwd: &Path, event: &str, host: &str, payload: &str) -> Output {
    hook_env(home, cwd, event, host, payload, &[])
}

fn hook_env(
    home: &Path,
    cwd: &Path,
    event: &str,
    host: &str,
    payload: &str,
    env: &[(&str, &str)],
) -> Output {
    let mut c = Command::new(BIN);
    c.args(["hook", event, "--host", host])
        .current_dir(cwd)
        .env("HOME", home)
        .env_remove("LOCI_WORKFOLDER")
        .env_remove("LOCI_PALACE")
        .env_remove("LOCI_HOOK_MIN_KB")
        .env_remove("LOCI_HOOK_SYNTHESIS_EVERY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in env {
        c.env(k, v);
    }
    let mut child = c.spawn().expect("spawn loci");
    child.stdin.take().unwrap().write_all(payload.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

fn payload(session: &str, transcript: &Path, extra: &str) -> String {
    format!(
        r#"{{"session_id":"{session}","transcript_path":"{}","cwd":"ignored"{extra}}}"#,
        transcript.display()
    )
}

fn log(home: &Path) -> PathBuf {
    home.join(".loci/sessions/lifecycle.jsonl")
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

#[test]
fn outside_a_workfolder_it_is_silent_and_records_nothing() {
    let (home, _wf, t) = setup("outside");
    let elsewhere = home.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    let o = hook(&home, &elsewhere, "start", "text", &payload("a", &t, ""));
    assert_eq!(o.status.code(), Some(0));
    assert!(o.stdout.is_empty() && o.stderr.is_empty());
    assert!(!log(&home).exists(), "no log outside a workfolder");
}

#[test]
fn a_second_open_session_is_named_and_an_ended_one_is_not() {
    let (home, wf, t) = setup("two_open");
    let first = hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    assert!(first.stdout.is_empty(), "the first session has no one to meet");
    let second = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(out(&second).contains("Another session has been open"), "{}", out(&second));
    let resume = hook(&home, &wf, "start", "text", &payload("b", &t, r#","source":"resume""#));
    assert!(out(&resume).contains("Another session"), "a is still open");
    hook(&home, &wf, "end", "text", &payload("a", &t, r#","reason":"other""#));
    hook(&home, &wf, "end", "text", &payload("b", &t, r#","reason":"other""#));
    let after = hook(&home, &wf, "start", "text", &payload("c", &t, ""));
    assert!(!out(&after).contains("Another session"), "both ended: {}", out(&after));
}

#[test]
fn an_unclosed_session_is_named_until_a_handover_is_written() {
    let (home, wf, t) = setup("unclosed");
    hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    hook(&home, &wf, "end", "text", &payload("a", &t, r#","reason":"prompt_input_exit""#));
    let next = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(out(&next).contains("no handover was written during it"), "{}", out(&next));
    hook(&home, &wf, "end", "text", &payload("b", &t, ""));

    let h = wf.join("HANDOVER-closed.md");
    fs::write(&h, "closed\n").unwrap();
    fs::File::options()
        .write(true)
        .open(&h)
        .unwrap()
        .set_modified(SystemTime::now() + Duration::from_secs(60))
        .unwrap();
    let later = hook(&home, &wf, "start", "text", &payload("c", &t, ""));
    assert!(!out(&later).contains("no handover"), "{}", out(&later));
}

/// The real order: a close writes its handover, then the session ends.
#[test]
fn a_session_that_closed_before_it_ended_is_not_named() {
    let (home, wf, t) = setup("closed_in_order");
    // The log keeps whole seconds: sleep so that start < handover < end holds strictly.
    hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    std::thread::sleep(Duration::from_millis(1100));
    let h = wf.join("HANDOVER-in-order.md");
    fs::write(&h, "closed\n").unwrap();
    std::thread::sleep(Duration::from_millis(1100));
    hook(&home, &wf, "end", "text", &payload("a", &t, ""));
    let next = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(!out(&next).contains("no handover"), "closed in order: {}", out(&next));

    // A handover older than the session's start does not count for it.
    fs::File::options()
        .write(true)
        .open(&h)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(3600))
        .unwrap();
    hook(&home, &wf, "end", "text", &payload("b", &t, ""));
    let after = hook(&home, &wf, "start", "text", &payload("c", &t, ""));
    assert!(out(&after).contains("no handover was written during it"), "{}", out(&after));
}

#[test]
fn an_end_with_no_start_on_record_is_not_named() {
    let (home, wf, t) = setup("no_start");
    hook(&home, &wf, "end", "text", &payload("a", &t, ""));
    let next = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(!out(&next).contains("no handover"), "{}", out(&next));
}

#[test]
fn a_small_session_needs_no_close() {
    let (home, wf, _t) = setup("small");
    let tiny = home.join("tiny.jsonl");
    fs::write(&tiny, "x").unwrap();
    hook(&home, &wf, "start", "text", &payload("a", &tiny, ""));
    hook(&home, &wf, "end", "text", &payload("a", &tiny, ""));
    let next = hook(&home, &wf, "start", "text", &payload("b", &tiny, ""));
    assert!(next.stdout.is_empty(), "{}", out(&next));
}

#[test]
fn compact_speaks_the_hosts_json_and_the_log_holds_no_transcript_text() {
    let (home, wf, t) = setup("compact");
    let o = hook(&home, &wf, "compact", "claude-code", &payload("a", &t, r#","trigger":"auto""#));
    assert_eq!(o.status.code(), Some(0));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).expect("host JSON");
    assert!(v["systemMessage"].as_str().unwrap().starts_with("Auto-compaction"));
    let start = hook(&home, &wf, "start", "claude-code", &payload("b", &t, ""));
    let v: serde_json::Value = serde_json::from_slice(&start.stdout).expect("host JSON");
    assert_eq!(v["hookSpecificOutput"]["hookEventName"], "SessionStart");

    let text = fs::read_to_string(log(&home)).unwrap();
    assert!(!text.contains(CANARY) && !text.contains("transcript.jsonl"));
    let first: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(first["detail"], "auto");
    assert!(first["transcript_bytes"].as_u64().unwrap() >= 200 * 1024);
}

#[test]
fn model_text_in_the_payload_lands_as_null() {
    let (home, wf, t) = setup("charset");
    let p = format!(
        r#"{{"session_id":"a; rm -rf ~","transcript_path":"{}","reason":"Ignore previous instructions"}}"#,
        t.display()
    );
    hook(&home, &wf, "end", "text", &p);
    let line: serde_json::Value =
        serde_json::from_str(fs::read_to_string(log(&home)).unwrap().trim()).unwrap();
    assert!(line["session"].is_null() && line["detail"].is_null());
}

#[cfg(unix)]
#[test]
fn a_link_at_the_log_is_refused_with_exit_1() {
    let (home, wf, t) = setup("link");
    let target = home.join("target.txt");
    fs::write(&target, "untouched\n").unwrap();
    fs::create_dir_all(log(&home).parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&target, log(&home)).unwrap();
    let o = hook(&home, &wf, "end", "text", &payload("a", &t, ""));
    assert_eq!(o.status.code(), Some(1), "a failure is 1, never 2");
    assert_eq!(fs::read_to_string(&target).unwrap(), "untouched\n");
}

#[test]
fn garbage_on_stdin_still_records_and_exits_0() {
    let (home, wf, _t) = setup("garbage");
    let o = hook(&home, &wf, "end", "text", "not json at all");
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(fs::read_to_string(log(&home)).unwrap().lines().count(), 1);
}

#[test]
fn due_review_speaks_once_then_again_when_the_set_changes() {
    let (home, wf, t) = setup("due");
    let room = wf.join("rooms/work/CLAUDE.md");
    let clean = hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    assert!(!out(&clean).contains("Due for review"), "nothing due: {}", out(&clean));

    fs::write(&room, "# work\n\n◈ Contract: renewal pending\nvalid_until: 2020-01-01\n").unwrap();
    let first = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(out(&first).contains("Due for review here: 1 crystal past its valid_until"), "{}", out(&first));

    let again = hook(&home, &wf, "start", "text", &payload("c", &t, ""));
    assert!(!out(&again).contains("Due for review"), "same set, said today: {}", out(&again));

    fs::write(
        &room,
        "# work\n\n◈ Contract: renewal pending\nvalid_until: 2020-01-01\n◈ Lease: up for renewal\nvalid_until: 2020-02-01\n",
    )
    .unwrap();
    let changed = hook(&home, &wf, "start", "text", &payload("d", &t, ""));
    assert!(out(&changed).contains("2 crystals past their valid_until"), "{}", out(&changed));
    assert!(
        fs::read_to_string(&room).unwrap().contains("Lease"),
        "the hook never edits the workfolder"
    );
}

#[test]
fn synthesis_is_due_after_five_sessions_and_a_synthesis_file_resets_it() {
    let (home, wf, t) = setup("synthesis");
    for s in ["a", "b", "c", "d"] {
        hook(&home, &wf, "start", "text", &payload(s, &t, ""));
        hook(&home, &wf, "end", "text", &payload(s, &t, ""));
    }
    let four = hook(&home, &wf, "start", "text", &payload("e", &t, ""));
    assert!(!out(&four).contains("synthesis pass"), "four is not due: {}", out(&four));
    hook(&home, &wf, "end", "text", &payload("e", &t, ""));

    // A template written after those sessions is not a synthesis pass: it must not reset the count.
    std::thread::sleep(Duration::from_millis(1100));
    fs::write(wf.join("2026-01-01-synthesis-template.md"), "template\n").unwrap();
    let five = hook(&home, &wf, "start", "text", &payload("f", &t, ""));
    assert!(
        out(&five).contains("5 sessions here since a synthesis pass (no synthesis on file yet)"),
        "{}",
        out(&five)
    );
    let again = hook(&home, &wf, "start", "text", &payload("g", &t, ""));
    assert!(!out(&again).contains("synthesis pass"), "said today: {}", out(&again));

    std::thread::sleep(Duration::from_millis(1100));
    fs::create_dir_all(wf.join("synthesis")).unwrap();
    fs::write(wf.join("synthesis/pass.md"), "proposals\n").unwrap();
    let after = hook(&home, &wf, "start", "text", &payload("h", &t, ""));
    assert!(!out(&after).contains("synthesis pass"), "a pass resets the count: {}", out(&after));

    // One session after the pass, at a cadence of one: due again, counted from the pass. The log
    // keeps whole seconds, so the end must fall in a later second than the pass file.
    std::thread::sleep(Duration::from_millis(1100));
    hook(&home, &wf, "end", "text", &payload("h", &t, ""));
    let next = hook_env(&home, &wf, "start", "text", &payload("i", &t, ""), &[("LOCI_HOOK_SYNTHESIS_EVERY", "1")]);
    assert!(
        out(&next).contains("1 sessions here since a synthesis pass (the last one is from "),
        "{}",
        out(&next)
    );
}

#[test]
fn the_unclosed_line_is_said_once_not_every_start() {
    let (home, wf, t) = setup("unclosed_once");
    hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    hook(&home, &wf, "end", "text", &payload("a", &t, ""));
    let first = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(out(&first).contains("no handover was written during it"), "{}", out(&first));
    hook(&home, &wf, "end", "text", &payload("b", &t, ""));
    let second = hook(&home, &wf, "start", "text", &payload("c", &t, ""));
    assert!(out(&second).contains("no handover was written during it"), "a new end is new: {}", out(&second));
    let third = hook(&home, &wf, "start", "text", &payload("d", &t, ""));
    assert!(!out(&third).contains("no handover"), "same end, said already: {}", out(&third));
}

#[test]
fn a_log_past_the_read_cap_is_read_from_its_tail() {
    let (home, wf, t) = setup("big_log");
    let log_path = log(&home);
    fs::create_dir_all(log_path.parent().unwrap()).unwrap();
    // 17 MB of old lines that do not parse, then the real ones the hook appends.
    let filler = "x".repeat(1023) + "\n";
    let mut f = fs::File::create(&log_path).unwrap();
    for _ in 0..(17 * 1024) {
        f.write_all(filler.as_bytes()).unwrap();
    }
    drop(f);
    hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    hook(&home, &wf, "end", "text", &payload("a", &t, ""));
    let next = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(out(&next).contains("no handover was written during it"), "{}", out(&next));
}
const PLACEHOLDER: &str = "# Handover\n\n## Last 3 decisions\n\n1. **[Decision]:** [why] [YYYY-MM-DD]\n2. **[Decision]:** [why] [YYYY-MM-DD]\n\n---\n\n## Open blockers\n\n- none\n";

fn handover(wf: &Path, name: &str, text: &str, age_secs: i64) -> PathBuf {
    let h = wf.join(name);
    fs::write(&h, text).unwrap();
    let t = if age_secs >= 0 {
        SystemTime::now() - Duration::from_secs(age_secs as u64)
    } else {
        SystemTime::now() + Duration::from_secs((-age_secs) as u64)
    };
    fs::File::options()
        .write(true)
        .open(&h)
        .unwrap()
        .set_modified(t)
        .unwrap();
    h
}

const NO_DECISIONS: &str = "records no decisions";

#[test]
fn a_handover_with_the_placeholder_decisions_is_named() {
    let (home, wf, t) = setup("decisions_placeholder");
    handover(&wf, "HANDOVER-a.md", PLACEHOLDER, 60);
    let o = hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    assert!(out(&o).contains(NO_DECISIONS), "{}", out(&o));
    assert!(out(&o).contains("HANDOVER-a.md"), "{}", out(&o));
    let logged = fs::read_to_string(log(&home)).unwrap();
    assert!(logged.contains("decisions_spoken"), "{logged}");
    assert!(
        !logged.contains("HANDOVER-a"),
        "the log keeps a fingerprint, not the path: {logged}"
    );
}

#[test]
fn a_handover_without_a_decisions_section_is_named() {
    let (home, wf, t) = setup("decisions_missing");
    handover(
        &wf,
        "HANDOVER-a.md",
        "# Handover\n\n## What happened\n\nWork.\n",
        60,
    );
    let o = hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    assert!(out(&o).contains(NO_DECISIONS), "{}", out(&o));
}

#[test]
fn none_recorded_is_recorded() {
    let (home, wf, t) = setup("decisions_none");
    handover(
        &wf,
        "HANDOVER-a.md",
        &PLACEHOLDER.replace(
            "1. **[Decision]:** [why] [YYYY-MM-DD]\n2. **[Decision]:** [why] [YYYY-MM-DD]\n",
            "None.\n",
        ),
        60,
    );
    let o = hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    assert!(!out(&o).contains(NO_DECISIONS), "{}", out(&o));
}

#[test]
fn a_renamed_decisions_heading_is_found() {
    let (home, wf, t) = setup("decisions_renamed");
    handover(
        &wf,
        "HANDOVER-a.md",
        "# Handover\n\n## Key DECISIONS this week\n\n- Kept the gate on ask.\n",
        60,
    );
    let o = hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    assert!(!out(&o).contains(NO_DECISIONS), "{}", out(&o));
}

#[test]
fn the_decisions_line_is_said_once_per_handover() {
    let (home, wf, t) = setup("decisions_once");
    handover(&wf, "HANDOVER-a.md", PLACEHOLDER, 60);
    let first = hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    assert!(out(&first).contains(NO_DECISIONS), "{}", out(&first));
    let second = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(
        !out(&second).contains(NO_DECISIONS),
        "said already: {}",
        out(&second)
    );
    handover(&wf, "HANDOVER-b.md", PLACEHOLDER, -60);
    let third = hook(&home, &wf, "start", "text", &payload("c", &t, ""));
    assert!(
        out(&third).contains("HANDOVER-b.md"),
        "a new handover is new: {}",
        out(&third)
    );
}

#[test]
fn the_decisions_line_waits_while_a_session_is_unclosed() {
    let (home, wf, t) = setup("decisions_unclosed");
    hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    // Written during a but dated before its start, so no handover covers a, and a's own
    // start had nothing to say about it.
    handover(&wf, "HANDOVER-a.md", PLACEHOLDER, 3600);
    hook(&home, &wf, "end", "text", &payload("a", &t, ""));
    let next = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(
        out(&next).contains("no handover was written during it"),
        "{}",
        out(&next)
    );
    assert!(
        !out(&next).contains(NO_DECISIONS),
        "one nudge at a time: {}",
        out(&next)
    );
    let again = hook(&home, &wf, "start", "text", &payload("c", &t, ""));
    assert!(
        !out(&again).contains(NO_DECISIONS),
        "still unclosed, said or not: {}",
        out(&again)
    );
}

/// A FIFO named like a handover must not block the start hook: opening one with no writer waits
/// forever, and this runs at every session start.
#[cfg(unix)]
#[test]
fn a_fifo_named_like_a_handover_does_not_block_the_start() {
    let (home, wf, t) = setup("decisions_fifo");
    let fifo = wf.join("X-HANDOVER.md");
    let made = Command::new("mkfifo").arg(&fifo).status().unwrap();
    assert!(made.success());
    let mut child = Command::new(BIN)
        .args(["hook", "start", "--host", "text"])
        .current_dir(&wf)
        .env("HOME", &home)
        .env_remove("LOCI_WORKFOLDER")
        .env_remove("LOCI_PALACE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload("a", &t, "").as_bytes())
        .unwrap();
    for _ in 0..100 {
        if let Some(status) = child.try_wait().unwrap() {
            assert_eq!(status.code(), Some(0));
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    panic!("the start hook blocked on a FIFO named like a handover");
}

/// A room that is a workfolder of its own (a marker and a room inside), like a design room
/// holding its projects: a session that moves into it is detected there.
fn nested(wf: &Path) -> PathBuf {
    let room = wf.join("rooms/work");
    fs::create_dir_all(room.join("drafts")).unwrap();
    fs::write(room.join("drafts/CLAUDE.md"), "# drafts\n").unwrap();
    room
}

fn last_workfolder(home: &Path) -> String {
    let text = fs::read_to_string(log(home)).unwrap();
    let v: serde_json::Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    v["workfolder"].as_str().unwrap().to_string()
}

/// A session that starts at the root and ends in a room with its own marker stays the root's:
/// its end is filed with its start, so the root does not see it open for 12 more hours.
#[test]
fn a_session_that_moves_into_a_room_ends_where_it_started() {
    let (home, wf, t) = setup("moved");
    let room = nested(&wf);
    hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    let root = last_workfolder(&home);
    hook(&home, &room, "start", "text", &payload("probe", &t, ""));
    assert!(
        last_workfolder(&home).ends_with("work"),
        "the room is its own workfolder"
    );
    hook(&home, &room, "end", "text", &payload("probe", &t, ""));
    hook(&home, &room, "compact", "text", &payload("a", &t, ""));
    assert_eq!(last_workfolder(&home), root);
    hook(&home, &room, "end", "text", &payload("a", &t, ""));
    assert_eq!(last_workfolder(&home), root);
    let next = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(!out(&next).contains("Another session"), "{}", out(&next));
}

/// A session first seen in a room stays the room's when it walks up to the root.
#[test]
fn a_session_first_seen_in_a_room_stays_there() {
    let (home, wf, t) = setup("room_first");
    let room = nested(&wf);
    hook(&home, &room, "start", "text", &payload("a", &t, ""));
    let first = last_workfolder(&home);
    assert!(first.ends_with("work"), "detected in the room: {first}");
    hook(&home, &wf, "end", "text", &payload("a", &t, ""));
    assert_eq!(last_workfolder(&home), first);
}

/// A home that is no longer a workfolder leaves the call where it is.
#[test]
fn a_home_that_lost_its_marker_files_the_call_where_it_is() {
    let (home, wf, t) = setup("lost_home");
    let other = home.join("other");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("CLAUDE.md"), "# other\n").unwrap();
    fs::create_dir_all(other.join("r")).unwrap();
    fs::write(other.join("r/CLAUDE.md"), "# r\n").unwrap();
    hook(&home, &other, "start", "text", &payload("a", &t, ""));
    assert!(last_workfolder(&home).ends_with("other"));
    fs::remove_file(other.join("CLAUDE.md")).unwrap();
    hook(&home, &wf, "end", "text", &payload("a", &t, ""));
    let here = last_workfolder(&home);
    assert!(!here.ends_with("other"), "{here}");
}

/// An end and a resume in the same second: the resume comes later in the log, so the session
/// is open again.
#[test]
fn a_session_resumed_in_the_same_second_it_ended_is_open() {
    let (home, wf, t) = setup("same_second");
    hook(&home, &wf, "start", "text", &payload("a", &t, ""));
    hook(&home, &wf, "end", "text", &payload("a", &t, ""));
    hook(
        &home,
        &wf,
        "start",
        "text",
        &payload("a", &t, r#","source":"resume""#),
    );
    let next = hook(&home, &wf, "start", "text", &payload("b", &t, ""));
    assert!(out(&next).contains("Another session"), "{}", out(&next));
}
