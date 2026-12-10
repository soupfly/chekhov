//! Adding, moving and deleting scenes.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{order, slug, Project};

/// Creates a new last scene in `scenes/` and returns its id. Never replaces a file.
pub fn add_scene(project: &Path, title: &str) -> io::Result<String> {
    let title = title.trim();
    let invalid = |message| io::Error::new(io::ErrorKind::InvalidInput, message);
    if title.is_empty() {
        return Err(invalid("type a title first"));
    }
    if title.chars().any(char::is_control) {
        return Err(invalid("a title has to fit on one line"));
    }
    let existing = Project::load(project).map_err(io::Error::other)?;

    let folder = project.join("scenes");
    fs::create_dir_all(&folder)?;
    let id = next_id(existing.scenes.iter().map(|s| s.id.as_str()), &slug(title));
    let mut file = fs::File::create_new(folder.join(format!("{id}.md")))?;
    write!(
        file,
        "---\ntitle: \"{title}\"\npov:\nplace:\nwhen:\npresent: []\n---\n\n"
    )?;
    file.sync_all()?;

    // If the writer has reordered scenes, put this one at the end of their list,
    // even if a deleted scene once had the same file name.
    let mut listed = order::read(project)?;
    if !listed.is_empty() {
        listed.retain(|other| other != &id);
        listed.push(id.clone());
        order::write(project, &listed)?;
    }
    Ok(id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

/// Moves a scene one place earlier or later. At either end, nothing happens.
pub fn move_scene(project: &Path, id: &str, direction: Direction) -> io::Result<()> {
    let loaded = Project::load(project).map_err(io::Error::other)?;
    let mut ids: Vec<String> = loaded.scenes.into_iter().map(|s| s.id).collect();
    let Some(from) = ids.iter().position(|other| other == id) else {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no such scene"));
    };
    let to = match direction {
        Direction::Up => from.checked_sub(1),
        Direction::Down => Some(from + 1).filter(|&to| to < ids.len()),
    };
    let Some(to) = to else { return Ok(()) };
    ids.swap(from, to);
    order::write(project, &ids)
}

/// Moves a scene into `.chekhov/trash/` and returns where it went.
pub fn delete_scene(project: &Path, id: &str) -> io::Result<PathBuf> {
    let trash = project.join(".chekhov").join("trash");
    fs::create_dir_all(&trash)?;
    // The time in the name means an earlier deletion is never replaced.
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let trashed = trash.join(format!("{stamp}-{id}.md"));
    fs::rename(project.join("scenes").join(format!("{id}.md")), &trashed)?;
    Ok(trashed)
}

/// Brings a deleted scene back. Never replaces a scene that has taken its name.
pub fn restore_scene(project: &Path, trashed: &Path, id: &str) -> io::Result<()> {
    let path = project.join("scenes").join(format!("{id}.md"));
    if path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "another scene now has that file name",
        ));
    }
    fs::rename(trashed, path)
}

/// A file name that sorts after every existing one, numbered like them if possible.
fn next_id<'a>(ids: impl Iterator<Item = &'a str>, name: &str) -> String {
    let mut last = "";
    let mut highest = 0u64;
    let mut width = 0;
    for id in ids {
        last = last.max(id);
        let digits: String = id.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(n) = digits.parse::<u64>() {
            highest = highest.max(n);
            width = width.max(digits.len());
        }
    }
    let width = if width == 0 { 3 } else { width };
    let numbered = format!("{:0width$}-{name}", highest.saturating_add(1));
    if numbered.as_str() > last {
        numbered
    } else {
        // e.g. after "99-x" or "epilogue": extending the last name always sorts later.
        format!("{last}-{name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn next(ids: &[&str]) -> String {
        next_id(ids.iter().copied(), "new")
    }

    #[test]
    fn new_scenes_always_go_last() {
        assert_eq!(next(&[]), "001-new");
        assert_eq!(next(&["001-a", "002-b"]), "003-new");
        assert_eq!(next(&["01-a", "10-b"]), "11-new");
        assert_eq!(next(&["98-a", "99-b"]), "99-b-new");
        assert_eq!(next(&["001-a", "epilogue"]), "epilogue-new");
    }
}
