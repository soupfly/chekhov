//! Adding characters and finding where they turn up.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::load::same_name;
use crate::{slug, Character, Project};

/// Creates `characters/<id>.md` and returns the id. Never replaces a file.
pub fn add_character(project: &Path, name: &str) -> io::Result<String> {
    let name = checked_name(name)?;
    let existing = Project::load(project).map_err(io::Error::other)?;
    if existing.characters.iter().any(|c| same_name(&c.name, name)) {
        return Err(invalid("there's already a character with that name"));
    }
    create(
        &project.join("characters"),
        name,
        "character",
        &format!("---\nname: \"{name}\"\nknows: []\n---\n\n"),
    )
}

pub(crate) fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

/// A trimmed name that is safe to put in a tag or a file's header.
pub(crate) fn checked_name(name: &str) -> io::Result<&str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(invalid("type a name first"));
    }
    if name.contains(['[', ']', ',']) || name.chars().any(char::is_control) {
        return Err(invalid("a name can't contain brackets or commas"));
    }
    Ok(name)
}

/// Writes a new file in `folder`, named after `name`, and returns its id.
/// Never replaces a file.
pub(crate) fn create(folder: &Path, name: &str, fallback: &str, text: &str) -> io::Result<String> {
    fs::create_dir_all(folder)?;
    let base = match slug(name).as_str() {
        // `slug` falls back to "scene" for names with no letters or digits.
        "scene" if !name.eq_ignore_ascii_case("scene") => fallback.to_string(),
        other => other.to_string(),
    };
    let mut id = base.clone();
    let mut n = 1;
    let mut file = loop {
        match fs::File::create_new(folder.join(format!("{id}.md"))) {
            Ok(file) => break file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                n += 1;
                id = format!("{base}-{n}");
            }
            Err(e) => return Err(e),
        }
    };
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    Ok(id)
}

impl Project {
    /// The character a writer means by `name`: their name or an alias.
    pub fn character(&self, name: &str) -> Option<&Character> {
        self.characters
            .iter()
            .find(|c| same_name(&c.name, name))
            .or_else(|| {
                self.characters
                    .iter()
                    .find(|c| c.aliases.iter().any(|a| same_name(a, name)))
            })
    }

    /// Indexes of the scenes a character is in, or is tagged in.
    pub fn scenes_with(&self, name: &str) -> Vec<usize> {
        self.scenes
            .iter()
            .enumerate()
            .filter(|(_, scene)| {
                scene.present.iter().any(|p| same_name(p, name))
                    || scene
                        .tags
                        .iter()
                        .any(|t| t.who.as_deref().is_some_and(|w| same_name(w, name)))
            })
            .map(|(i, _)| i)
            .collect()
    }
}
