use anyhow::{Context, Result, bail, ensure};
use chrono::{SecondsFormat, Utc};
use regex::Regex;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub fn save(filename: &str, content: &str, folder: Option<&str>) -> Result<String> {
    static FILENAME: OnceLock<Regex> = OnceLock::new();
    let pattern = FILENAME.get_or_init(|| {
        Regex::new(r"\A[0-9]{4}-[0-9]{2}-[0-9]{2}_[0-9]{4}-[a-z0-9-]+\.md\z").expect("regex")
    });
    ensure!(pattern.is_match(filename), "Invalid note filename");
    ensure!(content.len() <= 1024 * 1024, "Note content exceeds 1 MiB");
    let folder = folder.unwrap_or("Reference/YouTube").trim_end_matches('/');
    let segments = folder.split('/').collect::<Vec<_>>();
    ensure!(
        (2..=3).contains(&segments.len())
            && segments[0] == "Reference"
            && segments[1..]
                .iter()
                .all(|s| { !matches!(*s, "" | "." | "..") && !s.contains(['\\', ':', '\0']) }),
        "Invalid folder: expected one or two segments under Reference/"
    );

    let home = PathBuf::from(std::env::var_os("HOME").context("HOME is not set")?);
    let root = std::env::var_os("YT_VAULT_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join("Documents/Obsidian/METJM"))
        .canonicalize()
        .context("Cannot resolve vault root")?;
    let reference = root.join("Reference");
    let parent = match resolve_dir(&root, &reference, Path::new(folder))? {
        Some(dir) => dir,
        None => {
            let reference_dir = ensure_dir(&root, &reference)?;
            ensure!(
                reference_dir == reference,
                "Reference must resolve to itself"
            );
            let fallback = ensure_dir(&root, &reference.join("YouTube"))?;
            ensure!(fallback.starts_with(&reference), "Folder leaves Reference/");
            fallback
        }
    };
    let path = parent.join(filename);
    let relative = path
        .strip_prefix(&root)?
        .to_str()
        .context("Invalid path encoding")?;
    let uri = obsidian_uri(relative);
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
    Ok(format!(
        "Saved note: {}\nObsidian URI: {uri}",
        path.display()
    ))
}

fn resolve_dir(root: &Path, reference: &Path, folder: &Path) -> Result<Option<PathBuf>> {
    let mut path = root.to_path_buf();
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

fn obsidian_uri(relative: &str) -> String {
    let mut uri = String::from("obsidian://open?vault=METJM&file=");
    for b in relative.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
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
