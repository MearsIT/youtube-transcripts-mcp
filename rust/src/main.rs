use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;
use yt_note::{default_out, fetch};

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

fn main() -> ExitCode {
    let cli = Cli::parse();
    let Cmd::Fetch { url, out, json } = cli.command;
    let out = out.map_or_else(default_out, Ok);
    match out.and_then(|out| fetch(&url, &out)) {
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
