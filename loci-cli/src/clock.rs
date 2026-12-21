//! clock: UTC time without a dependency. Epoch seconds now, RFC 3339 in and out, and
//! days from a civil date. Moved out of `tokens.rs` unchanged, so every command that
//! tells time (check, recall, audit's `--since`, the lifecycle and WAL timestamps) keeps it
//! when the transcript scanner leaves.

use std::time::{SystemTime, UNIX_EPOCH};

pub fn epoch_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Parse RFC3339 ("2026-07-02T11:51:03.123Z" or with ±HH:MM offset) to epoch seconds.
pub(crate) fn parse_rfc3339(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    if b.len() < 20 {
        return None;
    }
    let num = |r: std::ops::Range<usize>| -> Option<i64> { s.get(r)?.parse().ok() };
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, sec) = (num(11..13)?, num(14..16)?, num(17..19)?);
    // Skip fractional seconds, then read the offset.
    let mut i = 19;
    if b.get(19) == Some(&b'.') {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    let offset_secs: i64 = match b.get(i) {
        Some(&b'Z') | Some(&b'z') => 0,
        Some(&b'+') | Some(&b'-') => {
            let sign = if b[i] == b'+' { 1 } else { -1 };
            let oh: i64 = s.get(i + 1..i + 3)?.parse().ok()?;
            let om: i64 = s.get(i + 4..i + 6)?.parse().ok()?;
            sign * (oh * 3600 + om * 60)
        }
        _ => return None,
    };
    let days = days_from_civil(y, mo, d);
    let secs = days * 86400 + h * 3600 + mi * 60 + sec - offset_secs;
    u64::try_from(secs).ok()
}

/// Howard Hinnant's days-from-civil: days since 1970-01-01 for a proleptic
/// Gregorian date.
pub(crate) fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub(crate) fn epoch_to_iso(t: u64) -> String {
    // Inverse civil conversion, UTC.
    let days = (t / 86400) as i64;
    let rem = t % 86400;
    let (h, mi, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_zero_both_ways() {
        assert_eq!(epoch_to_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(parse_rfc3339("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(days_from_civil(1970, 1, 1), 0);
    }

    #[test]
    fn leap_day_round_trips() {
        let t = parse_rfc3339("2024-02-29T12:00:00Z").unwrap();
        assert_eq!(t, 1_709_208_000);
        assert_eq!(epoch_to_iso(t), "2024-02-29T12:00:00Z");
    }

    #[test]
    fn offset_and_fraction_land_on_utc() {
        let utc = parse_rfc3339("2026-07-02T11:51:03Z");
        assert_eq!(utc, Some(1_782_993_063));
        assert_eq!(parse_rfc3339("2026-07-02T13:51:03.123+02:00"), utc);
        assert_eq!(parse_rfc3339("2026-07-02T11:51:03z"), utc);
    }

    /// Pins today's leniency and refusals, so a tidy-up that changes them fails here
    /// before it quietly changes what `reads` and `audit --since` count.
    #[test]
    fn refusals_stay_refusals() {
        assert_eq!(parse_rfc3339("2026-07-02T13:51:03+0200"), None);
        assert_eq!(parse_rfc3339("2026-07-02"), None);
        assert_eq!(parse_rfc3339("1969-12-31T23:59:59Z"), None);
        assert_eq!(parse_rfc3339("2026-07-02T11:51:03"), None);
    }
}
