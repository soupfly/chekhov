//! Snapshots and what-if branches. Both are plain copies of the story's text
//! files inside `.chekhov/`, so nothing here needs git or can lock a writer in.
//!
//! Before anything overwrites the story (restoring or merging), a snapshot is
//! taken, and files that would be removed go to the trash instead.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::save::replace;
use crate::slug;

const TOP_FILES: [&str; 7] = [
    "project.toml",
    "order.txt",
    "dismissed.txt",
    "ideas.md",
    "filters.txt",
    "structure.txt",
    "feedback.md",
];
const FOLDERS: [&str; 4] = ["scenes", "characters", "places", "items"];

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

/// The paths, relative to `root`, of every file that makes up a story.
pub(crate) fn story_files(root: &Path) -> io::Result<BTreeSet<String>> {
    let mut files: BTreeSet<String> = TOP_FILES
        .iter()
        .filter(|f| root.join(f).is_file())
        .map(|f| f.to_string())
        .collect();
    for folder in FOLDERS {
        let entries = match fs::read_dir(root.join(folder)) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        for entry in entries {
            let path = entry?.path();
            let name = path.file_name().and_then(|n| n.to_str());
            if let Some(name) = name.filter(|n| n.ends_with(".md") && path.is_file()) {
                files.insert(format!("{folder}/{name}"));
            }
        }
    }
    Ok(files)
}

fn copy_story(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for file in story_files(from)? {
        let target = to.join(&file);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(from.join(&file), target)?;
    }
    Ok(())
}

/// A saved copy of the whole story.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub name: String,
    pub folder: PathBuf,
    /// Milliseconds since 1970.
    pub taken: u128,
}

fn snapshots_folder(root: &Path) -> PathBuf {
    root.join(".chekhov").join("snapshots")
}

/// Saves a copy of the story under a name.
pub fn take_snapshot(root: &Path, name: &str) -> io::Result<Snapshot> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(invalid("give the snapshot a name"));
    }
    let all = snapshots_folder(root);
    fs::create_dir_all(&all)?;
    // Never reuse a folder, even for two snapshots in the same millisecond.
    let mut taken = now();
    let folder = loop {
        let folder = all.join(format!("{taken:015}"));
        match fs::create_dir(&folder) {
            Ok(()) => break folder,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => taken += 1,
            Err(e) => return Err(e),
        }
    };
    copy_story(root, &folder)?;
    replace(&folder.join("snapshot-name.txt"), &name)?;
    Ok(Snapshot {
        name,
        folder,
        taken,
    })
}

/// Newest first.
pub fn snapshots(root: &Path) -> Vec<Snapshot> {
    let Ok(entries) = fs::read_dir(snapshots_folder(root)) else {
        return Vec::new();
    };
    let mut all: Vec<Snapshot> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let folder = e.path();
            let taken = folder.file_name()?.to_str()?.parse().ok()?;
            let name = fs::read_to_string(folder.join("snapshot-name.txt")).ok()?;
            Some(Snapshot {
                name,
                folder,
                taken,
            })
        })
        .collect();
    all.sort_by_key(|s| std::cmp::Reverse(s.taken));
    all
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Removed,
    Changed,
}

/// One file that differs between two versions of a story.
#[derive(Debug, Clone)]
pub struct Change {
    pub path: String,
    pub kind: ChangeKind,
}

fn read(root: &Path, file: &str) -> io::Result<Option<Vec<u8>>> {
    match fs::read(root.join(file)) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// What would have to change to turn the story in `old` into the one in `new`.
pub fn changes(old: &Path, new: &Path) -> io::Result<Vec<Change>> {
    let mut files = story_files(old)?;
    files.extend(story_files(new)?);
    let mut found = Vec::new();
    for path in files {
        let kind = match (read(old, &path)?, read(new, &path)?) {
            (None, Some(_)) => ChangeKind::Added,
            (Some(_), None) => ChangeKind::Removed,
            (a, b) if a != b => ChangeKind::Changed,
            _ => continue,
        };
        found.push(Change { path, kind });
    }
    Ok(found)
}

/// The lines of one file in two versions, each marked ' ', '-' or '+'.
pub fn line_diff(old: &Path, new: &Path, file: &str) -> Vec<(char, String)> {
    let load = |root: &Path| fs::read_to_string(root.join(file)).unwrap_or_default();
    diff(&load(old), &load(new))
}

fn diff(old: &str, new: &str) -> Vec<(char, String)> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    let mark = |c: char, lines: &[&str]| -> Vec<(char, String)> {
        lines.iter().map(|l| (c, l.to_string())).collect()
    };
    // Skip what matches at both ends; usually that's nearly everything.
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = a[start..]
        .iter()
        .rev()
        .zip(b[start..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (am, bm) = (&a[start..a.len() - end], &b[start..b.len() - end]);

    let mut out = mark(' ', &a[..start]);
    if am.len().saturating_mul(bm.len()) > 1_000_000 {
        // Too different to line up without using a lot of memory.
        out.extend(mark('-', am));
        out.extend(mark('+', bm));
    } else {
        // Longest common subsequence, from the back.
        let width = bm.len() + 1;
        let mut length = vec![0u32; (am.len() + 1) * width];
        for i in (0..am.len()).rev() {
            for j in (0..bm.len()).rev() {
                length[i * width + j] = if am[i] == bm[j] {
                    length[(i + 1) * width + j + 1] + 1
                } else {
                    length[(i + 1) * width + j].max(length[i * width + j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < am.len() || j < bm.len() {
            if i < am.len() && j < bm.len() && am[i] == bm[j] {
                out.push((' ', am[i].to_string()));
                i += 1;
                j += 1;
            } else if j >= bm.len()
                || (i < am.len() && length[(i + 1) * width + j] >= length[i * width + j + 1])
            {
                out.push(('-', am[i].to_string()));
                i += 1;
            } else {
                out.push(('+', bm[j].to_string()));
                j += 1;
            }
        }
    }
    out.extend(mark(' ', &a[a.len() - end..]));
    out
}

/// Moves a story file to the trash.
fn trash(root: &Path, file: &str) -> io::Result<()> {
    let trash = root.join(".chekhov").join("trash");
    fs::create_dir_all(&trash)?;
    let name = file.replace('/', "-");
    fs::rename(root.join(file), trash.join(format!("{}-{name}", now())))
}

/// Makes one file in the story match the version in `source`.
fn take(root: &Path, source: &Path, file: &str) -> io::Result<()> {
    match fs::read_to_string(source.join(file)) {
        Ok(text) => {
            let target = root.join(file);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            replace(&target, &text)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if root.join(file).exists() {
                trash(root, file)?;
            }
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// Puts the story back the way a snapshot had it, after saving how it is now.
pub fn restore_snapshot(root: &Path, snapshot: &Snapshot) -> io::Result<()> {
    take_snapshot(root, &format!("Before going back to \"{}\"", snapshot.name))?;
    for change in changes(root, &snapshot.folder)? {
        take(root, &snapshot.folder, &change.path)?;
    }
    Ok(())
}

/// A copy of the story where something can be tried out.
#[derive(Debug, Clone)]
pub struct Branch {
    pub name: String,
    /// A story folder that can be opened like any other.
    pub story: PathBuf,
    /// The story as it was when the branch was made.
    pub base: PathBuf,
}

fn branches_folder(root: &Path) -> PathBuf {
    root.join(".chekhov").join("branches")
}

fn branch(folder: PathBuf) -> Option<Branch> {
    Some(Branch {
        name: fs::read_to_string(folder.join("name.txt")).ok()?,
        story: folder.join("story"),
        base: folder.join("base"),
    })
}

pub fn create_branch(root: &Path, name: &str) -> io::Result<Branch> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(invalid("give the branch a name"));
    }
    let folder = branches_folder(root).join(slug(&name));
    if folder.exists() {
        return Err(invalid("there's already a branch with that name"));
    }
    copy_story(root, &folder.join("base"))?;
    copy_story(root, &folder.join("story"))?;
    replace(&folder.join("name.txt"), &name)?;
    branch(folder).ok_or_else(|| invalid("couldn't read the new branch"))
}

pub fn branches(root: &Path) -> Vec<Branch> {
    let Ok(entries) = fs::read_dir(branches_folder(root)) else {
        return Vec::new();
    };
    let mut all: Vec<Branch> = entries
        .filter_map(Result::ok)
        .filter_map(|e| branch(e.path()))
        .collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// What happened when a branch was brought into the story.
#[derive(Debug, Default)]
pub struct Merge {
    pub applied: Vec<String>,
    /// Changed in both places. The story's version was kept.
    pub conflicts: Vec<String>,
}

/// Brings a branch's changes into the story. A file changed on both sides is
/// left alone and reported, and the branch is kept so nothing is lost.
pub fn merge_branch(root: &Path, branch: &Branch) -> io::Result<Merge> {
    take_snapshot(root, &format!("Before merging \"{}\"", branch.name))?;
    let mut merge = Merge::default();
    for change in changes(&branch.base, &branch.story)? {
        let base = read(&branch.base, &change.path)?;
        let ours = read(root, &change.path)?;
        if ours == read(&branch.story, &change.path)? {
            continue;
        }
        if ours == base {
            take(root, &branch.story, &change.path)?;
            merge.applied.push(change.path);
        } else {
            merge.conflicts.push(change.path);
        }
    }
    if merge.conflicts.is_empty() {
        discard_branch(root, branch)?;
    }
    Ok(merge)
}

/// Moves a branch to the trash.
pub fn discard_branch(root: &Path, branch: &Branch) -> io::Result<()> {
    let folder = branch
        .story
        .parent()
        .ok_or_else(|| invalid("not a branch"))?;
    let trash = root.join(".chekhov").join("trash");
    fs::create_dir_all(&trash)?;
    fs::rename(
        folder,
        trash.join(format!("{}-branch-{}", now(), slug(&branch.name))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_up_two_versions() {
        let marks: String = diff("a\nb\nc\n", "a\nx\nc\nd\n")
            .iter()
            .map(|(m, l)| format!("{m}{l} "))
            .collect();
        assert_eq!(marks, " a -b +x  c +d ");
    }
}
