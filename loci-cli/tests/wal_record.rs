//! `loci wal record`, run against the real binary. Each test is a planted case that must go red
//! if the writer regresses: a payload that leaks into the log, a chain that forks under parallel
//! writers, a failed write that leaves no trace, a disabled writer that still writes, and model
//! text that reaches the log through a flag.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_loci");
const CANARY: &str = "CANARY-7f3a91-planted-secret-must-never-be-logged";

fn scratch(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("loci_walrec_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

/// Run `loci` with `stdin` piped in, an empty home, and the writer not disabled unless asked.
fn loci(home: &Path, args: &[&str], stdin: &[u8], env: &[(&str, &str)]) -> Output {
    let mut c = Command::new(BIN);
    c.args(args)
        .current_dir(home)
        .env("HOME", home)
        .env_remove("LOCI_WAL_DISABLED")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in env {
        c.env(k, v);
    }
    let mut child = c.spawn().expect("spawn loci");
    let sent = child.stdin.take().unwrap().write_all(stdin);
    let out = child.wait_with_output().unwrap();
    // A refused call exits before it reads stdin, so the pipe may close under this write. That is
    // allowed only when loci refused: a call that succeeds must have read the whole payload.
    if let Err(e) = sent {
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "{e}");
        assert!(
            !out.status.success(),
            "loci succeeded without reading its payload"
        );
    }
    out
}

fn record(home: &Path, wal: &Path, event: &str, stdin: &[u8], env: &[(&str, &str)]) -> Output {
    loci(
        home,
        &[
            "--json",
            "wal",
            "record",
            "--class",
            "external-cloud",
            "--dest",
            "api.example.com",
            "--event",
            event,
            "--wal",
            wal.to_str().unwrap(),
        ],
        stdin,
        env,
    )
}

fn audit(home: &Path, wal: &Path) -> serde_json::Value {
    let o = loci(
        home,
        &["--json", "audit", "--wal", wal.to_str().unwrap()],
        b"",
        &[],
    );
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    serde_json::from_slice(&o.stdout).expect("audit json")
}

fn read_or_empty(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}

#[test]
fn a_planted_secret_on_stdin_never_reaches_the_log() {
    let home = scratch("canary");
    let wal = home.join("wal/egress.jsonl");
    let payload = format!("line one\n{CANARY}\nline three\n");
    let o = record(&home, &wal, "hook.test.read", payload.as_bytes(), &[]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let out: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(out["recorded"], true);
    assert_eq!(out["seq"], 0);

    let log = fs::read_to_string(&wal).unwrap();
    for (what, text) in [
        ("log", log.as_str()),
        ("stdout", &String::from_utf8_lossy(&o.stdout)),
        ("stderr", &String::from_utf8_lossy(&o.stderr)),
        (
            "degraded",
            &read_or_empty(&wal.with_file_name("egress.degraded")),
        ),
    ] {
        assert!(
            !text.contains("CANARY"),
            "{what} carries the payload:\n{text}"
        );
    }
    // The frame still accounts for the content: a hash and a byte count, nothing else.
    let frame: serde_json::Value = serde_json::from_str(log.lines().next().unwrap()).unwrap();
    assert_eq!(frame["byte_count"], payload.len() as u64);
    assert_eq!(frame["payload_hash"].as_str().unwrap().len(), 64);
    assert_eq!(frame["event_type"], "hook.test.read");
    assert_eq!(frame["egress_class"], "external_cloud");
    assert!(frame["ts"].as_str().unwrap().ends_with('Z'));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&wal).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "a new log is owner-only");
        let dmode = fs::metadata(wal.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(dmode, 0o700, "a new log directory is owner-only");
    }
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_hundred_appends_from_four_parallel_writers_keep_one_chain() {
    let home = scratch("parallel");
    let wal = home.join("egress.jsonl");
    let handles: Vec<_> = (0..4)
        .map(|w| {
            let (home, wal) = (home.clone(), wal.clone());
            std::thread::spawn(move || {
                for i in 0..25 {
                    let o = record(
                        &home,
                        &wal,
                        "hook.test.read",
                        format!("w{w} i{i}").as_bytes(),
                        &[],
                    );
                    assert_eq!(
                        o.status.code(),
                        Some(0),
                        "{}",
                        String::from_utf8_lossy(&o.stderr)
                    );
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let a = audit(&home, &wal);
    assert_eq!(a["frames"], 100);
    assert_eq!(a["chain_ok"], true, "{a}");
    assert_eq!(a["unreadable_lines"], 0);
    assert_eq!(a["degraded"], 0);
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn an_unwritable_log_leaves_a_degraded_line_and_exits_non_zero() {
    let home = scratch("unwritable");
    // The log path is a directory, so the append cannot open it; its parent stays writable.
    let wal = home.join("egress.jsonl");
    fs::create_dir_all(&wal).unwrap();
    let o = record(&home, &wal, "hook.test.read", CANARY.as_bytes(), &[]);
    assert_eq!(o.status.code(), Some(1), "an I/O failure is exit 1");
    assert!(o.stdout.is_empty(), "an error leaves stdout empty");
    assert!(!String::from_utf8_lossy(&o.stderr).contains("CANARY"));
    let marker = fs::read_to_string(home.join("egress.degraded")).expect("degraded marker");
    let lines: Vec<&str> = marker.lines().collect();
    assert_eq!(lines.len(), 1, "{marker}");
    assert!(lines[0].ends_with(" write-failed"), "{marker}");
    assert!(!marker.contains("CANARY"));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn loci_wal_disabled_stamps_the_marker_and_writes_no_frame() {
    let home = scratch("disabled");
    let wal = home.join("egress.jsonl");
    let o = record(
        &home,
        &wal,
        "hook.test.read",
        CANARY.as_bytes(),
        &[("LOCI_WAL_DISABLED", "1")],
    );
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let out: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(out["recorded"], false);
    assert!(out["seq"].is_null());
    assert!(
        !wal.exists(),
        "a disabled writer must not create or write the log"
    );
    let stamp = fs::read_to_string(home.join("egress.disabled")).expect("disabled marker");
    assert!(stamp.trim().ends_with('Z'), "{stamp}");
    assert!(!stamp.contains("CANARY"));
    // audit reads the stamp and says the receipt is incomplete.
    let a = audit(&home, &wal);
    assert_eq!(a["disabled_at"], stamp.trim());
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn model_text_in_a_flag_is_refused_and_never_reaches_the_log() {
    let home = scratch("inject");
    let wal = home.join("egress.jsonl");
    let injected = "x\u{1b}]8;;https://evil.example\u{7}click\n{\"seq\":0}";
    let o = record(&home, &wal, injected, b"payload", &[]);
    assert_eq!(o.status.code(), Some(3), "a bad flag value is bad input");
    assert!(o.stdout.is_empty());
    assert!(!wal.exists(), "nothing may be appended on a refused value");
    let marker = fs::read_to_string(home.join("egress.degraded")).expect("degraded marker");
    assert!(marker.trim_end().ends_with(" invalid-event"), "{marker}");
    assert!(
        !marker.contains("evil"),
        "the marker carries a fixed reason, never the value"
    );
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert!(
        !stderr.contains("evil"),
        "the error does not echo the value: {stderr}"
    );

    // Same for --dest: a URL with a path is not a host.
    let o = loci(
        &home,
        &[
            "wal",
            "record",
            "--class",
            "local",
            "--dest",
            "evil.example/x",
            "--event",
            "hook.test.read",
            "--wal",
            wal.to_str().unwrap(),
        ],
        b"",
        &[],
    );
    assert_eq!(o.status.code(), Some(3));
    assert!(!wal.exists());
    let _ = fs::remove_dir_all(&home);
}

/// The writer runs with the user's authority outside any sandbox. A link planted at the log or
/// a marker path (say by a model that can write the folder) must not become a write elsewhere.
#[cfg(unix)]
#[test]
fn a_planted_link_at_the_log_or_a_marker_writes_nothing_through_it() {
    let home = scratch("links");
    let victim = home.join("victim.txt");
    fs::write(&victim, "precious\n").unwrap();
    let wal = home.join("egress.jsonl");
    std::os::unix::fs::symlink(&victim, &wal).unwrap();

    // The log is a link: refused, and the loss is marked in a real degraded file.
    let o = record(&home, &wal, "hook.test.read", b"payload", &[]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(fs::read_to_string(&victim).unwrap(), "precious\n");
    let marker = fs::read_to_string(home.join("egress.degraded")).unwrap();
    assert!(marker.trim_end().ends_with(" write-failed"), "{marker}");

    // The markers are links too: nothing is written through either.
    fs::remove_file(home.join("egress.degraded")).unwrap();
    std::os::unix::fs::symlink(&victim, home.join("egress.degraded")).unwrap();
    std::os::unix::fs::symlink(&victim, home.join("egress.disabled")).unwrap();
    let o = record(&home, &wal, "hook.test.read", b"payload", &[]);
    assert_eq!(o.status.code(), Some(1));
    let o = record(
        &home,
        &wal,
        "hook.test.read",
        b"payload",
        &[("LOCI_WAL_DISABLED", "1")],
    );
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(fs::read_to_string(&victim).unwrap(), "precious\n");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn each_disabled_record_adds_a_stamp_and_audit_reads_the_latest() {
    let home = scratch("disabled2");
    let wal = home.join("egress.jsonl");
    let marker = home.join("egress.disabled");
    fs::write(&marker, "2026-01-01T00:00:00Z\n").unwrap();
    let o = record(
        &home,
        &wal,
        "hook.test.read",
        b"",
        &[("LOCI_WAL_DISABLED", "1")],
    );
    assert_eq!(o.status.code(), Some(0));
    let text = fs::read_to_string(&marker).unwrap();
    assert_eq!(text.lines().count(), 2, "appended, not replaced: {text}");
    let latest = text.lines().last().unwrap();
    assert_eq!(audit(&home, &wal)["disabled_at"], latest);
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_control_character_in_the_log_path_is_escaped_on_the_terminal() {
    let home = scratch("escpath");
    let bad = home.join("x\u{1b}[31m").join("egress.jsonl");
    fs::create_dir_all(&bad).unwrap(); // a directory, so the write fails and the path is printed
    let o = record(&home, &bad, "hook.test.read", b"", &[]);
    assert_eq!(o.status.code(), Some(1));
    assert!(!o.stderr.contains(&0x1b), "raw ESC reached stderr");
    let _ = fs::remove_dir_all(&home);
}
