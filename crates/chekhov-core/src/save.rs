//! Editing a story's text files without ever losing the writer's work.
//!
//! - A save goes to a temporary file which then replaces the original, so a
//!   crash can't leave half a file.
//! - If something else changed the file since it was opened, nothing is written.
//! - Earlier versions are kept in `.chekhov/backups/`.

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How many old versions of each file are kept.
const BACKUPS_KEPT: usize = 20;
/// Autosave runs often; this stops it pushing every old version out of the backups.
const BACKUP_EVERY: Duration = Duration::from_secs(5 * 60);

#[derive(Debug)]
pub struct TextFile {
    path: PathBuf,
    backups: PathBuf,
    /// What the file held when we last read or wrote it.
    on_disk: String,
}

#[derive(Debug)]
pub enum SaveError {
    /// Another program changed or removed the file. Nothing was written.
    ChangedOnDisk,
    Io(io::Error),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::ChangedOnDisk => write!(f, "the file was changed by another program"),
            SaveError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for SaveError {}

impl From<io::Error> for SaveError {
    fn from(e: io::Error) -> Self {
        SaveError::Io(e)
    }
}

impl TextFile {
    /// Opens `scenes/<id>.md` and returns its whole text, header included.
    pub fn scene(project: &Path, id: &str) -> io::Result<(TextFile, String)> {
        let path = project.join("scenes").join(format!("{id}.md"));
        Self::open(path, project.join(".chekhov").join("backups").join(id))
    }

    /// Opens `characters/<id>.md` in the same way.
    pub fn character(project: &Path, id: &str) -> io::Result<(TextFile, String)> {
        let path = project.join("characters").join(format!("{id}.md"));
        let backups = project.join(".chekhov").join("backups").join("characters");
        Self::open(path, backups.join(id))
    }

    /// Opens `places/<id>.md` in the same way.
    pub fn place(project: &Path, id: &str) -> io::Result<(TextFile, String)> {
        Self::page(project, "places", id)
    }

    /// Opens any page: `<folder>/<id>.md`.
    pub fn page(project: &Path, folder: &str, id: &str) -> io::Result<(TextFile, String)> {
        let path = project.join(folder).join(format!("{id}.md"));
        let backups = project.join(".chekhov").join("backups");
        // Scenes sit at the top level, where earlier versions put them.
        let backups = match folder {
            "scenes" => backups.join(id),
            _ => backups.join(folder).join(id),
        };
        Self::open(path, backups)
    }

    fn open(path: PathBuf, backups: PathBuf) -> io::Result<(TextFile, String)> {
        let text = fs::read_to_string(&path)?;
        let file = TextFile {
            // Follow a link, so saving updates its target and keeps the link.
            path: fs::canonicalize(path)?,
            backups,
            on_disk: text.clone(),
        };
        Ok((file, text))
    }

    /// True if `text` differs from what was last read or written.
    pub fn is_unsaved(&self, text: &str) -> bool {
        text != self.on_disk
    }

    /// True if another program has changed the file since we last saw it.
    pub fn changed_on_disk(&self) -> bool {
        fs::read_to_string(&self.path).map_or(true, |now| now != self.on_disk)
    }

    /// Saves, unless someone else has changed the file in the meantime.
    pub fn save(&mut self, text: &str) -> Result<(), SaveError> {
        if !self.is_unsaved(text) {
            return Ok(());
        }
        if self.changed_on_disk() {
            return Err(SaveError::ChangedOnDisk);
        }
        if !self.backed_up_recently() {
            self.keep_copy(&self.on_disk)?;
        }
        replace(&self.path, text)?;
        self.on_disk = text.to_string();
        Ok(())
    }

    /// Saves over an outside change, after backing that change up.
    pub fn overwrite(&mut self, text: &str) -> io::Result<()> {
        match fs::read_to_string(&self.path) {
            Ok(theirs) => {
                self.keep_copy(&theirs)?;
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            // Unreadable (e.g. no longer text): don't destroy what we can't back up.
            Err(e) => return Err(e),
        }
        replace(&self.path, text)?;
        self.on_disk = text.to_string();
        Ok(())
    }

    /// Reads the file again, replacing what we thought was on disk.
    pub fn reload(&mut self) -> io::Result<String> {
        self.on_disk = fs::read_to_string(&self.path)?;
        Ok(self.on_disk.clone())
    }

    /// Judged by the files themselves, so reopening a scene doesn't reset it.
    fn backed_up_recently(&self) -> bool {
        list(&self.backups)
            .ok()
            .and_then(|copies| number(copies.last()?))
            .is_some_and(|newest| now().abs_diff(newest) < BACKUP_EVERY.as_millis())
    }

    /// Earlier versions of this file, newest first.
    pub fn backups(&self) -> Vec<PathBuf> {
        let mut copies = list(&self.backups).unwrap_or_default();
        copies.reverse();
        copies
    }

    /// Writes `text` into the backups folder and drops the oldest ones.
    pub fn keep_copy(&self, text: &str) -> io::Result<PathBuf> {
        fs::create_dir_all(&self.backups)?;
        let mut stamp = now();
        // Never reuse a name, even for two copies in the same millisecond.
        let mut copies = list(&self.backups)?;
        if let Some(newest) = copies.last().and_then(|p| number(p)) {
            stamp = stamp.max(newest + 1);
        }
        let path = self.backups.join(format!("{stamp:015}.md"));
        replace(&path, text)?;
        copies.push(path.clone());

        let extra = copies.len().saturating_sub(BACKUPS_KEPT);
        for old in &copies[..extra] {
            fs::remove_file(old)?;
        }
        Ok(path)
    }
}

/// Milliseconds since 1970, used to name backups.
fn now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

/// Our backup files in `folder`, oldest first.
fn list(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if number(&path).is_some() {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn number(path: &Path) -> Option<u128> {
    path.file_name()?
        .to_str()?
        .strip_suffix(".md")?
        .parse()
        .ok()
}

/// Replaces a file's contents in one step.
pub(crate) fn replace(path: &Path, text: &str) -> io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    // Not ending in .md, so a leftover is never mistaken for a scene.
    let temporary = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    let result = (|| {
        let mut file = fs::File::create(&temporary)?;
        if let Ok(existing) = fs::metadata(path) {
            file.set_permissions(existing.permissions())?;
        }
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh project folder holding one scene that says "first".
    fn setup(name: &str) -> (PathBuf, TextFile) {
        let root = std::env::temp_dir().join(format!("chekhov-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("scenes")).unwrap();
        fs::write(root.join("scenes/a.md"), "first").unwrap();
        let (file, text) = TextFile::scene(&root, "a").unwrap();
        assert_eq!(text, "first");
        (root, file)
    }

    fn scene(root: &Path) -> String {
        fs::read_to_string(root.join("scenes/a.md")).unwrap()
    }

    fn backups(root: &Path) -> Vec<String> {
        list(&root.join(".chekhov/backups/a"))
            .unwrap_or_default()
            .iter()
            .map(|p| fs::read_to_string(p).unwrap())
            .collect()
    }

    #[test]
    fn saving_keeps_the_old_version_and_leaves_no_temporary_file() {
        let (root, mut file) = setup("save");
        file.save("second").unwrap();
        file.save("third").unwrap();
        assert_eq!(scene(&root), "third");
        // Only one backup: the two saves were close together.
        assert_eq!(backups(&root), ["first"]);
        assert_eq!(fs::read_dir(root.join("scenes")).unwrap().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reopening_a_scene_does_not_add_another_backup() {
        let (root, mut file) = setup("reopen");
        file.save("second").unwrap();
        let (mut again, _) = TextFile::scene(&root, "a").unwrap();
        again.save("third").unwrap();
        assert_eq!(backups(&root), ["first"]);

        // Once the newest backup is old enough, the next save makes another.
        let folder = root.join(".chekhov/backups/a");
        let newest = list(&folder).unwrap().pop().unwrap();
        let old = now() - BACKUP_EVERY.as_millis() - 1;
        fs::rename(newest, folder.join(format!("{old:015}.md"))).unwrap();
        again.save("fourth").unwrap();
        assert_eq!(backups(&root), ["first", "third"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_outside_change_is_never_overwritten_silently() {
        let (root, mut file) = setup("conflict");
        fs::write(root.join("scenes/a.md"), "theirs").unwrap();
        assert!(matches!(file.save("mine"), Err(SaveError::ChangedOnDisk)));
        assert_eq!(scene(&root), "theirs");

        file.overwrite("mine").unwrap();
        assert_eq!(scene(&root), "mine");
        assert_eq!(backups(&root), ["theirs"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_deleted_file_counts_as_an_outside_change() {
        let (root, mut file) = setup("deleted");
        fs::remove_file(root.join("scenes/a.md")).unwrap();
        assert!(matches!(file.save("mine"), Err(SaveError::ChangedOnDisk)));
        file.overwrite("mine").unwrap();
        assert_eq!(scene(&root), "mine");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn only_the_newest_backups_are_kept() {
        let (root, file) = setup("rotate");
        for i in 0..BACKUPS_KEPT + 5 {
            file.keep_copy(&i.to_string()).unwrap();
        }
        let kept = backups(&root);
        assert_eq!(kept.len(), BACKUPS_KEPT);
        assert_eq!(kept.first().unwrap(), "5");
        assert_eq!(kept.last().unwrap(), "24");
        fs::remove_dir_all(root).unwrap();
    }
}
