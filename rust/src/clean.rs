//! VTT cleaner. Ported from caption-cleaner.ts.

use crate::output::Stats;
use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

/// Decode HTML entities. Same order as the TS code (so `&amp;` goes first).
pub fn decode_html_entities(text: &str) -> String {
    static NUMERIC: OnceLock<Regex> = OnceLock::new();
    let mut s = text.to_string();
    for (entity, ch) in [
        ("&amp;", "&"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&apos;", "'"),
        ("&#39;", "'"),
        ("&nbsp;", " "),
    ] {
        s = s.replace(entity, ch);
    }
    let numeric = NUMERIC.get_or_init(|| Regex::new(r"&#(\d+);").expect("valid regex"));
    numeric
        .replace_all(&s, |caps: &regex::Captures| {
            // Keep the entity as is when the code is not a valid character.
            caps[1]
                .parse::<u32>()
                .ok()
                .and_then(char::from_u32)
                .map(String::from)
                .unwrap_or_else(|| caps[0].to_string())
        })
        .into_owned()
}

/// Clean VTT content into unique caption lines (order kept).
pub fn clean_vtt(content: &str) -> Vec<String> {
    static TIMING: OnceLock<Regex> = OnceLock::new();
    static TAGS: OnceLock<Regex> = OnceLock::new();
    static SPACES: OnceLock<Regex> = OnceLock::new();
    static NUMBER: OnceLock<Regex> = OnceLock::new();
    static CLOCK: OnceLock<Regex> = OnceLock::new();
    let timing = TIMING.get_or_init(|| {
        Regex::new(r"^\d{2}:\d{2}:\d{2}\.\d{3} --> \d{2}:\d{2}:\d{2}\.\d{3}").expect("regex")
    });
    let tags = TAGS.get_or_init(|| Regex::new(r"<[^>]*>").expect("regex"));
    let spaces = SPACES.get_or_init(|| Regex::new(r"\s+").expect("regex"));
    let number = NUMBER.get_or_init(|| Regex::new(r"^\d+$").expect("regex"));
    let clock = CLOCK.get_or_init(|| Regex::new(r"^\d{2}:\d{2}:\d{2}").expect("regex"));

    let mut cleaned: Vec<String> = Vec::new();
    for line in content.split('\n') {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with("WEBVTT")
            || line.starts_with("Kind:")
            || line.starts_with("Language:")
        {
            continue;
        }
        if line.contains("-->") && line.contains("align:start position:") {
            continue;
        }
        if timing.is_match(line) {
            continue;
        }
        if line.contains('<') && line.contains('>') {
            let stripped = tags.replace_all(line, "");
            let stripped = spaces.replace_all(&stripped, " ");
            let decoded = decode_html_entities(stripped.trim());
            if !decoded.is_empty() {
                cleaned.push(decoded);
            }
        } else if !number.is_match(line) && !clock.is_match(line) {
            cleaned.push(decode_html_entities(line));
        }
    }

    // Remove duplicates and keep the first of each.
    let mut seen = HashSet::new();
    cleaned.retain(|l| seen.insert(l.clone()));
    cleaned
}

/// Join caption lines with a space.
pub fn join_captions(lines: &[String]) -> String {
    lines.join(" ")
}

/// Count lines, words and characters (UTF-16 units, like JS `length`).
pub fn caption_stats(lines: &[String]) -> Stats {
    Stats {
        lines: lines.len(),
        words: lines.iter().map(|l| l.split_whitespace().count()).sum(),
        characters: lines.iter().map(|l| l.encode_utf16().count()).sum(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_named_and_numeric() {
        assert_eq!(decode_html_entities("a &amp; b &lt;c&gt; &quot;d&quot;"), "a & b <c> \"d\"");
        assert_eq!(decode_html_entities("it&#39;s &apos;x&apos; a&nbsp;b"), "it's 'x' a b");
        assert_eq!(decode_html_entities("it&#8217;s"), "it\u{2019}s");
        // Invalid code point stays as text.
        assert_eq!(decode_html_entities("x&#99999999;y"), "x&#99999999;y");
    }

    #[test]
    fn amp_decodes_first_like_ts() {
        assert_eq!(decode_html_entities("&amp;lt;"), "<");
    }

    #[test]
    fn skips_headers_and_timestamps() {
        let vtt = "WEBVTT\nKind: captions\nLanguage: en\n\n\
00:00:00.000 --> 00:00:02.000 align:start position:0%\nHello there\n\n\
00:00:02.000 --> 00:00:04.000\nSecond line\n\n42\n00:00:05\n";
        assert_eq!(clean_vtt(vtt), vec!["Hello there", "Second line"]);
    }

    #[test]
    fn strips_markup_and_decodes() {
        let vtt = "WEBVTT\n\nhello<00:00:01.000><c> world</c> &amp; more\n<c></c>\n";
        assert_eq!(clean_vtt(vtt), vec!["hello world & more"]);
    }

    #[test]
    fn dedupes_keeping_order() {
        let vtt = "WEBVTT\n\nb\na\nb\nc\na\n";
        assert_eq!(clean_vtt(vtt), vec!["b", "a", "c"]);
    }

    #[test]
    fn handles_crlf() {
        assert_eq!(clean_vtt("WEBVTT\r\n\r\nHi\r\nthere\r\n"), vec!["Hi", "there"]);
    }

    #[test]
    fn stats_and_join() {
        let lines = vec!["one two".to_string(), "three".to_string()];
        assert_eq!(join_captions(&lines), "one two three");
        let s = caption_stats(&lines);
        assert_eq!((s.lines, s.words, s.characters), (2, 3, 12));
    }
}
