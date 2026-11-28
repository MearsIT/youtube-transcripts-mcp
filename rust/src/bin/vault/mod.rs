use anyhow::{Context, Result, bail, ensure};
use chrono::{SecondsFormat, Utc};
use regex::Regex;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use yt_note::config::{self, Mode};

pub fn save(filename: &str, content: &str, folder: Option<&str>) -> Result<String> {
    static FILENAME: OnceLock<Regex> = OnceLock::new();
    let pattern = FILENAME.get_or_init(|| {
        Regex::new(r"\A[0-9]{4}-[0-9]{2}-[0-9]{2}_[0-9]{4}-[a-z0-9-]+\.md\z").expect("regex")
    });
    ensure!(pattern.is_match(filename), "Invalid note filename");
    ensure!(content.len() <= 1024 * 1024, "Note content exceeds 1 MiB");
    let config = config::resolved()?;
    let home = PathBuf::from(std::env::var_os("HOME").context("HOME is not set")?);
    let reference = std::path::absolute(&config.summaries)?;
    let root_path = std::path::absolute(&config.root)?;
    let base = reference
        .strip_prefix(&root_path)
        .context("Folder leaves the vault")?;
    ensure!(
        base.components()
            .all(|c| matches!(c, std::path::Component::Normal(_))),
        "Folder leaves the vault"
    );
    let folder = folder
        .map(|folder| {
            let folder = folder.trim_end_matches('/');
            let prefix = base.to_str().context("Invalid path encoding")?;
            let suffix = folder
                .strip_prefix(prefix)
                .and_then(|s| s.strip_prefix('/'));
            let valid = suffix.filter(|s| {
                let segments: Vec<_> = s.split('/').collect();
                (1..=2).contains(&segments.len())
                    && segments
                        .iter()
                        .all(|s| !matches!(*s, "" | "." | "..") && !s.contains(['\\', ':', '\0']))
            });
            valid.context(format!(
                "Invalid folder: expected one or two segments under {prefix}/"
            ))
        })
        .transpose()?;
    let root = root_path
        .canonicalize()
        .context("Cannot resolve vault root")?;
    let mut reference = root.clone();
    for segment in base {
        reference.push(segment);
        ensure!(
            ensure_dir(&root, &reference)? == reference,
            "Summary directory must resolve to itself"
        );
    }
    let existing = match folder {
        Some(folder) => resolve_dir(&root, &reference, Path::new(folder))?,
        None => None,
    };
    let parent = if let Some(dir) = existing {
        dir
    } else if config.mode == Mode::Obsidian {
        let fallback = ensure_dir(&root, &reference.join("YouTube"))?;
        ensure!(fallback.starts_with(&reference), "Folder leaves Reference/");
        fallback
    } else {
        reference
    };
    let path = parent.join(filename);
    let relative = path
        .strip_prefix(&root)?
        .to_str()
        .context("Invalid path encoding")?;
    let (label, uri) = match config.mode {
        Mode::Obsidian => ("Obsidian URI", obsidian_uri(&config.vault, relative)),
        Mode::Folder => (
            "File URI",
            format!(
                "file://{}",
                encode(path.to_str().context("Invalid path encoding")?, true)
            ),
        ),
    };
    let mut note = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .with_context(|| format!("Cannot create {}", path.display()))?;
    note.write_all(content.as_bytes())?;
    let title = frontmatter_title(content).unwrap_or(filename);
    update_last(&home, title, relative, &uri).with_context(|| {
        format!(
            "Saved {}, but could not update the last-summary cache",
            path.display()
        )
    })?;
    Ok(format!("Saved note: {}\n{label}: {uri}", path.display()))
}

fn resolve_dir(root: &Path, reference: &Path, folder: &Path) -> Result<Option<PathBuf>> {
    let mut path = reference.to_path_buf();
    for segment in folder {
        path.push(segment);
        match fs::symlink_metadata(&path) {
            Ok(_) => {
                path = checked_dir(root, &path)?;
                ensure!(path.starts_with(reference), "Folder leaves Reference/");
            }
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(Some(path))
}

fn ensure_dir(root: &Path, path: &Path) -> Result<PathBuf> {
    match fs::create_dir(path) {
        Ok(()) => (),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e.into()),
    }
    checked_dir(root, path)
}

fn checked_dir(root: &Path, path: &Path) -> Result<PathBuf> {
    let resolved = path.canonicalize()?;
    ensure!(resolved.starts_with(root), "Folder leaves the vault");
    if !resolved.is_dir() {
        bail!("Not a directory: {}", path.display());
    }
    Ok(resolved)
}

fn frontmatter_title(content: &str) -> Option<&str> {
    let mut lines = content.lines();
    if lines.next()? != "---" {
        return None;
    }
    let mut title = None;
    for line in lines {
        if line == "---" {
            return title;
        }
        if let Some(value) = line.strip_prefix("title:") {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .unwrap_or(value);
            if !value.is_empty() && title.is_none() {
                title = Some(value);
            }
        }
    }
    None
}

fn obsidian_uri(vault: &str, relative: &str) -> String {
    format!(
        "obsidian://open?vault={}&file={}",
        encode(vault, false),
        encode(relative, false)
    )
}

fn encode(value: &str, keep_slash: bool) -> String {
    let mut uri = String::new();
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) || (keep_slash && b == b'/') {
            uri.push(char::from(b));
        } else {
            write!(uri, "%{b:02X}").expect("write to string");
        }
    }
    uri
}

fn update_last(home: &Path, title: &str, relative: &str, uri: &str) -> Result<()> {
    let cache = home.join(".cache");
    fs::create_dir_all(&cache)?;
    let last = cache.join("youtube-captions.last");
    let now = Utc::now();
    let temp = cache.join(format!(
        "youtube-captions.last.{}.{}",
        std::process::id(),
        now.format("%s%9f")
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let title = title.replace(['\t', '\r', '\n'], " ");
    let relative = relative.replace(['\t', '\r', '\n'], " ");
    let time = now.to_rfc3339_opts(SecondsFormat::Secs, true);
    let written = writeln!(file, "{title}\t{relative}\t{uri}\t{time}");
    drop(file);
    let result = written.and_then(|()| fs::rename(&temp, last));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.context("Cannot replace cache record")
}
