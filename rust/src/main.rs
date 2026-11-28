mod setup;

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
    /// Choose a notes location and summary agent
    Setup(setup::Setup),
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
    let (url, out, json) = match cli.command {
        Cmd::Fetch { url, out, json } => (url, out, json),
        Cmd::Setup(setup) => {
            return match setup.run(std::io::stdin().lock(), std::io::stdout().lock()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("error: {error:#}");
                    ExitCode::FAILURE
                }
            };
        }
    };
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
