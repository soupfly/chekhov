//! The order of scenes. They read in file-name order until the writer moves
//! one; from then on `order.txt` lists them. Files are never renamed, so
//! things that refer to a scene by name keep working.

use std::fs;
use std::io;
use std::path::Path;

use crate::save::replace;

const FILE: &str = "order.txt";
const HEADING: &str = "# The order of your scenes. Scenes not listed here come last.\n";

/// Listed scene ids, first to last. No file means none.
pub(crate) fn read(project: &Path) -> io::Result<Vec<String>> {
    match fs::read_to_string(project.join(FILE)) {
        Ok(text) => Ok(text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_string)
            .collect()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

pub(crate) fn write(project: &Path, ids: &[String]) -> io::Result<()> {
    let mut text = HEADING.to_string();
    for id in ids {
        text.push_str(id);
        text.push('\n');
    }
    replace(&project.join(FILE), &text)
}
