//! Adding a scene to the end of a story.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::{slug, Project};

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
    Ok(id)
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
