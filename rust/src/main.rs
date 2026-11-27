mod clean;
mod names;
mod output;
mod url;
mod ytdlp;

use clap::{Parser, Subcommand};
use output::{Code, Failure, Success};
use chrono::{Local, Utc};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const DEFAULT_OUT: &str = "Documents/Obsidian/METJM/Transcripts/yt";

#[derive(Parser)]
#[command(name = "yt-note", about = "Fetch and clean YouTube captions")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Download captions, clean them and save the text
    Fetch {
        /// YouTube video URL
        url: String,
        /// Output base directory
        #[arg(long)]
        out: Option<PathBuf>,
        /// Print one JSON object to stdout
        #[arg(long)]
        json: bool,
    },
}

fn default_out() -> PathBuf {
    match std::env::var_os("HOME") {
        Some(home) => PathBuf::from(home).join(DEFAULT_OUT),
        None => PathBuf::from(DEFAULT_OUT),
    }
}

fn fetch(url: &str, out: &Path) -> Result<Success, Failure> {
    if !url::is_valid_youtube_url(url) {
        return Err(Failure::new(Code::InvalidUrl, "Invalid YouTube URL provided"));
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

fn main() -> ExitCode {
    let cli = Cli::parse();
    let Cmd::Fetch { url, out, json } = cli.command;
    let out = out.unwrap_or_else(default_out);
    match fetch(&url, &out) {
        Ok(ok) => {
            if json {
                println!("{}", serde_json::to_string(&ok).expect("serialize"));
            } else {
                println!("Saved transcript: {}", ok.transcript_path);
            }
            ExitCode::SUCCESS
        }
        Err(f) => {
            if json {
                println!("{}", f.to_json());
            } else {
                eprintln!("error [{}]: {}", f.code.as_str(), f.message);
            }
            ExitCode::from(f.code.exit_code() as u8)
        }
    }
}
