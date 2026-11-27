mod clean;
mod names;
mod output;
mod url;

use clap::{Parser, Subcommand};
use output::{Code, Failure, Success};
use std::path::PathBuf;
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

fn fetch(url: &str, _out: &std::path::Path) -> Result<Success, Failure> {
    if !url::is_valid_youtube_url(url) {
        return Err(Failure::new(Code::InvalidUrl, "Invalid YouTube URL provided"));
    }
    Err(Failure::new(Code::Io, "not implemented"))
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
