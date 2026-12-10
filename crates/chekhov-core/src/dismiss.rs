//! Findings the writer has decided are fine, kept in `dismissed.txt`, one per
//! line, optionally followed by a tab and the reason. It lives with the story
//! (not in `.chekhov/`) so it syncs and versions with it.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

use crate::save::replace;

const FILE: &str = "dismissed.txt";
const HEADING: &str = "# Findings you've dismissed in Chekhov, one per line.\n";

fn id_of(line: &str) -> &str {
    line.split('\t').next().unwrap_or_default().trim()
}

/// The dismissed finding ids and their reasons. No file means none.
pub(crate) fn read(project: &Path) -> io::Result<HashMap<String, String>> {
    Ok(contents(project)?
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .map(|line| {
            let reason = line.split_once('\t').map_or("", |(_, r)| r.trim());
            (id_of(line).to_string(), reason.to_string())
        })
        .collect())
}

/// Dismisses a finding, or brings it back. Other lines are left as they are.
pub fn set_dismissed(project: &Path, id: &str, dismissed: bool) -> io::Result<()> {
    if dismissed && read(project)?.contains_key(id) {
        return Ok(());
    }
    write(project, id, dismissed.then_some(""))
}

/// Dismisses a finding and notes why.
pub fn set_reason(project: &Path, id: &str, reason: &str) -> io::Result<()> {
    write(project, id, Some(reason))
}

fn write(project: &Path, id: &str, reason: Option<&str>) -> io::Result<()> {
    let old = contents(project)?;
    let entry = reason.map(|reason| {
        let reason = reason.replace(['\t', '\r', '\n'], " ");
        match reason.trim() {
            "" => format!("{id}\n"),
            reason => format!("{id}\t{reason}\n"),
        }
    });
    let mut new = String::new();
    let mut written = false;
    for line in old.lines() {
        if !line.trim_start().starts_with('#') && id_of(line) == id {
            // Keep it where it was.
            if let (Some(entry), false) = (&entry, written) {
                new.push_str(entry);
                written = true;
            }
        } else {
            new.push_str(line);
            new.push('\n');
        }
    }
    if let (Some(entry), false) = (&entry, written) {
        if new.is_empty() {
            new.push_str(HEADING);
        }
        new.push_str(entry);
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
