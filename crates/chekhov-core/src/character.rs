//! Adding characters and finding where they turn up.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::load::same_name;
use crate::{slug, Project};

/// Creates `characters/<id>.md` and returns the id. Never replaces a file.
pub fn add_character(project: &Path, name: &str) -> io::Result<String> {
    let name = name.trim();
    let invalid = |message| io::Error::new(io::ErrorKind::InvalidInput, message);
    if name.is_empty() {
        return Err(invalid("type a name first"));
    }
    // These would break tags or the file's header.
    if name.contains(['[', ']', ',']) || name.chars().any(char::is_control) {
        return Err(invalid("a name can't contain brackets or commas"));
    }
    let existing = Project::load(project).map_err(io::Error::other)?;
    if existing.characters.iter().any(|c| same_name(&c.name, name)) {
        return Err(invalid("there's already a character with that name"));
    }

    let folder = project.join("characters");
    fs::create_dir_all(&folder)?;
    let base = match slug(name).as_str() {
        // `slug` falls back to "scene" for names with no letters or digits.
        "scene" if !name.eq_ignore_ascii_case("scene") => "character".to_string(),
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
    write!(file, "---\nname: \"{name}\"\nknows: []\n---\n\n")?;
    file.sync_all()?;
    Ok(id)
}

impl Project {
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
