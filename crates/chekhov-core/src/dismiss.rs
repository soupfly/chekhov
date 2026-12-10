//! Findings the writer has decided are fine, kept in `dismissed.txt`.
//! It lives with the story (not in `.chekhov/`) so it syncs and versions with it.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use crate::save::replace;

const FILE: &str = "dismissed.txt";
const HEADING: &str = "# Findings you've dismissed in Chekhov, one per line.\n";

/// The dismissed finding ids. No file means none.
pub(crate) fn read(project: &Path) -> io::Result<HashSet<String>> {
    Ok(contents(project)?
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect())
}

/// Dismisses a finding, or brings it back. Other lines are left as they are.
pub fn set_dismissed(project: &Path, id: &str, dismissed: bool) -> io::Result<()> {
    let old = contents(project)?;
    let mut new: String = old
        .lines()
        .filter(|line| line.trim() != id)
        .map(|line| format!("{line}\n"))
        .collect();
    if dismissed {
        if new.is_empty() {
            new.push_str(HEADING);
        }
        new.push_str(id);
        new.push('\n');
    }
    if new == old {
        return Ok(());
    }
    replace(&project.join(FILE), &new)
}

fn contents(project: &Path) -> io::Result<String> {
    match fs::read_to_string(project.join(FILE)) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
    }
}
