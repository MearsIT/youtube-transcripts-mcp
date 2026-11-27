//! yt-dlp calls. Arguments always go in a list, never in a shell string.

use crate::output::{Code, Failure};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const METADATA_TIMEOUT: Duration = Duration::from_secs(30);
pub const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(60);

const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

fn drain<R: Read + Send + 'static>(mut r: R) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = r.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    })
}

/// Run yt-dlp with a timeout. Kill the child when the time runs out.
pub fn run(args: &[String], timeout: Duration) -> Result<Output, Failure> {
    let mut child = Command::new("yt-dlp")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Failure::new(Code::NoYtdlp, "yt-dlp was not found on PATH")
            } else {
                Failure::io(format!("cannot start yt-dlp: {e}"))
            }
        })?;
    let out = drain(child.stdout.take().expect("piped stdout"));
    let err = drain(child.stderr.take().expect("piped stderr"));

    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Failure::new(
                        Code::Timeout,
                        format!("yt-dlp timed out after {} s", timeout.as_secs()),
                    ));
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(Failure::io(e)),
        }
    };
    Ok(Output {
        success: status.success(),
        stdout: out.join().unwrap_or_default(),
        stderr: err.join().unwrap_or_default(),
    })
}

/// Get the title and id of a video.
pub fn metadata(url: &str) -> Result<(String, String), Failure> {
    let args: Vec<String> = ["--print", "%(title)s", "--print", "%(id)s", url]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let out = run(&args, METADATA_TIMEOUT)?;
    if !out.success {
        return Err(Failure::io(format!(
            "yt-dlp metadata failed: {}",
            out.stderr.trim()
        )));
    }
    parse_metadata(&out.stdout)
}

/// Parse the two lines yt-dlp prints: title, then id.
pub fn parse_metadata(stdout: &str) -> Result<(String, String), Failure> {
    let mut lines = stdout.trim().split('\n');
    let title = lines.next().unwrap_or("").trim();
    let id = lines.next().unwrap_or("").trim();
    if id.is_empty() {
        return Err(Failure::io("yt-dlp did not print a video id"));
    }
    let title = if title.is_empty() { "unknown" } else { title };
    Ok((title.to_string(), id.to_string()))
}

/// Download English auto captions into `dir`. A non-zero exit is not an error:
/// yt-dlp may still write some files (same as the TS code).
pub fn download_captions(url: &str, dir: &Path) -> Result<(), Failure> {
    let template = dir.join("%(title)s_%(id)s.%(ext)s");
    let args: Vec<String> = vec![
        "--write-auto-sub".into(),
        "--sub-lang".into(),
        "en,en-orig".into(),
        "--skip-download".into(),
        "--no-cache-dir".into(),
        "--ignore-errors".into(),
        "--user-agent".into(),
        USER_AGENT.into(),
        "--extractor-retries".into(),
        "3".into(),
        "--output".into(),
        template.to_string_lossy().into_owned(),
        url.into(),
    ];
    let out = run(&args, DOWNLOAD_TIMEOUT)?;
    if !out.success {
        eprintln!("yt-dlp finished with errors: {}", out.stderr.trim());
    }
    Ok(())
}

/// Pick the VTT file from a list of file names.
/// Prefer `.en-orig.vtt`, then `.en.vtt`, both with the video id. Fall back to any `.vtt`.
pub fn pick_vtt(files: &[String], video_id: &str) -> Option<String> {
    let mut sorted: Vec<&String> = files.iter().collect();
    sorted.sort();
    let with_id = |suffix: &str| {
        sorted
            .iter()
            .find(|f| f.ends_with(suffix) && f.contains(video_id))
    };
    with_id(".en-orig.vtt")
        .or_else(|| with_id(".en.vtt"))
        .or_else(|| sorted.iter().find(|f| f.ends_with(".vtt")))
        .map(|f| (*f).clone())
}

/// Find the VTT file in `dir`.
pub fn find_vtt(dir: &Path, video_id: &str) -> Result<PathBuf, Failure> {
    let files: Vec<String> = std::fs::read_dir(dir)
        .map_err(Failure::io)?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    match pick_vtt(&files, video_id) {
        Some(name) => Ok(dir.join(name)),
        None => Err(Failure::new(
            Code::NoCaptions,
            format!(
                "No English captions found for video ID {video_id}. Files: {}",
                files.join(", ")
            ),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_metadata() {
        assert_eq!(
            parse_metadata("A Title\nabc123\n").unwrap(),
            ("A Title".to_string(), "abc123".to_string())
        );
        assert!(parse_metadata("only title\n").is_err());
        assert_eq!(parse_metadata("\nid1\n").unwrap().0, "unknown");
    }

    #[test]
    fn prefers_en_orig_then_en_then_any() {
        let id = "dQw4w9WgXcQ";
        let both = v(&["T_dQw4w9WgXcQ.en.vtt", "T_dQw4w9WgXcQ.en-orig.vtt"]);
        assert_eq!(pick_vtt(&both, id).unwrap(), "T_dQw4w9WgXcQ.en-orig.vtt");
        let en = v(&["x.txt", "T_dQw4w9WgXcQ.en.vtt"]);
        assert_eq!(pick_vtt(&en, id).unwrap(), "T_dQw4w9WgXcQ.en.vtt");
        let other = v(&["T_other.fr.vtt"]);
        assert_eq!(pick_vtt(&other, id).unwrap(), "T_other.fr.vtt");
        assert!(pick_vtt(&v(&["a.txt"]), id).is_none());
    }

    #[test]
    fn id_must_match_for_en_files() {
        let files = v(&["T_other.en.vtt", "Z_dQw4w9WgXcQ.en.vtt"]);
        assert_eq!(pick_vtt(&files, "dQw4w9WgXcQ").unwrap(), "Z_dQw4w9WgXcQ.en.vtt");
    }
}
