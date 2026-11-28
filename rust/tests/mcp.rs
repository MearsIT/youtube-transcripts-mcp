use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const NAME: &str = "2026-11-27_1530-fake-video.md";
const CONTENT: &str = "---\ntitle: \"Fake: video\"\n---\n# Fake video\n";

struct TestVault {
    home: tempfile::TempDir,
    root: PathBuf,
}

impl TestVault {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join("vault");
        fs::create_dir(&root).unwrap();
        let fake = home.path().join("yt-dlp");
        fs::write(&fake, r#"#!/bin/sh
if [ "$1" = '--print' ]; then
    printf 'Fake Video\ndQw4w9WgXcQ\n'
    exit 0
fi
while [ "$1" != '--output' ] && [ $# -gt 0 ]; do shift; done
[ $# -ge 2 ] || exit 1
printf 'WEBVTT\n\n00:00:00.000 --> 00:00:02.000\nHello &amp; world\n' > "${2%/*}/Fake_dQw4w9WgXcQ.en.vtt"
"#).unwrap();
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
        Self { home, root }
    }

    fn run(&self, input: &str) -> Vec<Value> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_yt-note-mcp"))
            .env("HOME", self.home.path())
            .env("XDG_CONFIG_HOME", self.home.path().join(".config"))
            .env("YT_VAULT_ROOT", &self.root)
            .env("PATH", self.home.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{:?}", output);
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(|line| {
                serde_json::from_str(line).expect("stdout must contain only protocol lines")
            })
            .collect()
    }

    fn call(&self, name: &str, arguments: Value) -> Value {
        let request = json!({"jsonrpc":"2.0", "id":1, "method":"tools/call", "params":{"name":name,"arguments":arguments}});
        let responses = self.run(&format!("{request}\n"));
        assert_eq!(responses.len(), 1);
        assert_eq!(responses[0]["id"], 1);
        let result = &responses[0]["result"];
        assert_eq!(result["content"].as_array().unwrap().len(), 1);
        assert_eq!(result["content"][0]["type"], "text");
        result.clone()
    }

    fn last(&self) -> PathBuf {
        self.home.path().join(".cache/youtube-captions.last")
    }

    fn reject(&self, arguments: Value, reason: &str) {
        let result = self.call("save_note", arguments);
        assert_eq!(result["isError"], true, "{result}");
        assert!(text(&result).contains(reason), "{result}");
        assert!(!self.last().exists());
    }
}

fn text(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap()
}

#[test]
fn protocol() {
    let vault = TestVault::new();
    let responses = vault.run(concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-03-26\"}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":\"ping\",\"method\":\"ping\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"unknown\"}\n",
        "{broken\n",
        "[]\n",
    ));
    assert_eq!(responses.len(), 6);
    assert!(responses.iter().all(|r| r["jsonrpc"] == "2.0"));
    let init = &responses[0]["result"];
    assert_eq!(init["protocolVersion"], "2025-03-26");
    assert_eq!(init["capabilities"], json!({"tools":{}}));
    assert_eq!(init["serverInfo"]["name"], "yt-note-mcp");
    let tools = responses[1]["result"]["tools"].as_array().unwrap();
    let names: Vec<_> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["fetch_youtube_captions", "save_note"]);
    assert_eq!(responses[2]["id"], "ping");
    assert_eq!(responses[2]["result"], json!({}));
    assert_eq!(responses[3]["id"], 3);
    assert_eq!(responses[3]["error"]["code"], -32601);
    assert_eq!(responses[4]["error"]["code"], -32700);
    assert_eq!(responses[5]["error"]["code"], -32600);
}

#[test]
fn fetch_success() {
    let vault = TestVault::new();
    let result = vault.call(
        "fetch_youtube_captions",
        json!({"url":"https://youtu.be/dQw4w9WgXcQ"}),
    );
    assert_eq!(result["isError"], false);
    let text = text(&result);
    for expected in [
        "Title: Fake Video",
        "-fake-video.md",
        "1 lines, 3 words, 13 characters",
        "## Note format",
        "## Rules",
        "Reference/<Topic>/",
        "Reference/YouTube/",
        "Hello & world",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
    let path = text
        .lines()
        .find_map(|line| line.strip_prefix("Transcript path: "))
        .unwrap();
    assert!(Path::new(path).starts_with(vault.root.join("Transcripts/yt")));
    assert_eq!(fs::read_to_string(path).unwrap(), "Hello & world");
}

#[test]
fn fetch_invalid_url() {
    let vault = TestVault::new();
    let result = vault.call(
        "fetch_youtube_captions",
        json!({"url":"https://example.com"}),
    );
    assert_eq!(result["isError"], true);
    assert_eq!(text(&result), "Invalid YouTube URL provided");
    assert!(!vault.root.join("Transcripts").exists());
}

#[test]
fn save_success() {
    let vault = TestVault::new();
    let folder = "Reference/Rust & Tools/Notes";
    fs::create_dir_all(vault.root.join(folder)).unwrap();
    fs::create_dir(vault.last().parent().unwrap()).unwrap();
    fs::write(vault.last(), "old record").unwrap();
    let result = vault.call(
        "save_note",
        json!({"filename":NAME,"content":CONTENT,"folder":folder}),
    );
    assert_eq!(result["isError"], false, "{result}");
    let relative = format!("{folder}/{NAME}");
    let path = vault.root.join(&relative);
    assert_eq!(fs::read_to_string(&path).unwrap(), CONTENT);
    let uri =
        format!("obsidian://open?vault=METJM&file=Reference%2FRust%20%26%20Tools%2FNotes%2F{NAME}");
    assert!(text(&result).contains(&uri));
    assert!(text(&result).contains(path.to_str().unwrap()));
    let record = fs::read_to_string(vault.last()).unwrap();
    let fields: Vec<_> = record.trim_end().split('\t').collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[..3], ["Fake: video", &relative, &uri]);
    assert!(fields[3].ends_with('Z'));
    assert!(chrono::DateTime::parse_from_rfc3339(fields[3]).is_ok());
    assert_eq!(
        fs::read_dir(vault.last().parent().unwrap())
            .unwrap()
            .count(),
        1
    );
}

#[test]
fn save_fallback() {
    for folder in [None, Some("Reference/Not Yet Created")] {
        let vault = TestVault::new();
        let mut args = json!({"filename":NAME,"content":CONTENT});
        if let Some(folder) = folder {
            args["folder"] = json!(folder);
        }
        let result = vault.call("save_note", args);
        assert_eq!(result["isError"], false, "{result}");
        assert_eq!(
            fs::read_to_string(vault.root.join("Reference/YouTube").join(NAME)).unwrap(),
            CONTENT
        );
        assert!(!vault.root.join("Reference/Not Yet Created").exists());
    }
}

#[test]
fn rejects_bad_filename() {
    let vault = TestVault::new();
    for name in [
        "../note.md",
        "2026-11-27_1530-Upper.md",
        "2026-11-27_1530-.md",
    ] {
        vault.reject(
            json!({"filename":name,"content":CONTENT}),
            "Invalid note filename",
        );
    }
}

#[test]
fn rejects_invalid_folders() {
    let vault = TestVault::new();
    for folder in [
        "Reference/../Elsewhere",
        "/Reference/Topic",
        "Elsewhere/Topic",
        "Reference/A/B/C",
        "Reference",
    ] {
        vault.reject(
            json!({"filename":NAME,"content":CONTENT,"folder":folder}),
            "Invalid folder",
        );
    }
    assert!(!vault.root.join("Reference").exists());
}

#[test]
fn rejects_symlink_escape() {
    let vault = TestVault::new();
    let outside = vault.home.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::create_dir(vault.root.join("Reference")).unwrap();
    for folder in ["Reference/Escape", "Reference/YouTube"] {
        symlink(&outside, vault.root.join(folder)).unwrap();
        vault.reject(
            json!({"filename":NAME,"content":CONTENT,"folder":folder}),
            "Folder leaves the vault",
        );
    }
    vault.reject(
        json!({"filename":NAME,"content":CONTENT,"folder":"Reference/Escape/Missing"}),
        "Folder leaves the vault",
    );
    vault.reject(
        json!({"filename":NAME,"content":CONTENT,"folder":"Reference/Missing"}),
        "Folder leaves the vault",
    );
    assert_eq!(fs::read_dir(outside).unwrap().count(), 0);
}

#[test]
fn rejects_overwrite() {
    let vault = TestVault::new();
    let folder = vault.root.join("Reference/YouTube");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(NAME);
    fs::write(&path, "original").unwrap();
    let args = json!({"filename":NAME,"content":CONTENT});
    vault.reject(args.clone(), "Cannot create");
    assert_eq!(fs::read_to_string(&path).unwrap(), "original");
    fs::remove_file(&path).unwrap();
    let missing = vault.home.path().join("must-not-create.md");
    symlink(&missing, &path).unwrap();
    vault.reject(args, "Cannot create");
    assert!(!missing.exists());
}

#[test]
fn enforces_byte_limit() {
    let vault = TestVault::new();
    let content = "é".repeat(512 * 1024);
    vault.reject(
        json!({"filename":NAME,"content":format!("{content}x")}),
        "exceeds 1 MiB",
    );
    let result = vault.call("save_note", json!({"filename":NAME,"content":content}));
    assert_eq!(result["isError"], false, "{result}");
}
