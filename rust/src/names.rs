//! Name and path helpers. Ported from youtube-downloader.ts and file-manager.ts.

use chrono::{DateTime, NaiveDateTime, Utc};
use regex::Regex;
use std::sync::OnceLock;

fn re(cell: &'static OnceLock<Regex>, pat: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pat).expect("valid regex"))
}

/// Make a filesystem-safe name from text (max `max_len` characters).
pub fn sanitize_filename(text: &str, max_len: usize) -> String {
    static SPECIAL: OnceLock<Regex> = OnceLock::new();
    static SPACES: OnceLock<Regex> = OnceLock::new();
    static UNDERS: OnceLock<Regex> = OnceLock::new();
    // ASCII word characters only, like JS \w.
    let s = re(&SPECIAL, r"[^A-Za-z0-9_\s-]").replace_all(text, "");
    let s = re(&SPACES, r"\s+").replace_all(&s, "_");
    let s = re(&UNDERS, r"_+").replace_all(&s, "_");
    let s: String = s.chars().take(max_len).collect();
    s.trim_matches('_').to_string()
}

/// Build the session id `YYYY-MM-DD_HHMMSS_<sanitized-title>` (UTC, like the TS code).
pub fn create_session_id(now: DateTime<Utc>, title: &str) -> String {
    format!(
        "{}_{}",
        now.format("%Y-%m-%d_%H%M%S"),
        sanitize_filename(title, 50)
    )
}

/// Build `<title>_<timestamp>.txt` (UTC timestamp, like `createTimestampedFilename`).
pub fn timestamped_txt_name(now: DateTime<Utc>, title: &str) -> String {
    static SPECIAL: OnceLock<Regex> = OnceLock::new();
    let base = re(&SPECIAL, r"[^A-Za-z0-9_\s-]").replace_all(title, "");
    format!("{}_{}.txt", base.trim(), now.format("%Y-%m-%dT%H-%M-%S"))
}

/// Kebab-case a title (lowercase, hyphens, max 60 characters).
pub fn kebab_case(title: &str) -> String {
    static NON_ALNUM: OnceLock<Regex> = OnceLock::new();
    let lower = title.to_lowercase();
    let s = re(&NON_ALNUM, r"[^a-z0-9]+").replace_all(&lower, "-");
    let s = s.trim_matches('-');
    // Only ASCII is left, so slicing by bytes is safe.
    let s = &s[..s.len().min(60)];
    s.trim_end_matches('-').to_string()
}

/// Build `YYYY-MM-DD_HHMM-kebab-title.md` from a local date and time.
pub fn build_canonical_filename(local: NaiveDateTime, title: &str) -> String {
    let kebab = kebab_case(title);
    let kebab = if kebab.is_empty() { "video" } else { &kebab };
    format!("{}-{}.md", local.format("%Y-%m-%d_%H%M"), kebab)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, TimeZone};

    #[test]
    fn sanitize_basic() {
        assert_eq!(sanitize_filename("Hello, World! It's 2026", 50), "Hello_World_Its_2026");
        assert_eq!(sanitize_filename("  a   b  ", 50), "a_b");
        assert_eq!(sanitize_filename("a---b__c", 50), "a---b_c");
        assert_eq!(sanitize_filename("日本語", 50), "");
    }

    #[test]
    fn sanitize_limits_then_trims() {
        let long = "word ".repeat(30);
        let out = sanitize_filename(&long, 50);
        assert!(out.len() <= 50);
        assert!(!out.ends_with('_'));
        // A cut right after an underscore is trimmed.
        assert_eq!(sanitize_filename("abcd efgh", 5), "abcd");
    }

    #[test]
    fn session_id_format() {
        let now = Utc.with_ymd_and_hms(2026, 11, 27, 15, 30, 5).unwrap();
        assert_eq!(
            create_session_id(now, "My Video: Part 1"),
            "2026-11-27_153005_My_Video_Part_1"
        );
    }

    #[test]
    fn txt_name_format() {
        let now = Utc.with_ymd_and_hms(2026, 11, 27, 15, 30, 5).unwrap();
        assert_eq!(
            timestamped_txt_name(now, " My Video: Part 1 "),
            "My Video Part 1_2026-11-27T15-30-05.txt"
        );
    }

    #[test]
    fn kebab_rules() {
        assert_eq!(kebab_case("Hello, World!"), "hello-world");
        assert_eq!(kebab_case("--A  B--"), "a-b");
        assert_eq!(kebab_case("!!!"), "");
        assert_eq!(kebab_case("Rust & Go: 2026"), "rust-go-2026");
    }

    #[test]
    fn kebab_max_60_no_trailing_hyphen() {
        let t = format!("{} {}", "a".repeat(59), "bbb");
        let k = kebab_case(&t);
        assert_eq!(k.len(), 59);
        assert!(!k.ends_with('-'));
        assert_eq!(kebab_case(&"x".repeat(100)).len(), 60);
    }

    #[test]
    fn canonical_filename() {
        let d: NaiveDateTime = NaiveDate::from_ymd_opt(2026, 11, 7)
            .unwrap()
            .and_hms_opt(9, 5, 0)
            .unwrap();
        assert_eq!(
            build_canonical_filename(d, "Some Title!"),
            "2026-11-07_0905-some-title.md"
        );
        assert_eq!(build_canonical_filename(d, "???"), "2026-11-07_0905-video.md");
    }
}
