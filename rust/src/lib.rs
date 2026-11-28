mod clean;
pub mod config;
mod names;
mod output;
mod url;
mod ytdlp;

pub use output::{Code, Failure, Stats, Success};

use chrono::{Local, Utc};
use std::path::{Path, PathBuf};

const DEFAULT_OUT: &str = "Documents/Obsidian/METJM/Transcripts/yt";

pub fn default_out() -> PathBuf {
    match std::env::var_os("HOME") {
        Some(home) => PathBuf::from(home).join(DEFAULT_OUT),
        None => PathBuf::from(DEFAULT_OUT),
    }
}

pub fn fetch(url: &str, out: &Path) -> Result<Success, Failure> {
    if !url::is_valid_youtube_url(url) {
        return Err(Failure::new(
            Code::InvalidUrl,
            "Invalid YouTube URL provided",
        ));
    }
    eprintln!("Fetching video metadata");
    let (title, video_id) = ytdlp::metadata(url)?;
    eprintln!("Title: {title} ({video_id})");

    let session_id = names::create_session_id(Utc::now(), &title);
    let base = std::path::absolute(out).map_err(Failure::io)?;
    let session_dir = base.join(session_id);
    std::fs::create_dir_all(&session_dir).map_err(Failure::io)?;

    eprintln!("Downloading captions");
    ytdlp::download_captions(url, &session_dir)?;
    let vtt_path = ytdlp::find_vtt(&session_dir, &video_id)?;

    let raw = std::fs::read(&vtt_path).map_err(Failure::io)?;
    let lines = clean::clean_vtt(&String::from_utf8_lossy(&raw));
    if lines.is_empty() {
        return Err(Failure::new(Code::NoCaptions, "Caption file has no text"));
    }
    let text = clean::join_captions(&lines);
    let stats = clean::caption_stats(&lines);

    let transcript_path = session_dir.join(names::timestamped_txt_name(Utc::now(), &title));
    std::fs::write(&transcript_path, &text).map_err(Failure::io)?;

    Ok(Success {
        ok: true,
        url: url.to_string(),
        video_id,
        note_filename: names::build_canonical_filename(Local::now().naive_local(), &title),
        title,
        session_dir: session_dir.to_string_lossy().into_owned(),
        vtt_path: vtt_path.to_string_lossy().into_owned(),
        transcript_path: transcript_path.to_string_lossy().into_owned(),
        stats,
        text,
    })
}
