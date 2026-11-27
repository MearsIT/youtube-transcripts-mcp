//! YouTube URL validation.

use regex::Regex;
use std::sync::OnceLock;

fn url_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // Same prefixes as the TS code. The id must end the string
        // (an optional query or fragment tail is allowed after it).
        Regex::new(
            r"^(https?://)?(www\.)?(youtube\.com/watch\?v=|youtu\.be/|youtube\.com/embed/|youtube\.com/v/|youtube\.com/shorts/)([a-zA-Z0-9_-]{11})([&?#].*)?$",
        )
        .expect("valid regex")
    })
}

/// Return true when the string is a valid YouTube video URL.
pub fn is_valid_youtube_url(url: &str) -> bool {
    url_regex().is_match(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_known_forms() {
        for u in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "http://youtube.com/watch?v=dQw4w9WgXcQ",
            "youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ",
            "https://www.youtube.com/embed/dQw4w9WgXcQ",
            "https://www.youtube.com/v/dQw4w9WgXcQ",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=10s",
            "https://youtu.be/dQw4w9WgXcQ?t=5",
        ] {
            assert!(is_valid_youtube_url(u), "should accept {u}");
        }
    }

    #[test]
    fn rejects_trailing_junk_after_id() {
        for u in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQextra",
            "https://youtu.be/dQw4w9WgXcQ;rm -rf",
            "https://youtu.be/dQw4w9WgXcQ extra",
            "https://youtu.be/dQw4w9WgXcQ\n",
        ] {
            assert!(!is_valid_youtube_url(u), "should reject {u:?}");
        }
    }

    #[test]
    fn rejects_other_input() {
        for u in [
            "",
            "not a url",
            "https://example.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/short",
            "prefix https://youtu.be/dQw4w9WgXcQ",
        ] {
            assert!(!is_valid_youtube_url(u), "should reject {u:?}");
        }
    }
}
