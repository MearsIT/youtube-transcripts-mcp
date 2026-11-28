use anyhow::{Context, Result, bail, ensure};
use clap::Args;
use std::fs;
use std::io::{BufRead, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use yt_note::config::{self, Agent, AgentName, Config, Mode};

#[derive(Args)]
pub struct Setup {
    #[arg(long, conflicts_with = "non_interactive")]
    show: bool,
    #[arg(long, requires_all = ["mode", "notes_dir", "agent"])]
    non_interactive: bool,
    #[arg(long, requires = "non_interactive", value_parser = ["folder", "obsidian"])]
    mode: Option<String>,
    #[arg(long, requires = "non_interactive")]
    notes_dir: Option<PathBuf>,
    #[arg(long, requires = "non_interactive")]
    vault: Option<String>,
    #[arg(long, requires = "non_interactive", value_parser = ["claude", "codex", "custom", "none"])]
    agent: Option<String>,
    #[arg(long, requires = "non_interactive")]
    agent_cmd: Option<String>,
    #[arg(long, requires = "non_interactive")]
    transcripts_subdir: Option<PathBuf>,
    #[arg(long, requires = "non_interactive")]
    summaries_subdir: Option<PathBuf>,
}

impl Setup {
    pub fn run(self, mut input: impl BufRead, mut output: impl Write) -> Result<()> {
        let path = config::config_path();
        let home = config::home();
        if self.show {
            if path.exists() {
                write!(
                    output,
                    "{}",
                    fs::read_to_string(&path)
                        .with_context(|| format!("Cannot read {}", path.display()))?
                )?;
            } else {
                // No file: show the defaults the tools use.
                writeln!(output, "# No config file. Built-in defaults:")?;
                write!(
                    output,
                    "{}",
                    toml::to_string_pretty(&config::Config::default())?
                )?;
            }
            return Ok(());
        }
        let overwrite = match fs::symlink_metadata(&path) {
            Ok(meta) => {
                ensure!(
                    meta.is_file(),
                    "Config is not a regular file: {}",
                    path.display()
                );
                ensure!(
                    !self.non_interactive,
                    "Config already exists: {}",
                    path.display()
                );
                if !yes_no(
                    &mut input,
                    &mut output,
                    &format!("Overwrite {}?", path.display()),
                    false,
                )? {
                    writeln!(output, "Config unchanged.")?;
                    return Ok(());
                }
                true
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => return Err(e.into()),
        };
        let mut config = if self.non_interactive {
            let mode = if self.mode.as_deref() == Some("obsidian") {
                Mode::Obsidian
            } else {
                Mode::Folder
            };
            Config {
                mode,
                notes_dir: self.notes_dir,
                vault: self.vault,
                agent: agent(self.agent.as_deref().unwrap(), self.agent_cmd)?,
                transcripts_subdir: self.transcripts_subdir,
                summaries_subdir: self.summaries_subdir,
            }
        } else {
            interactive(&mut input, &mut output, &home)?
        };
        let dir = config.notes_dir.as_deref().context("Missing --notes-dir")?;
        ensure!(
            !dir.as_os_str().is_empty(),
            "Notes directory must not be empty"
        );
        let dir = std::path::absolute(config::expand_home(dir, &home))?;
        config.transcripts_subdir = Some(config.transcript_subdir().into());
        config.summaries_subdir = Some(config.summary_subdir().into());
        if config.mode == Mode::Folder {
            ensure!(config.vault.is_none(), "--vault is only for Obsidian mode");
        } else {
            ensure!(
                config
                    .vault
                    .as_deref()
                    .is_some_and(|v| !v.trim().is_empty()),
                "Obsidian mode requires --vault"
            );
            ensure!(
                dir.is_dir(),
                "Vault directory does not exist: {}",
                dir.display()
            );
        }
        let subdirs = [
            check_subdir(config.transcript_subdir())?,
            check_subdir(config.summary_subdir())?,
        ];
        let root_missing = !dir.is_dir();
        let (create, reuse) = plan(&dir, &subdirs, root_missing)?;
        if root_missing || !create.is_empty() {
            writeln!(output, "Folders to create:")?;
            if root_missing {
                writeln!(output, "  {}", dir.display())?;
            }
            for sub in &create {
                writeln!(output, "  {}", dir.join(sub).display())?;
            }
            if !reuse.is_empty() {
                writeln!(output, "Folders to reuse:")?;
                for sub in &reuse {
                    writeln!(output, "  {}", dir.join(sub).display())?;
                }
            }
            if !self.non_interactive
                && !yes_no(&mut input, &mut output, "Create these folders?", true)?
            {
                writeln!(output, "Config unchanged.")?;
                return Ok(());
            }
        }
        if root_missing {
            fs::create_dir_all(&dir)?;
        }
        let root = dir.canonicalize()?;
        for sub in &subdirs {
            make_subdir(&root, sub)?;
        }
        config.notes_dir = Some(dir.canonicalize()?);
        config.save(&path, overwrite)?;
        writeln!(output, "Saved config: {}", path.display())?;
        Ok(())
    }
}

fn agent(name: &str, cmd: Option<String>) -> Result<Agent> {
    let name = match name {
        "claude" => AgentName::Claude,
        "codex" => AgentName::Codex,
        "custom" => AgentName::Custom,
        "none" => AgentName::None,
        _ => bail!("Unknown summary agent: {name}"),
    };
    if name == AgentName::Custom {
        ensure!(
            cmd.as_deref().is_some_and(|cmd| !cmd.trim().is_empty()),
            "Custom agent requires --agent-cmd"
        );
    } else {
        ensure!(cmd.is_none(), "--agent-cmd is only for a custom agent");
    }
    Ok(Agent {
        name,
        cmd: cmd.unwrap_or_default(),
    })
}

fn interactive(input: &mut impl BufRead, output: &mut impl Write, home: &Path) -> Result<Config> {
    let (mode, notes_dir, vault) = if yes_no(input, output, "Use Obsidian?", obsidian_on_path())? {
        let (name, dir) = pick_vault(input, output, home)?;
        (Mode::Obsidian, dir, Some(name))
    } else {
        let dir = ask(input, output, "Notes folder [~/yt-note]: ")?;
        (
            Mode::Folder,
            if dir.is_empty() {
                "~/yt-note".into()
            } else {
                dir.into()
            },
            None,
        )
    };
    let (default_transcripts, default_notes) = match mode {
        Mode::Obsidian => ("YouTube/Transcripts", "YouTube/Notes"),
        Mode::Folder => ("transcripts", "notes"),
    };
    let transcripts = ask_subdir(input, output, "Transcripts subfolder", default_transcripts)?;
    let notes = ask_subdir(input, output, "Notes subfolder", default_notes)?;
    let name = ask(
        input,
        output,
        "Summary agent (claude/codex/custom/none) [claude]: ",
    )?;
    let cmd = if name == "custom" {
        Some(ask(input, output, "Custom command: ")?)
    } else {
        None
    };
    Ok(Config {
        mode,
        notes_dir: Some(notes_dir),
        vault,
        transcripts_subdir: Some(transcripts),
        summaries_subdir: Some(notes),
        agent: agent(if name.is_empty() { "claude" } else { &name }, cmd)?,
    })
}

fn obsidian_on_path() -> bool {
    std::env::var_os("PATH").is_some_and(|path| {
        std::env::split_paths(&path).any(|dir| {
            fs::metadata(dir.join("obsidian"))
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
    })
}

fn pick_vault(
    input: &mut impl BufRead,
    output: &mut impl Write,
    home: &Path,
) -> Result<(String, PathBuf)> {
    let config_path = config::config_path();
    let registry = config_path
        .ancestors()
        .nth(2)
        .context("Missing config directory")?
        .join("obsidian/obsidian.json");
    let mut vaults = Vec::new();
    if let Ok(text) = fs::read_to_string(registry)
        && let Ok(value) = serde_json::from_str::<serde_json::Value>(&text)
        && let Some(entries) = value["vaults"].as_object()
    {
        vaults.extend(
            entries
                .values()
                .filter_map(|entry| entry["path"].as_str())
                .map(PathBuf::from)
                .filter(|path| path.is_dir() && path.file_name().is_some()),
        );
        vaults.sort();
        vaults.dedup();
    }
    for (i, dir) in vaults.iter().enumerate() {
        writeln!(output, "{}: {}", i + 1, dir.display())?;
    }
    let choice = ask(input, output, "Vault number or folder path: ")?;
    ensure!(!choice.is_empty(), "Vault folder is required");
    if let Some(dir) = choice
        .parse::<usize>()
        .ok()
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| vaults.get(i))
    {
        return Ok((
            dir.file_name().unwrap().to_string_lossy().into_owned(),
            dir.clone(),
        ));
    }
    let dir = config::expand_home(Path::new(&choice), home);
    let fallback = dir.file_name().and_then(|name| name.to_str()).unwrap_or("");
    let name = ask(input, output, &format!("Vault name [{fallback}]: "))?;
    Ok((
        if name.is_empty() {
            fallback.into()
        } else {
            name
        },
        dir,
    ))
}

fn ask(input: &mut impl BufRead, output: &mut impl Write, prompt: &str) -> Result<String> {
    write!(output, "{prompt}")?;
    output.flush()?;
    let mut line = String::new();
    ensure!(input.read_line(&mut line)? != 0, "Setup input ended");
    Ok(line.trim().into())
}

fn yes_no(
    input: &mut impl BufRead,
    output: &mut impl Write,
    prompt: &str,
    default: bool,
) -> Result<bool> {
    let suffix = if default { "Y/n" } else { "y/N" };
    loop {
        match ask(input, output, &format!("{prompt} [{suffix}]: "))?
            .to_ascii_lowercase()
            .as_str()
        {
            "" => return Ok(default),
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => writeln!(output, "Enter yes or no.")?,
        }
    }
}

/// Ask for a relative subfolder. Ask again until the answer is valid.
fn ask_subdir(
    input: &mut impl BufRead,
    output: &mut impl Write,
    label: &str,
    default: &str,
) -> Result<PathBuf> {
    loop {
        let answer = ask(input, output, &format!("{label} [{default}]: "))?;
        let answer = if answer.is_empty() { default } else { &answer };
        match check_subdir(Path::new(answer)) {
            Ok(path) => return Ok(path),
            Err(error) => writeln!(output, "{error}")?,
        }
    }
}

/// A subfolder must be relative and stay inside the notes root.
fn check_subdir(path: &Path) -> Result<PathBuf> {
    ensure!(
        path.to_str()
            .is_some_and(|s| !s.contains(['\\', ':', '\0']))
            && !path.as_os_str().is_empty()
            && path
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_))),
        "Enter a relative subfolder inside the notes folder: {}",
        path.display()
    );
    Ok(path.to_path_buf())
}

/// Split the subfolders into ones to create and ones that already exist.
fn plan(
    root: &Path,
    subdirs: &[PathBuf],
    root_missing: bool,
) -> Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    let (mut create, mut reuse) = (Vec::new(), Vec::new());
    for sub in subdirs {
        let mut path = root.to_path_buf();
        let mut exists = !root_missing;
        for part in sub {
            path.push(part);
            if !exists {
                break;
            }
            match fs::symlink_metadata(&path) {
                Ok(meta) => ensure!(
                    meta.is_dir() && !meta.file_type().is_symlink(),
                    "Not a plain folder: {}",
                    path.display()
                ),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => exists = false,
                Err(e) => return Err(e.into()),
            }
        }
        if exists {
            reuse.push(sub.clone());
        } else {
            create.push(sub.clone());
        }
    }
    Ok((create, reuse))
}

/// Create a subfolder one level at a time. Refuse a symlink on the way.
fn make_subdir(root: &Path, sub: &Path) -> Result<()> {
    let mut path = root.to_path_buf();
    for part in sub {
        path.push(part);
        match fs::symlink_metadata(&path) {
            Ok(meta) => ensure!(
                meta.is_dir() && !meta.file_type().is_symlink(),
                "Not a plain folder: {}",
                path.display()
            ),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => fs::create_dir(&path)?,
            Err(e) => return Err(e.into()),
        }
    }
    ensure!(
        path.canonicalize()?.starts_with(root),
        "Folder leaves the notes directory: {}",
        path.display()
    );
    Ok(())
}
