//! Integration tests. A fake `yt-dlp` script on PATH replaces the network.

use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

const GOOD_URL: &str = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";

const VTT: &str = "WEBVTT\nKind: captions\nLanguage: en\n\n\
00:00:00.000 --> 00:00:02.000 align:start position:0%\nHello<00:00:01.000><c> world</c> &amp; friends\n\n\
00:00:02.000 --> 00:00:04.000 align:start position:0%\nHello world &amp; friends\nSecond line\n";

/// Write a fake yt-dlp. `mode` is "ok" or "nocaps".
fn fake_ytdlp(bin_dir: &Path, mode: &str) {
    let script = format!(
        r#"#!/bin/sh
MODE={mode}
case "$*" in
  *--print*)
    printf 'Fake: Video Title!\ndQw4w9WgXcQ\n'
    exit 0
    ;;
esac
# Download call: find the --output template.
while [ $# -gt 0 ]; do
  if [ "$1" = "--output" ]; then OUT="$2"; fi
  shift
done
[ "$MODE" = "nocaps" ] && exit 0
DIR=$(dirname "$OUT")
cat > "$DIR/Fake Video Title_dQw4w9WgXcQ.en.vtt" <<'VTTEOF'
{VTT}VTTEOF
exit 0
"#
    );
    let path = bin_dir.join("yt-dlp");
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn run(path_env: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_yt-note"))
        .args(args)
        .env("PATH", path_env)
        .env("XDG_CONFIG_HOME", "/nonexistent-yt-note-test")
        .output()
        .unwrap()
}

fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).expect("stdout is one JSON object")
}

#[test]
fn success_json() {
    let bin = tempfile::tempdir().unwrap();
    let outdir = tempfile::tempdir().unwrap();
    fake_ytdlp(bin.path(), "ok");
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let out = run(&path, &["fetch", GOOD_URL, "--out", outdir.path().to_str().unwrap(), "--json"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let v = json(&out);
    assert_eq!(v["ok"], true);
    assert_eq!(v["url"], GOOD_URL);
    assert_eq!(v["videoId"], "dQw4w9WgXcQ");
    assert_eq!(v["title"], "Fake: Video Title!");
    assert_eq!(v["text"], "Hello world & friends Second line");
    assert_eq!(v["stats"]["lines"], 2);
    assert_eq!(v["stats"]["words"], 6);
    assert_eq!(v["stats"]["characters"], 32);
    let note = v["noteFilename"].as_str().unwrap();
    assert!(note.ends_with("-fake-video-title.md"), "{note}");
    let session = Path::new(v["sessionDir"].as_str().unwrap());
    assert!(session.is_absolute() && session.starts_with(outdir.path()));
    assert!(session.file_name().unwrap().to_str().unwrap().ends_with("_Fake_Video_Title"));
    let vtt = Path::new(v["vttPath"].as_str().unwrap());
    assert!(vtt.exists() && vtt.starts_with(session));
    let txt = Path::new(v["transcriptPath"].as_str().unwrap());
    assert_eq!(txt.extension().unwrap(), "txt");
    assert_eq!(fs::read_to_string(txt).unwrap(), "Hello world & friends Second line");
}

#[test]
fn invalid_url_exit_2() {
    let empty = tempfile::tempdir().unwrap();
    let outdir = tempfile::tempdir().unwrap();
    // yt-dlp is absent, so a pass proves the URL is rejected first.
    for url in ["https://example.com/x", "https://youtu.be/dQw4w9WgXcQjunk"] {
        let out = run(
            empty.path().to_str().unwrap(),
            &["fetch", url, "--out", outdir.path().to_str().unwrap(), "--json"],
        );
        assert_eq!(out.status.code(), Some(2), "{url}");
        let v = json(&out);
        assert_eq!(v["ok"], false);
        assert_eq!(v["code"], "invalid_url");
    }
    assert_eq!(fs::read_dir(outdir.path()).unwrap().count(), 0);
}

#[test]
fn ytdlp_missing_exit_3() {
    let empty = tempfile::tempdir().unwrap();
    let outdir = tempfile::tempdir().unwrap();
    let out = run(
        empty.path().to_str().unwrap(),
        &["fetch", GOOD_URL, "--out", outdir.path().to_str().unwrap(), "--json"],
    );
    assert_eq!(out.status.code(), Some(3));
    let v = json(&out);
    assert_eq!(v["ok"], false);
    assert_eq!(v["code"], "no_ytdlp");
}

#[test]
fn no_captions_exit_4() {
    let bin = tempfile::tempdir().unwrap();
    let outdir = tempfile::tempdir().unwrap();
    fake_ytdlp(bin.path(), "nocaps");
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let out = run(&path, &["fetch", GOOD_URL, "--out", outdir.path().to_str().unwrap(), "--json"]);
    assert_eq!(out.status.code(), Some(4));
    let v = json(&out);
    assert_eq!(v["ok"], false);
    assert_eq!(v["code"], "no_captions");
}

#[test]
fn human_output_without_json() {
    let bin = tempfile::tempdir().unwrap();
    let outdir = tempfile::tempdir().unwrap();
    fake_ytdlp(bin.path(), "ok");
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let out = run(&path, &["fetch", GOOD_URL, "--out", outdir.path().to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Saved transcript"));
}
