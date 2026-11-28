use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Folder,
    #[default]
    Obsidian,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AgentName {
    #[default]
    Claude,
    Codex,
    Custom,
    None,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Agent {
    pub name: AgentName,
    pub cmd: String,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    pub mode: Mode,
    pub notes_dir: Option<PathBuf>,
    pub vault: Option<String>,
    pub transcripts_subdir: Option<PathBuf>,
    pub summaries_subdir: Option<PathBuf>,
    pub agent: Agent,
}

pub struct Resolved {
    pub mode: Mode,
    pub root: PathBuf,
    pub vault: String,
    pub transcripts: PathBuf,
    pub summaries: PathBuf,
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

pub fn config_path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| !p.is_empty())
        .map_or_else(|| home().join(".config"), PathBuf::from)
        .join("yt-note/config.toml")
}

pub fn expand_home(path: &Path, home: &Path) -> PathBuf {
    path.strip_prefix("~")
        .map_or_else(|_| path.into(), |tail| home.join(tail))
}

fn subdir(path: &Path) -> Result<&Path> {
    ensure!(
        path.to_str()
            .is_some_and(|s| !s.contains(['\\', ':', '\0']))
            && !path.as_os_str().is_empty()
            && path.components().all(|c| matches!(c, Component::Normal(_))),
        "Expected a relative subdirectory: {}",
        path.display()
    );
    Ok(path)
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => {
                toml::from_str(&text).with_context(|| format!("Invalid config: {}", path.display()))
            }
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("Cannot read {}", path.display())),
        }
    }

    pub fn save(&self, path: &Path, overwrite: bool) -> Result<()> {
        let text = toml::to_string_pretty(self)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(!overwrite)
            .truncate(overwrite)
            .open(path)
            .with_context(|| format!("Cannot write {}", path.display()))?;
        file.write_all(text.as_bytes())?;
        Ok(())
    }

    pub fn transcript_subdir(&self) -> &Path {
        self.transcripts_subdir.as_deref().unwrap_or_else(|| {
            Path::new(match self.mode {
                Mode::Folder => "transcripts",
                Mode::Obsidian => "Transcripts/yt",
            })
        })
    }

    pub fn summary_subdir(&self) -> &Path {
        self.summaries_subdir.as_deref().unwrap_or_else(|| {
            Path::new(match self.mode {
                Mode::Folder => "notes",
                Mode::Obsidian => "Reference",
            })
        })
    }

    fn resolve(&self, home: &Path, env: impl Fn(&str) -> Option<OsString>) -> Result<Resolved> {
        let root = env("YT_VAULT_ROOT")
            .map(PathBuf::from)
            .or_else(|| self.notes_dir.as_ref().map(|p| expand_home(p, home)))
            .unwrap_or_else(|| {
                home.join(match self.mode {
                    Mode::Folder => "yt-note",
                    Mode::Obsidian => "Documents/Obsidian/METJM",
                })
            });
        let directory = |key, fallback| -> Result<PathBuf> {
            if let Some(path) = env(key) {
                Ok(path.into())
            } else {
                Ok(root.join(subdir(fallback)?))
            }
        };
        Ok(Resolved {
            mode: self.mode,
            vault: self.vault.clone().unwrap_or_else(|| "METJM".into()),
            transcripts: directory("YT_VAULT", self.transcript_subdir())?,
            summaries: directory("YT_NOTES_DIR", self.summary_subdir())?,
            root,
        })
    }
}

pub fn resolved() -> Result<Resolved> {
    Config::load(&config_path())?.resolve(&home(), |key| std::env::var_os(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_uses_legacy_layout() {
        let home = tempfile::tempdir().unwrap();
        let config = Config::load(&home.path().join("absent.toml")).unwrap();
        let result = config.resolve(home.path(), |_| None).unwrap();
        assert_eq!(result.mode, Mode::Obsidian);
        assert_eq!(result.vault, "METJM");
        assert_eq!(
            result.transcripts,
            home.path().join("Documents/Obsidian/METJM/Transcripts/yt")
        );
        assert_eq!(result.summaries, result.root.join("Reference"));
    }

    #[test]
    fn env_overrides_saved_config() {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("xdg/yt-note/config.toml");
        let config = Config {
            mode: Mode::Folder,
            notes_dir: Some("~/chosen".into()),
            vault: Some("My Vault".into()),
            transcripts_subdir: Some("text".into()),
            summaries_subdir: Some("markdown".into()),
            ..Config::default()
        };
        config.save(&path, false).unwrap();
        let config = Config::load(&path).unwrap();
        let result = config.resolve(home.path(), |_| None).unwrap();
        assert_eq!(result.transcripts, home.path().join("chosen/text"));
        assert_eq!(result.summaries, home.path().join("chosen/markdown"));
        assert_eq!(result.vault, "My Vault");
        let result = config
            .resolve(home.path(), |key| match key {
                "YT_VAULT_ROOT" => Some(home.path().join("override").into_os_string()),
                _ => None,
            })
            .unwrap();
        assert_eq!(result.transcripts, result.root.join("text"));
        let result = config
            .resolve(home.path(), |key| {
                Some(home.path().join(key).into_os_string())
            })
            .unwrap();
        assert_eq!(result.root, home.path().join("YT_VAULT_ROOT"));
        assert_eq!(result.transcripts, home.path().join("YT_VAULT"));
        assert_eq!(result.summaries, home.path().join("YT_NOTES_DIR"));
    }
}
