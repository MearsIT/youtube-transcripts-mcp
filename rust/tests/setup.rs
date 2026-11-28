use std::fs;
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use yt_note::config::{AgentName, Config, Mode};

struct TestHome(tempfile::TempDir);

impl TestHome {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    fn home(&self) -> &Path {
        self.0.path()
    }

    fn path(&self) -> PathBuf {
        self.home().join("xdg/yt-note/config.toml")
    }

    fn run(&self, binary: &str, args: &[&str], input: &str) -> Output {
        let mut command = Command::new(binary);
        let mut child = command
            .env_clear()
            .env("HOME", self.home())
            .env("XDG_CONFIG_HOME", self.home().join("xdg"))
            .env("PATH", self.home())
            .current_dir(self.home())
            .args(args)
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
        child.wait_with_output().unwrap()
    }

    fn setup(&self, args: &[&str], input: &str) -> Output {
        let args: Vec<_> = ["setup"].into_iter().chain(args.iter().copied()).collect();
        self.run(env!("CARGO_BIN_EXE_yt-note"), &args, input)
    }
}

fn ok(output: Output) -> String {
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn non_interactive_setup_show_and_no_overwrite() {
    let home = TestHome::new();
    let args = [
        "--non-interactive",
        "--mode",
        "folder",
        "--notes-dir",
        "~/My Notes",
        "--agent",
        "none",
    ];
    assert!(ok(home.setup(&args, "")).contains(home.path().to_str().unwrap()));
    let saved = Config::load(&home.path()).unwrap();
    let root = home.home().join("My Notes");
    assert_eq!(saved.notes_dir.as_deref(), Some(root.as_path()));
    assert_eq!(saved.mode, Mode::Folder);
    assert_eq!(saved.agent.name, AgentName::None);
    assert!(root.join("transcripts").is_dir());
    assert!(root.join("notes").is_dir());
    let original = fs::read_to_string(home.path()).unwrap();
    assert_eq!(ok(home.setup(&["--show"], "")), original);
    assert!(!home.setup(&args, "").status.success());
    assert_eq!(fs::read_to_string(home.path()).unwrap(), original);
}

#[test]
fn non_interactive_requires_applicable_flags() {
    let home = TestHome::new();
    for args in [
        &[
            "--non-interactive",
            "--mode",
            "folder",
            "--notes-dir",
            "chosen",
        ][..],
        &[
            "--non-interactive",
            "--mode",
            "obsidian",
            "--notes-dir",
            ".",
            "--agent",
            "none",
        ],
        &[
            "--non-interactive",
            "--mode",
            "folder",
            "--notes-dir",
            "chosen",
            "--agent",
            "custom",
        ],
    ] {
        assert!(!home.setup(args, "").status.success());
        assert!(!home.path().exists());
        assert!(!home.home().join("chosen").exists());
    }
}

#[test]
fn interactive_folder_defaults_and_confirmed_overwrite() {
    let home = TestHome::new();
    let out = ok(home.setup(&[], "\n\ncustom\nmy-tool --stdin\n"));
    assert!(out.contains("Use Obsidian? [y/N]"));
    let saved = Config::load(&home.path()).unwrap();
    assert_eq!(saved.notes_dir, Some(home.home().join("yt-note")));
    assert_eq!(saved.agent.name, AgentName::Custom);
    assert_eq!(saved.agent.cmd, "my-tool --stdin");
    assert!(ok(home.setup(&[], "\n")).contains("Config unchanged"));
    assert_eq!(
        Config::load(&home.path()).unwrap().agent.name,
        AgentName::Custom
    );
    ok(home.setup(&[], "y\nn\nsecond\nnone\n"));
    assert_eq!(
        Config::load(&home.path()).unwrap().notes_dir,
        Some(home.home().join("second"))
    );
}

#[test]
fn interactive_picks_registered_obsidian_vault() {
    let home = TestHome::new();
    let exe = home.home().join("obsidian");
    fs::write(&exe, "").unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();
    let vault = home.home().join("A Vault");
    fs::create_dir(&vault).unwrap();
    let registry = home.home().join("xdg/obsidian");
    fs::create_dir_all(&registry).unwrap();
    fs::write(
        registry.join("obsidian.json"),
        serde_json::json!({"vaults":{"one":{"path":vault}}}).to_string(),
    )
    .unwrap();
    let out = ok(home.setup(&[], "\n1\ncodex\n"));
    assert!(out.contains("Use Obsidian? [Y/n]"));
    let saved = Config::load(&home.path()).unwrap();
    assert_eq!(saved.mode, Mode::Obsidian);
    assert_eq!(saved.notes_dir, Some(vault));
    assert_eq!(saved.vault.as_deref(), Some("A Vault"));
    assert_eq!(saved.agent.name, AgentName::Codex);
}

#[test]
fn folder_save_writes_file_uri_and_blocks_symlink_escape() {
    let home = TestHome::new();
    ok(home.setup(
        &[
            "--non-interactive",
            "--mode",
            "folder",
            "--notes-dir",
            "My Notes",
            "--agent",
            "none",
        ],
        "",
    ));
    let root = home.home().join("My Notes");
    let outside = home.home().join("outside");
    fs::create_dir(&outside).unwrap();
    symlink(&outside, root.join("notes/escape")).unwrap();
    let call = |folder| {
        let mut args =
            serde_json::json!({"filename":"2026-11-27_1530-video.md","content":"# Video"});
        if let Some(folder) = folder {
            args["folder"] = serde_json::Value::String(folder);
        }
        let request = serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"save_note","arguments":args}});
        let out = ok(home.run(
            env!("CARGO_BIN_EXE_yt-note-mcp"),
            &[],
            &format!("{request}\n"),
        ));
        serde_json::from_str::<serde_json::Value>(&out).unwrap()
    };
    assert_eq!(call(Some("notes/escape".into()))["result"]["isError"], true);
    assert_eq!(fs::read_dir(outside).unwrap().count(), 0);
    assert_eq!(call(None)["result"]["isError"], false);
    assert_eq!(
        fs::read_to_string(root.join("notes/2026-11-27_1530-video.md")).unwrap(),
        "# Video"
    );
    let last = fs::read_to_string(home.home().join(".cache/youtube-captions.last")).unwrap();
    let uri = last.split('\t').nth(2).unwrap();
    assert!(uri.starts_with("file:///"));
    assert!(uri.ends_with("/My%20Notes/notes/2026-11-27_1530-video.md"));
}

#[test]
fn show_without_config_prints_defaults() {
    let home = TestHome::new();
    let out = ok(home.setup(&["--show"], ""));
    assert!(out.contains("Built-in defaults"));
    assert!(out.contains("mode = \"obsidian\""));
}
