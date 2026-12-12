//! loci-wal — the egress-receipt trust primitive (PUBLIC).
//!
//! An append-only, payload-bytes-free, hash-chained write-ahead log of what left
//! the device, plus an Ed25519-signed proof bundle a third party verifies
//! offline. Prevention is Loci's process-boundary law; this crate is the *proof*.
//!
//! Boundary (Kerckhoffs): everything here is publishable — the format, the
//! verifier, the signing algorithm. Only the private signing key (custody) and
//! the disclosure policy live in the private core.
//!
//! Honest guarantees:
//! - The live WAL hash-chain orders frames and breaks on *piecemeal* edits; it
//!   is NOT keyed tamper-evidence (a whole re-chain or tail edit is not caught
//!   without a key — HMAC live-seal is deferred).
//! - A `ProofBundle` proves "the holder of `signer_pubkey`'s secret signed this
//!   contiguous run." Provenance ("this is *your* workfolder") needs a pinned key
//!   via `verify_against`.
//! - `payload_hash`/`byte_count` are local-audit-only and never travel in a
//!   bundle (an unsalted content hash is a confirmation oracle).

pub mod frame;
pub mod proof;
pub mod wal;

pub use frame::{ChainError, Chained, EgressClass, Frame, GENESIS};
pub use proof::{ProofBundle, ProofFrame, VerifyError, BUNDLE_VERSION, SIG_ALGORITHM};
pub use wal::{record_egress, Wal};

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;

    fn tmp(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("loci_wal_{}_{}.jsonl", name, std::process::id()))
    }

    fn mkframe(host: &str) -> Frame {
        Frame {
            seq: 0,
            ts: "2026-07-13T00:00:00Z".into(),
            event_type: "provider_request".into(),
            egress_class: EgressClass::ExternalCloud,
            dest_host: host.into(),
            prev_frame_hash: String::new(),
            payload_hash: Some(Frame::hash_payload(b"the prompt bytes")),
            byte_count: Some(16),
            consent_ref: None,
        }
    }

    /// Build a properly-chained WAL and return the read-back frames.
    fn chained(name: &str, hosts: &[&str]) -> (std::path::PathBuf, Vec<Frame>) {
        let path = tmp(name);
        let _ = std::fs::remove_file(&path);
        let wal = Wal::open(&path);
        for h in hosts {
            wal.append(mkframe(h)).unwrap();
        }
        let frames = wal.read().unwrap();
        (path, frames)
    }

    #[test]
    fn wal_chain_intact_then_tamper_detected() {
        let (path, mut frames) = chained("chain", &["api.anthropic.com"; 3]);
        assert_eq!(frames.len(), 3);
        assert_eq!(frames[0].seq, 0);
        assert_eq!(frames[2].seq, 2);
        assert_eq!(frames[0].prev_frame_hash, GENESIS);
        assert!(Wal::verify_full(&frames).is_ok());
        // Editing an interior frame breaks the next link.
        frames[1].dest_host = "evil.example".into();
        assert!(matches!(Wal::verify_full(&frames), Err(ChainError::BrokenLink(_))));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn proof_roundtrips_and_verifies_against_pinned_key() {
        let (path, frames) = chained("proof", &["a.com", "b.com"]);
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let pk_hex = hex::encode(sk.verifying_key().to_bytes());
        let bundle = ProofBundle::mint(&frames, &sk);
        assert!(bundle.verify().is_ok());
        assert!(bundle.verify_against(&pk_hex).is_ok());
        // Tamper a frame -> chain or signature rejects.
        let mut t = bundle.clone();
        t.frames[0].dest_host = "evil.example".into();
        assert!(t.verify().is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn forged_key_self_verifies_but_fails_provenance() {
        // M5: verify() alone is NOT provenance.
        let (path, frames) = chained("forge", &["a.com", "b.com"]);
        let genuine_pk = hex::encode(SigningKey::from_bytes(&[1u8; 32]).verifying_key().to_bytes());
        let attacker = SigningKey::from_bytes(&[2u8; 32]);
        let forged = ProofBundle::mint(&frames, &attacker);
        assert!(forged.verify().is_ok()); // internally valid for the embedded key
        assert_eq!(forged.verify_against(&genuine_pk), Err(VerifyError::KeyMismatch));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn bundle_is_payload_free() {
        let (path, frames) = chained("pii", &["a.com"]);
        let bundle = ProofBundle::mint(&frames, &SigningKey::from_bytes(&[9u8; 32]));
        let json = serde_json::to_string(&bundle).unwrap();
        for banned in ["\"payload\"", "payload_hash", "byte_count"] {
            assert!(!json.contains(banned), "bundle must not carry {banned}");
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn bundle_contiguity_enforced() {
        let (path, frames) = chained("range", &["a.com", "b.com", "c.com"]);
        let mut t = ProofBundle::mint(&frames, &SigningKey::from_bytes(&[5u8; 32]));
        t.frames.remove(1); // gap -> range/contiguity/signature all reject
        assert!(t.verify().is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn partial_line_does_not_hide_later_frames() {
        // A crash leaves a partial line; later appends chain past it.
        let path = tmp("partial");
        let _ = std::fs::remove_file(&path);
        let wal = Wal::open(&path);
        wal.append(mkframe("a.com")).unwrap();
        {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
            writeln!(f, "{{\"seq\":1,\"ts\":\"2026-07-13T00:00:00Z\",\"event_ty").unwrap();
        }
        wal.append(mkframe("b.com")).unwrap();
        wal.append(mkframe("c.com")).unwrap();
        let (frames, unreadable) = wal.read_counted().unwrap();
        assert_eq!(frames.len(), 3, "frames after the partial line must be read");
        assert_eq!(unreadable, 1);
        assert!(Wal::verify_full(&frames).is_ok());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn torn_tail_without_newline_does_not_swallow_the_next_frame() {
        // The ordinary crash: a fragment with no trailing newline. The next append
        // must start on its own line, or it is glued to the fragment and lost.
        let path = tmp("torn_nonl");
        let _ = std::fs::remove_file(&path);
        let wal = Wal::open(&path);
        wal.append(mkframe("a.com")).unwrap();
        {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
            write!(f, "{{\"seq\":1,\"ts\":\"2026-07-13T00:00:00Z\",\"event_ty").unwrap();
        }
        let b = wal.append(mkframe("b.com")).unwrap();
        let c = wal.append(mkframe("c.com")).unwrap();
        assert_eq!((b.seq, c.seq), (1, 2), "an acknowledged frame must keep its own seq");
        let (frames, unreadable) = wal.read_counted().unwrap();
        assert_eq!(frames.len(), 3, "both frames written after the fragment must be read");
        assert_eq!(unreadable, 1);
        assert!(Wal::verify_full(&frames).is_ok());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn complete_frame_missing_its_newline_is_kept() {
        // A crash between the frame and its newline leaves a whole frame unterminated.
        let path = tmp("torn_whole");
        let _ = std::fs::remove_file(&path);
        let wal = Wal::open(&path);
        wal.append(mkframe("a.com")).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, text.trim_end_matches('\n')).unwrap();
        wal.append(mkframe("b.com")).unwrap();
        let (frames, unreadable) = wal.read_counted().unwrap();
        assert_eq!(frames.len(), 2, "the unterminated frame must not be glued to the next");
        assert_eq!(unreadable, 0);
        assert!(Wal::verify_full(&frames).is_ok());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn corrupted_interior_frame_fails_the_chain() {
        let (path, _) = chained("corrupt", &["a.com", "b.com", "c.com"]);
        let text = std::fs::read_to_string(&path).unwrap();
        let mut lines: Vec<&str> = text.lines().collect();
        lines[1] = "not json";
        std::fs::write(&path, lines.join("\n") + "\n").unwrap();
        let (frames, unreadable) = Wal::open(&path).read_counted().unwrap();
        assert_eq!(unreadable, 1);
        assert_eq!(frames.len(), 2);
        assert!(Wal::verify_full(&frames).is_err(), "a lost interior frame must fail the chain check");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_held_lock_times_out_with_an_error_instead_of_hanging() {
        use fs2::FileExt;
        let path = tmp("held");
        let _ = std::fs::remove_file(&path);
        std::fs::write(&path, "").unwrap();
        let holder = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
        holder.lock_exclusive().unwrap();
        let t = std::time::Instant::now();
        let r = Wal::open(&path)
            .with_lock_wait(std::time::Duration::from_millis(200))
            .append(mkframe("a.com"));
        assert_eq!(r.unwrap_err().kind(), std::io::ErrorKind::TimedOut);
        assert!(t.elapsed() < std::time::Duration::from_secs(3));
        FileExt::unlock(&holder).unwrap();
        assert!(Wal::open(&path).append(mkframe("a.com")).is_ok());
        let _ = std::fs::remove_file(&path);
    }

    #[cfg(unix)]
    #[test]
    fn append_refuses_a_link_at_the_log_path() {
        let victim = tmp("victim");
        let link = tmp("link");
        let _ = std::fs::remove_file(&link);
        std::fs::write(&victim, "precious\n").unwrap();
        std::os::unix::fs::symlink(&victim, &link).unwrap();
        assert!(Wal::open(&link).append(mkframe("a.com")).is_err());
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "precious\n");
        let _ = std::fs::remove_file(&link);
        let _ = std::fs::remove_file(&victim);
    }

    #[test]
    fn streamed_payload_hash_matches_the_whole_buffer_hash() {
        let bytes: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        let (h, n) = Frame::hash_payload_reader(&bytes[..]).unwrap();
        assert_eq!(h, Frame::hash_payload(&bytes));
        assert_eq!(n, bytes.len() as u64);
        assert_eq!(Frame::hash_payload_reader(&b""[..]).unwrap(), (Frame::hash_payload(b""), 0));
    }

    #[test]
    fn record_egress_writes_a_classed_frame() {
        let path = tmp("rec");
        let _ = std::fs::remove_file(&path);
        record_egress(&path, "2026-07-14T00:00:00Z".into(), "chat", EgressClass::ExternalCloud, "api.anthropic.com", b"the prompt", None).unwrap();
        record_egress(&path, "2026-07-14T00:01:00Z".into(), "local_inference", EgressClass::Local, "localhost", b"", None).unwrap();
        let frames = Wal::open(&path).read().unwrap();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].egress_class, EgressClass::ExternalCloud);
        assert_eq!(frames[1].egress_class, EgressClass::Local);
        assert!(frames[0].payload_hash.is_some());
        assert!(Wal::verify_full(&frames).is_ok());
        let _ = std::fs::remove_file(&path);
    }
}
