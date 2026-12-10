//! What the window is doing, kept apart from how it is drawn.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use chekhov_core::{
    add_character, add_scene, check, delete_scene, move_scene, restore_scene, set_dismissed,
    Direction, Finding, Project, SaveError, TextFile,
};

/// Save this long after the last keystroke.
pub const AUTOSAVE_AFTER: Duration = Duration::from_secs(2);

/// A scene that can still be brought back.
pub struct Deleted {
    pub title: String,
    id: String,
    trashed: PathBuf,
}

pub struct Editor {
    /// The most recently deleted scene.
    pub deleted: Option<Deleted>,
    folder: PathBuf,
    pub story: Option<(Project, Vec<Finding>)>,
    pub selected: usize,
    /// The id of the open character, or `None` when a scene is open.
    pub character: Option<String>,
    /// The open file. Only this one is held in memory.
    file: Option<TextFile>,
    pub text: String,
    typed_at: Option<Instant>,
    /// Another program changed the open file while we had unsaved edits.
    pub conflict: bool,
    /// Something went wrong that the writer should know about.
    pub error: Option<String>,
}

impl Editor {
    pub fn open(folder: PathBuf) -> Editor {
        let mut editor = Editor {
            deleted: None,
            folder,
            story: None,
            selected: 0,
            character: None,
            file: None,
            text: String::new(),
            typed_at: None,
            conflict: false,
            error: None,
        };
        editor.recheck();
        editor.load_scene(0);
        editor
    }

    pub fn unsaved(&self) -> bool {
        self.file.as_ref().is_some_and(|f| f.is_unsaved(&self.text))
    }

    /// Call after the writer changes the text.
    pub fn typed(&mut self) {
        self.typed_at = Some(Instant::now());
    }

    /// Saves if the writer has paused for long enough.
    pub fn autosave(&mut self) {
        if self.typed_at.is_some_and(|t| t.elapsed() >= AUTOSAVE_AFTER) {
            self.save();
        }
    }

    /// Returns false if there are edits that could not be saved.
    pub fn save(&mut self) -> bool {
        self.typed_at = None;
        if !self.unsaved() {
            return true;
        }
        if self.conflict {
            return false;
        }
        let Some(file) = &mut self.file else {
            return true;
        };
        match file.save(&self.text) {
            Ok(()) => {
                self.error = None;
                self.recheck();
                true
            }
            Err(SaveError::ChangedOnDisk) => {
                self.conflict = true;
                false
            }
            Err(e) => {
                self.error = Some(format!("Couldn't save: {e}"));
                false
            }
        }
    }

    /// Switches to a scene, saving first. Stays put if the save fails.
    pub fn select(&mut self, scene: usize) {
        let already_open = self.character.is_none() && scene == self.selected;
        if !already_open && self.save() {
            self.load_scene(scene);
        }
    }

    /// Switches to a character, in the same way.
    pub fn select_character(&mut self, id: &str) {
        if self.character.as_deref() != Some(id) && self.save() {
            self.load_character(id.to_string());
        }
    }

    /// Creates a scene at the end of the story and opens it. Returns true if
    /// it was created.
    pub fn add_scene(&mut self, title: &str) -> bool {
        if !self.save() {
            return false;
        }
        match add_scene(&self.folder, title) {
            Ok(id) => {
                self.error = None;
                self.recheck();
                self.load_scene_by_id(&id);
                true
            }
            Err(e) => {
                self.error = Some(format!("Couldn't add the scene: {e}"));
                false
            }
        }
    }

    /// Moves the open scene earlier or later in the story.
    pub fn move_scene(&mut self, direction: Direction) {
        let Some(id) = self.open_scene_id() else {
            return;
        };
        if !self.save() {
            return;
        }
        match move_scene(&self.folder, &id, direction) {
            Ok(()) => {
                self.recheck();
                self.load_scene_by_id(&id);
            }
            Err(e) => self.error = Some(format!("Couldn't move the scene: {e}")),
        }
    }

    /// Puts the open scene in the trash.
    pub fn delete_scene(&mut self) {
        let Some(id) = self.open_scene_id() else {
            return;
        };
        let title = self
            .story
            .as_ref()
            .and_then(|(p, _)| p.scenes.get(self.selected))
            .map_or_else(|| id.clone(), |s| s.title.clone());
        if !self.save() {
            return;
        }
        match delete_scene(&self.folder, &id) {
            Ok(trashed) => {
                self.deleted = Some(Deleted { title, id, trashed });
                self.error = None;
                self.recheck();
                self.load_scene(self.selected);
            }
            Err(e) => self.error = Some(format!("Couldn't delete the scene: {e}")),
        }
    }

    pub fn undo_delete(&mut self) {
        if !self.save() {
            return;
        }
        let Some(deleted) = self.deleted.take() else {
            return;
        };
        match restore_scene(&self.folder, &deleted.trashed, &deleted.id) {
            Ok(()) => {
                self.error = None;
                self.recheck();
                self.load_scene_by_id(&deleted.id);
            }
            Err(e) => {
                self.error = Some(format!(
                    "Couldn't bring it back: {e}. It's still in {}",
                    deleted.trashed.display()
                ));
            }
        }
    }

    /// The id of the scene being edited, if a scene is open.
    fn open_scene_id(&self) -> Option<String> {
        if self.character.is_some() || self.file.is_none() {
            return None;
        }
        let (project, _) = self.story.as_ref()?;
        project.scenes.get(self.selected).map(|s| s.id.clone())
    }

    fn load_scene_by_id(&mut self, id: &str) {
        let index = self
            .story
            .as_ref()
            .and_then(|(p, _)| p.scenes.iter().position(|s| s.id == id));
        if let Some(index) = index {
            self.load_scene(index);
        }
    }

    /// Creates a character and opens it. Returns true if it was created.
    pub fn add_character(&mut self, name: &str) -> bool {
        if !self.save() {
            return false;
        }
        match add_character(&self.folder, name) {
            Ok(id) => {
                self.error = None;
                self.recheck();
                self.load_character(id);
                true
            }
            Err(e) => {
                self.error = Some(format!("Couldn't add the character: {e}"));
                false
            }
        }
    }

    /// Picks up changes made by other programs. Never discards unsaved edits.
    pub fn refresh(&mut self) {
        let changed = self.file.as_ref().is_some_and(TextFile::changed_on_disk);
        if changed && self.unsaved() {
            self.conflict = true;
            return;
        }
        self.recheck();
        match self.character.take() {
            Some(id) => self.load_character(id),
            None => self.load_scene(self.selected),
        }
    }

    /// Resolves a conflict in favour of what is in the window.
    pub fn keep_mine(&mut self) {
        let Some(file) = &mut self.file else { return };
        match file.overwrite(&self.text) {
            Ok(()) => {
                self.conflict = false;
                self.error = None;
                self.recheck();
            }
            Err(e) => self.error = Some(format!("Couldn't save: {e}")),
        }
    }

    /// Resolves a conflict in favour of the file, keeping our text in the backups.
    pub fn take_theirs(&mut self) {
        let Some(file) = &mut self.file else { return };
        let result = file.keep_copy(&self.text).and_then(|copy| {
            let theirs = file.reload()?;
            Ok((copy, theirs))
        });
        match result {
            Ok((copy, theirs)) => {
                self.text = theirs;
                self.conflict = false;
                self.error = Some(format!("Your version was kept in {}", copy.display()));
                self.recheck();
            }
            Err(e) => self.error = Some(format!("Couldn't load the other version: {e}")),
        }
    }

    /// Hides a finding for good, or brings it back.
    pub fn set_dismissed(&mut self, id: &str, dismissed: bool) {
        match set_dismissed(&self.folder, id, dismissed) {
            Ok(()) => self.recheck(),
            Err(e) => self.error = Some(format!("Couldn't save that: {e}")),
        }
    }

    /// Reads the project again and reruns the checks. On failure the last good
    /// result stays on screen, so a half-typed header doesn't close the editor.
    fn recheck(&mut self) {
        match Project::load(&self.folder) {
            Ok(project) => {
                let findings = check(&project);
                self.story = Some((project, findings));
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn close_file(&mut self) {
        self.file = None;
        self.character = None;
        self.text.clear();
        self.typed_at = None;
        self.conflict = false;
    }

    fn load_character(&mut self, id: String) {
        self.close_file();
        match TextFile::character(&self.folder, &id) {
            Ok((file, text)) => {
                self.file = Some(file);
                self.text = text;
                self.character = Some(id);
            }
            Err(e) => self.error = Some(format!("Couldn't open this character: {e}")),
        }
    }

    fn load_scene(&mut self, scene: usize) {
        self.close_file();
        let Some((project, _)) = &self.story else {
            return;
        };
        self.selected = scene.min(project.scenes.len().saturating_sub(1));
        let Some(scene) = project.scenes.get(self.selected) else {
            return;
        };
        match TextFile::scene(&self.folder, &scene.id) {
            Ok((file, text)) => {
                self.file = Some(file);
                self.text = text;
            }
            Err(e) => self.error = Some(format!("Couldn't open this scene: {e}")),
        }
    }

    pub fn has_file(&self) -> bool {
        self.file.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    fn story(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("chekhov-ui-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("scenes")).unwrap();
        fs::write(root.join("project.toml"), "format_version = 1\n").unwrap();
        fs::write(root.join("scenes/1.md"), "One.\n").unwrap();
        fs::write(root.join("scenes/2.md"), "Two.\n").unwrap();
        root
    }

    fn read(root: &Path, scene: &str) -> String {
        fs::read_to_string(root.join("scenes").join(scene)).unwrap()
    }

    fn findings(editor: &Editor) -> usize {
        editor.story.as_ref().unwrap().1.len()
    }

    #[test]
    fn switching_scenes_saves_and_updates_the_findings() {
        let root = story("switch");
        let mut editor = Editor::open(root.clone());
        assert_eq!(findings(&editor), 0);

        editor.text.push_str("@plants [[compass]]\n");
        editor.typed();
        editor.select(1);

        assert_eq!(read(&root, "1.md"), "One.\n@plants [[compass]]\n");
        assert_eq!(editor.text, "Two.\n");
        assert_eq!(findings(&editor), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_conflict_blocks_switching_until_the_writer_chooses() {
        let root = story("choose");
        let mut editor = Editor::open(root.clone());
        editor.text = "Mine.\n".into();
        fs::write(root.join("scenes/1.md"), "Theirs.\n").unwrap();

        editor.select(1);
        assert!(editor.conflict);
        assert_eq!(editor.selected, 0);
        assert_eq!(editor.text, "Mine.\n");
        assert_eq!(read(&root, "1.md"), "Theirs.\n");

        editor.take_theirs();
        assert_eq!(editor.text, "Theirs.\n");
        assert!(!editor.unsaved());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refresh_picks_up_outside_edits_but_not_over_unsaved_ones() {
        let root = story("refresh");
        let mut editor = Editor::open(root.clone());
        fs::write(root.join("scenes/1.md"), "Changed.\n").unwrap();
        editor.refresh();
        assert_eq!(editor.text, "Changed.\n");

        editor.text = "Mine.\n".into();
        fs::write(root.join("scenes/1.md"), "Changed again.\n").unwrap();
        editor.refresh();
        assert!(editor.conflict);
        assert_eq!(editor.text, "Mine.\n");

        editor.keep_mine();
        assert_eq!(read(&root, "1.md"), "Mine.\n");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_dismissed_finding_stays_dismissed_after_reopening() {
        let root = story("dismiss");
        fs::write(root.join("scenes/1.md"), "@plants [[compass]]\n").unwrap();
        let mut editor = Editor::open(root.clone());
        editor.set_dismissed("unpaid:compass", true);

        let reopened = Editor::open(root.clone());
        let project = &reopened.story.as_ref().unwrap().0;
        assert!(project.dismissed.contains("unpaid:compass"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn adding_and_editing_a_character() {
        let root = story("character");
        let mut editor = Editor::open(root.clone());
        editor.text = "@Old Tom acts-on [[key]]\n".replace("Old Tom", "[[Old Tom]]");
        assert!(editor.add_character("Old Tom"));
        assert_eq!(editor.character.as_deref(), Some("old-tom"));
        // The scene was saved on the way, so the leak shows.
        assert_eq!(read(&root, "1.md"), "@[[Old Tom]] acts-on [[key]]\n");
        assert_eq!(findings(&editor), 1);

        // Saying he already knew clears it.
        editor.text = editor.text.replace("knows: []", "knows: [key]");
        editor.select(0);
        assert_eq!(editor.character, None);
        assert_eq!(findings(&editor), 0);
        let project = &editor.story.as_ref().unwrap().0;
        assert_eq!(project.scenes_with("old tom"), [0]);

        assert!(!editor.add_character("old tom"));
        assert!(!editor.add_character("  "));
        assert!(!editor.add_character("a [b]"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_new_scene_is_saved_last_and_opened() {
        let root = story("new-scene");
        let mut editor = Editor::open(root.clone());
        editor.text = "Edited.\n".into();
        assert!(editor.add_scene("The \"Ferry\""));

        assert_eq!(read(&root, "1.md"), "Edited.\n");
        assert_eq!(editor.selected, 2);
        assert!(editor.text.contains("present: []"));
        let (project, findings) = editor.story.as_ref().unwrap();
        assert_eq!(project.scenes[2].title, "The \"Ferry\"");
        // The blank fields in a new scene aren't mistakes.
        assert!(project.problems.is_empty());
        assert!(findings.is_empty());

        assert!(!editor.add_scene(" "));
        fs::remove_dir_all(root).unwrap();
    }

    fn order(editor: &Editor) -> Vec<&str> {
        let project = &editor.story.as_ref().unwrap().0;
        project.scenes.iter().map(|s| s.id.as_str()).collect()
    }

    #[test]
    fn moving_a_scene_keeps_it_open_and_is_remembered() {
        let root = story("move");
        let mut editor = Editor::open(root.clone());
        editor.text = "Edited.\n".into();
        editor.move_scene(Direction::Down);

        assert_eq!(order(&editor), ["2", "1"]);
        assert_eq!(editor.selected, 1);
        assert_eq!(editor.text, "Edited.\n");
        // Already last: nothing happens.
        editor.move_scene(Direction::Down);
        assert_eq!(order(&editor), ["2", "1"]);
        assert_eq!(order(&Editor::open(root.clone())), ["2", "1"]);

        assert!(editor.add_scene("Three"));
        assert_eq!(order(&editor), ["2", "1", "3-three"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_deleted_scene_can_be_brought_back_to_its_place() {
        let root = story("delete");
        let mut editor = Editor::open(root.clone());
        editor.text = "Last words.\n".into();
        editor.delete_scene();
        assert_eq!(order(&editor), ["2"]);
        assert_eq!(editor.text, "Two.\n");

        editor.undo_delete();
        assert_eq!(order(&editor), ["1", "2"]);
        assert_eq!(editor.text, "Last words.\n");
        assert!(editor.deleted.is_none());

        // Deleting everything is fine too.
        editor.delete_scene();
        editor.delete_scene();
        assert!(order(&editor).is_empty());
        assert!(!editor.has_file());
        editor.undo_delete();
        assert_eq!(order(&editor), ["2"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_broken_header_keeps_the_editor_open() {
        let root = story("broken");
        let mut editor = Editor::open(root.clone());
        editor.text = "---\ntitle: unfinished\n".into();
        assert!(editor.save());
        assert!(editor.error.is_some());
        assert!(editor.has_file());
        assert!(editor.story.is_some());
        fs::remove_dir_all(root).unwrap();
    }
}
