//! `loci audit` names the writers it saw and what none of them covers. Planted cases that must
//! go red if audit regresses: two writers in a log, an empty log, a window with no frames, and a
//! log value carrying terminal escapes.

use loci_wal::{EgressClass, Frame, Wal};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_loci");
const NOT_EVIDENCE: &str = "an empty receipt is not evidence that nothing left the device";

fn scratch(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("loci_auditw_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn loci(home: &Path, args: &[&str], stdin: &[u8]) -> Output {
    let mut child = Command::new(BIN)
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env_remove("LOCI_WAL_DISABLED")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn loci");
    child.stdin.take().unwrap().write_all(stdin).unwrap();
    let o = child.wait_with_output().unwrap();
    assert_eq!(
        o.status.code(),
        Some(0),
        "{args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    o
}

/// One frame written through the log library, so these tests need no `loci` command that writes.
fn frame(wal: &Path, event: &str, dest: &str) {
    Wal::open(wal)
        .append(Frame {
            seq: 0,
            ts: "2026-12-12T00:00:00Z".into(),
            event_type: event.into(),
            egress_class: EgressClass::ExternalCloud,
            dest_host: dest.into(),
            prev_frame_hash: String::new(),
            payload_hash: None,
            byte_count: None,
            consent_ref: None,
        })
        .unwrap();
}

fn audit(home: &Path, wal: &Path, extra: &[&str]) -> (serde_json::Value, String) {
    let w = wal.to_str().unwrap();
    let mut j = vec!["--json", "audit", "--wal", w];
    j.extend_from_slice(extra);
    let json = serde_json::from_slice(&loci(home, &j, b"").stdout).expect("audit json");
    let mut t = vec!["audit", "--wal", w];
    t.extend_from_slice(extra);
    let text = String::from_utf8(loci(home, &t, b"").stdout).unwrap();
    (json, text)
}

#[test]
fn a_log_with_two_writers_lists_both_and_what_neither_covers() {
    let home = scratch("two");
    let wal = home.join("egress.jsonl");
    frame(&wal, "hook.claude-code.read", "api.example.com");
    frame(&wal, "hook.claude-code.session-start", "api.example.com");
    frame(&wal, "hook.codex.read", "api.example.com");
    let (j, text) = audit(&home, &wal, &[]);
    let writers: Vec<(String, u64)> = j["writers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| {
            (
                w["writer"].as_str().unwrap().to_string(),
                w["events"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        writers,
        vec![("hook.claude-code".into(), 2), ("hook.codex".into(), 1)]
    );
    assert!(j["note"].is_null());
    assert!(j["not_covered"]
        .as_str()
        .unwrap()
        .contains("other agent hosts"));
    assert!(
        text.contains("writer seen    : hook.claude-code (2 events"),
        "{text}"
    );
    assert!(
        text.contains("writer seen    : hook.codex (1 events"),
        "{text}"
    );
    assert!(text.contains("not covered    : "), "{text}");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn an_empty_log_with_no_writer_still_says_not_evidence() {
    let home = scratch("empty");
    let wal = home.join("egress.jsonl");
    let (j, text) = audit(&home, &wal, &[]);
    assert_eq!(j["frames"], 0);
    assert_eq!(j["writers"], serde_json::json!([]));
    assert!(j["not_covered"].is_null());
    assert!(j["note"].as_str().unwrap().contains(NOT_EVIDENCE));
    assert!(text.contains(NOT_EVIDENCE), "{text}");
    assert!(!text.contains("writer seen"), "{text}");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_window_with_no_frames_names_no_writer_and_says_not_evidence() {
    let home = scratch("window");
    let wal = home.join("egress.jsonl");
    frame(&wal, "hook.claude-code.read", "api.example.com");
    let (j, text) = audit(&home, &wal, &["--since", "2999-01-01T00:00:00Z"]);
    assert_eq!(j["frames"], 0);
    assert_eq!(j["writers"], serde_json::json!([]));
    assert!(j["note"].as_str().unwrap().contains(NOT_EVIDENCE));
    assert!(
        text.contains("0 in the window (1 in the log, chain: ok)"),
        "{text}"
    );
    assert!(text.contains(NOT_EVIDENCE), "{text}");
    assert!(!text.contains("writer seen"), "{text}");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn log_values_with_terminal_escapes_print_escaped() {
    // A log can come from anywhere; audit must not pass its bytes to the terminal raw.
    let home = scratch("esc");
    let wal = home.join("egress.jsonl");
    frame(
        &wal,
        "x\u{1b}]8;;https://evil.example\u{7}\u{202e}\u{9b}31m.read",
        "h\u{1b}[2J",
    );
    let (_, text) = audit(&home, &wal, &[]);
    for c in ['\u{1b}', '\u{202e}', '\u{9b}'] {
        assert!(!text.contains(c), "raw {c:?} on stdout:\n{text:?}");
    }
    assert!(text.contains("writer seen"), "{text}");
    let _ = fs::remove_dir_all(&home);
}

fn loci_raw(home: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .output()
        .unwrap()
}

#[test]
fn a_since_that_is_not_a_time_is_refused_and_an_offset_is_moved_to_utc() {
    let home = scratch("since");
    let wal = home.join("egress.jsonl");
    frame(&wal, "hook.claude-code.read", "api.example.com");
    let w = wal.to_str().unwrap();
    for bad in ["yesterday", "2026", "2026-13-45T00:00:00Z", "\u{1b}[2Jx"] {
        let o = loci_raw(&home, &["audit", "--wal", w, "--since", bad]);
        assert_eq!(o.status.code(), Some(3), "{bad:?} must be bad input");
        assert!(o.stdout.is_empty());
        assert!(!o.stderr.contains(&0x1b));
    }
    // A date alone is its midnight UTC; an offset compares as the UTC instant it names.
    let (j, _) = audit(&home, &wal, &["--since", "2026-01-01"]);
    assert_eq!(j["since"], "2026-01-01T00:00:00Z");
    assert_eq!(j["frames"], 1);
    let (j, _) = audit(&home, &wal, &["--since", "2999-01-01T01:00:00+01:00"]);
    assert_eq!(j["since"], "2999-01-01T00:00:00Z");
    assert_eq!(j["frames"], 0);
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn an_empty_window_still_shows_a_broken_chain() {
    let home = scratch("brokenwin");
    let wal = home.join("egress.jsonl");
    frame(&wal, "hook.claude-code.read", "api.example.com");
    frame(&wal, "hook.claude-code.read", "api.example.com");
    // Edit the first frame: the second frame's link breaks.
    let text = fs::read_to_string(&wal).unwrap();
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let mut f0: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
    f0["ts"] = "2000-01-01T00:00:00Z".into();
    lines[0] = f0.to_string();
    fs::write(&wal, lines.join("\n") + "\n").unwrap();
    let (j, text) = audit(&home, &wal, &["--since", "2999-01-01"]);
    assert_eq!(j["chain_ok"], false);
    assert!(text.contains("chain: BROKEN at seq 1"), "{text}");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_latest_disabled_stamp_is_the_one_reported() {
    // One stamp per suppressed record, oldest first. The writer is another program, so the marker
    // is written by hand here.
    let home = scratch("stamps");
    let wal = home.join("egress.jsonl");
    fs::write(
        home.join("egress.disabled"),
        "2026-01-01T00:00:00Z\n2026-12-12T17:00:00Z\n\n",
    )
    .unwrap();
    let (json, text) = audit(&home, &wal, &[]);
    assert_eq!(json["disabled_at"], "2026-12-12T17:00:00Z");
    assert!(text.contains("2026-12-12T17:00:00Z"), "{text}");
    assert!(!text.contains("2026-01-01T00:00:00Z"), "{text}");

    let (json, _) = audit(&home, &wal, &["--since", "2026-06-01T00:00:00Z"]);
    assert_eq!(json["disabled_at"], "2026-12-12T17:00:00Z");
    let (json, text) = audit(&home, &wal, &["--since", "2026-12-13T00:00:00Z"]);
    assert!(json["disabled_at"].is_null(), "{json}");
    assert!(!text.contains("DISABLED"), "{text}");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn marker_values_print_escaped() {
    // The markers sit beside the log, so whoever hands over the log hands over these too.
    let home = scratch("markers");
    let wal = home.join("egress.jsonl");
    fs::write(
        home.join("egress.disabled"),
        "2026-12-12T17:00:00Z\u{1b}]8;;https://evil.example\u{7}click\n",
    )
    .unwrap();
    fs::write(
        home.join("egress.degraded"),
        "2026-12-12T17:00:00Z\u{1b}[31mFAKE write-failed\n",
    )
    .unwrap();
    let (_, text) = audit(&home, &wal, &[]);
    assert!(text.contains("DISABLED"), "{text}");
    assert!(text.contains("failed to write"), "{text}");
    assert!(!text.contains('\u{1b}'), "raw ESC on stdout:\n{text:?}");
    let _ = fs::remove_dir_all(&home);
}
