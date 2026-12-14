//! The first screen: pick up a recent story, start one, open one, or import
//! a manuscript. The file list is our own, which avoids a large dialog library.

use std::fs;
use std::path::{Path, PathBuf};

use chekhov_core::{
    import_scrivener, slug, split, write_project, write_sample, Manuscript, Sample, Template,
};
use eframe::egui;

const RECENT_KEPT: usize = 8;

#[derive(Clone, Copy, PartialEq)]
enum Browsing {
    ForStory,
    ForManuscript,
}

struct Entry {
    path: PathBuf,
    name: String,
    kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Story,
    Folder,
    Scrivener,
    Manuscript,
}

pub struct Start {
    /// Where new and imported stories go.
    documents: PathBuf,
    recent_file: Option<PathBuf>,
    recent: Vec<PathBuf>,
    new_title: String,
    template: Template,
    browsing: Option<Browsing>,
    folder: PathBuf,
    /// The contents of `folder`, read once when it is opened.
    entries: Vec<Entry>,
    error: Option<String>,
    /// Set when the Help button is pressed; the window opens the guide.
    pub wants_guide: bool,
}

impl Start {
    pub fn new() -> Start {
        let home = std::env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from);
        let config =
            std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| home.join(".config"), PathBuf::from);
        let documents = home.join("Documents");
        let folder = if documents.is_dir() {
            documents.clone()
        } else {
            home
        };
        let recent_file = config.join("chekhov").join("recent.txt");
        Start {
            documents,
            recent: read_recent(&recent_file),
            recent_file: Some(recent_file),
            new_title: String::new(),
            template: Template::Novel,
            browsing: None,
            folder,
            entries: Vec::new(),
            error: None,
            wants_guide: false,
        }
    }

    /// If Chekhov has never been run here, makes the sample story and returns
    /// it, so a new user sees a real finding straight away.
    pub fn first_run(&mut self) -> Option<PathBuf> {
        let never = self.recent_file.as_ref().is_some_and(|f| !f.exists());
        if !never {
            return None;
        }
        match sample(&self.documents, Sample::SaltRoad) {
            Ok(folder) => Some(folder),
            Err(e) => {
                self.error = Some(e);
                None
            }
        }
    }

    /// Puts a story at the top of the recent list.
    pub fn remember(&mut self, story: &Path) {
        let Ok(story) = fs::canonicalize(story) else {
            return;
        };
        if !is_story(&story) {
            return;
        }
        self.recent.retain(|p| p != &story);
        self.recent.insert(0, story);
        self.recent.truncate(RECENT_KEPT);
        self.browsing = None;
        self.error = None;
        if let Some(file) = &self.recent_file {
            // Losing the recent list is harmless, so a failure isn't reported.
            let _ = write_recent(file, &self.recent);
        }
    }

    /// Draws the screen. Returns a story folder once the writer has chosen one.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<PathBuf> {
        let mut chosen = None;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Chekhov");
            ui.label("A story planner that checks your continuity.");
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().warn_fg_color, error);
            }
            ui.add_space(12.0);

            if let Some(browsing) = self.browsing {
                chosen = self.browser(ui, browsing);
                return;
            }

            ui.horizontal(|ui| {
                if ui.button("Open a story...").clicked() {
                    self.browse(Browsing::ForStory);
                }
                if ui.button("Import a manuscript...").clicked() {
                    self.browse(Browsing::ForManuscript);
                }
                if ui.button("Help").on_hover_text("The guide (F1)").clicked() {
                    self.wants_guide = true;
                }
                ui.menu_button("Try a sample story", |ui| {
                    for which in Sample::ALL {
                        if ui.button(which.label()).clicked() {
                            match sample(&self.documents, which) {
                                Ok(folder) => chosen = Some(folder),
                                Err(e) => self.error = Some(e),
                            }
                            ui.close();
                        }
                    }
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let field = ui.add(
                    egui::TextEdit::singleline(&mut self.new_title).hint_text("New story title"),
                );
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                egui::ComboBox::from_id_salt("template")
                    .selected_text(self.template.label())
                    .show_ui(ui, |ui| {
                        for t in Template::ALL {
                            ui.selectable_value(&mut self.template, t, t.label());
                        }
                    });
                if ui.button("Create").clicked() || enter {
                    match new_story(&self.new_title, self.template, &self.documents) {
                        Ok(folder) => {
                            self.new_title.clear();
                            chosen = Some(folder);
                        }
                        Err(e) => self.error = Some(e),
                    }
                }
            });
            ui.weak(format!(
                "New and imported stories are saved in {}",
                self.documents.display()
            ));

            if !self.recent.is_empty() {
                ui.add_space(16.0);
                ui.strong("Recent stories");
                for story in &self.recent {
                    let name = file_name(story);
                    if ui
                        .link(name)
                        .on_hover_text(story.display().to_string())
                        .clicked()
                    {
                        chosen = Some(story.clone());
                    }
                }
            }
        });
        chosen
    }

    fn browse(&mut self, browsing: Browsing) {
        self.browsing = Some(browsing);
        self.error = None;
        self.go_to(self.folder.clone());
    }

    fn go_to(&mut self, folder: PathBuf) {
        match list(&folder, self.browsing == Some(Browsing::ForManuscript)) {
            Ok(entries) => {
                self.entries = entries;
                self.folder = folder;
                self.error = None;
            }
            Err(e) => self.error = Some(format!("Couldn't open {}: {e}", folder.display())),
        }
    }

    fn browser(&mut self, ui: &mut egui::Ui, browsing: Browsing) -> Option<PathBuf> {
        let mut chosen = None;
        let mut next = None;
        let mut import_from = None;

        ui.strong(match browsing {
            Browsing::ForStory => "Pick a story folder",
            Browsing::ForManuscript => "Pick a .txt or .md file, or a Scrivener project, to import",
        });
        ui.horizontal(|ui| {
            if ui.button("Back").clicked() {
                self.browsing = None;
                self.error = None;
            }
            if let Some(parent) = self.folder.parent() {
                if ui.button("Up a folder").clicked() {
                    next = Some(parent.to_path_buf());
                }
            }
            ui.weak(self.folder.display().to_string());
        });
        ui.separator();

        egui::ScrollArea::vertical()
            .id_salt(&self.folder)
            .auto_shrink(false)
            .show(ui, |ui| {
                if self.entries.is_empty() {
                    ui.label("Nothing to pick here.");
                }
                for entry in &self.entries {
                    let label = match entry.kind {
                        Kind::Story => format!("{}  (story)", entry.name),
                        Kind::Folder => format!("{}/", entry.name),
                        Kind::Scrivener => format!("{}  (Scrivener)", entry.name),
                        Kind::Manuscript => entry.name.clone(),
                    };
                    if ui.selectable_label(false, label).clicked() {
                        match entry.kind {
                            Kind::Story if browsing == Browsing::ForStory => {
                                chosen = Some(entry.path.clone());
                            }
                            Kind::Story | Kind::Folder => next = Some(entry.path.clone()),
                            Kind::Scrivener | Kind::Manuscript => {
                                import_from = Some(entry.path.clone());
                            }
                        }
                    }
                }
            });

        if let Some(folder) = next {
            self.go_to(folder);
        }
        if let Some(file) = import_from {
            match import(&file, &self.documents) {
                Ok(story) => chosen = Some(story),
                Err(e) => self.error = Some(e),
            }
        }
        chosen
    }
}

fn is_story(folder: &Path) -> bool {
    folder.join("project.toml").is_file()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// Stories first, then folders, then (if wanted) manuscripts. Hidden files are skipped.
fn list(folder: &Path, manuscripts: bool) -> std::io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let name = file_name(&path);
        if name.starts_with('.') {
            continue;
        }
        let scrivener = path.extension().is_some_and(|e| e == "scriv");
        let kind = if path.is_dir() {
            if manuscripts && scrivener {
                Kind::Scrivener
            } else if is_story(&path) {
                Kind::Story
            } else {
                Kind::Folder
            }
        } else if manuscripts
            && path.extension().is_some_and(|e| {
                ["txt", "md", "markdown"]
                    .iter()
                    .any(|x| e.eq_ignore_ascii_case(x))
            })
        {
            Kind::Manuscript
        } else {
            continue;
        };
        entries.push(Entry { path, name, kind });
    }
    entries.sort_by_key(|e| (e.kind, e.name.to_lowercase()));
    Ok(entries)
}

/// `documents/name`, or `name-2` and so on if that is taken.
fn free_folder(documents: &Path, name: &str) -> PathBuf {
    let mut folder = documents.join(name);
    let mut n = 1;
    while folder.exists() {
        n += 1;
        folder = documents.join(format!("{name}-{n}"));
    }
    folder
}

fn create(manuscript: &Manuscript, title: &str, documents: &Path) -> Result<PathBuf, String> {
    let folder = free_folder(documents, &slug(title));
    write_project(manuscript, title, &folder)
        .map_err(|e| format!("Couldn't create {}: {e}", folder.display()))?;
    Ok(folder)
}

fn new_story(title: &str, template: Template, documents: &Path) -> Result<PathBuf, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("Type a title first.".into());
    }
    let folder = free_folder(documents, &slug(title));
    chekhov_core::new_story(&folder, title, template)
        .map_err(|e| format!("Couldn't create {}: {e}", folder.display()))?;
    Ok(folder)
}

/// A fresh copy of a sample story.
fn sample(documents: &Path, which: Sample) -> Result<PathBuf, String> {
    let folder = free_folder(documents, which.folder());
    write_sample(&folder, which).map_err(|e| format!("Couldn't make the sample story: {e}"))?;
    Ok(folder)
}

fn import(file: &Path, documents: &Path) -> Result<PathBuf, String> {
    if file.is_dir() {
        let name = file.file_stem().and_then(|s| s.to_str()).unwrap_or("story");
        let folder = free_folder(documents, &slug(name));
        import_scrivener(file, &folder)
            .map_err(|e| format!("Couldn't import that project: {e}"))?;
        return Ok(folder);
    }
    let source = fs::read_to_string(file).map_err(|e| {
        if e.kind() == std::io::ErrorKind::InvalidData {
            "That isn't a plain text file. Save it as UTF-8 text first.".to_string()
        } else {
            format!("Couldn't read that file: {e}")
        }
    })?;
    let manuscript = split(&source);
    if manuscript.scenes.is_empty() {
        return Err("There's no text in that file.".into());
    }
    let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("story");
    let title = manuscript.title.clone().unwrap_or_else(|| stem.to_string());
    create(&manuscript, &title, documents)
}

/// Recent stories that still exist, newest first.
fn read_recent(file: &Path) -> Vec<PathBuf> {
    fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .map(PathBuf::from)
        .filter(|p| is_story(p))
        .take(RECENT_KEPT)
        .collect()
}

fn write_recent(file: &Path, recent: &[PathBuf]) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let text: String = recent
        .iter()
        .map(|p| format!("{}\n", p.display()))
        .collect();
    fs::write(file, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chekhov_core::Project;

    fn scratch(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("chekhov-start-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn new_stories_never_reuse_a_folder() {
        let docs = scratch("new");
        let first = new_story("My Book", Template::Novel, &docs).unwrap();
        let second = new_story("My Book", Template::Novel, &docs).unwrap();
        assert_eq!(first, docs.join("my-book"));
        assert_eq!(second, docs.join("my-book-2"));
        assert_eq!(Project::load(&first).unwrap().title, "My Book");
        assert!(new_story("  ", Template::Novel, &docs).is_err());
        fs::remove_dir_all(docs).unwrap();
    }

    #[test]
    fn importing_makes_a_story_and_lists_it() {
        let docs = scratch("import");
        let file = docs.join("draft.txt");
        fs::write(&file, "Chapter 1\n\nA.\n").unwrap();
        fs::write(docs.join("photo.png"), "x").unwrap();
        fs::create_dir(docs.join("other")).unwrap();

        let story = import(&file, &docs).unwrap();
        assert_eq!(Project::load(&story).unwrap().scenes.len(), 1);

        let kinds: Vec<(String, Kind)> = list(&docs, true)
            .unwrap()
            .into_iter()
            .map(|e| (e.name, e.kind))
            .collect();
        assert_eq!(
            kinds,
            [
                ("draft".to_string(), Kind::Story),
                ("other".to_string(), Kind::Folder),
                ("draft.txt".to_string(), Kind::Manuscript),
            ]
        );
        assert_eq!(list(&docs, false).unwrap().len(), 2);
        fs::remove_dir_all(docs).unwrap();
    }

    #[test]
    fn recent_stories_that_are_gone_are_dropped() {
        let docs = scratch("recent");
        let story = new_story("Kept", Template::Novel, &docs).unwrap();
        let file = docs.join("config/recent.txt");
        write_recent(&file, &[docs.join("gone"), story.clone()]).unwrap();
        assert_eq!(read_recent(&file), [story]);
        fs::remove_dir_all(docs).unwrap();
    }
}
