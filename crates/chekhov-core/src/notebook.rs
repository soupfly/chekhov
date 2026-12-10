//! Ideas, saved filters, search, links between pages, and the revision list.

use std::fs;
use std::io;
use std::path::Path;

use crate::load::same_name;
use crate::save::replace;
use crate::{slug, Finding, Project};

/// The four kinds of page in a story.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Folder {
    Scenes,
    Characters,
    Places,
    Items,
}

impl Folder {
    pub const ALL: [Folder; 4] = [
        Folder::Scenes,
        Folder::Characters,
        Folder::Places,
        Folder::Items,
    ];

    /// The directory its files live in.
    pub fn dir(self) -> &'static str {
        match self {
            Folder::Scenes => "scenes",
            Folder::Characters => "characters",
            Folder::Places => "places",
            Folder::Items => "items",
        }
    }
}

/// A pointer to one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub folder: Folder,
    pub id: String,
    pub name: String,
}

impl Project {
    /// Every page, scenes first.
    pub fn pages(&self) -> Vec<Page> {
        let page = |folder, id: &str, name: &str| Page {
            folder,
            id: id.to_string(),
            name: name.to_string(),
        };
        let mut all: Vec<Page> = self
            .scenes
            .iter()
            .map(|s| page(Folder::Scenes, &s.id, &s.title))
            .collect();
        all.extend(
            self.characters
                .iter()
                .map(|c| page(Folder::Characters, &c.id, &c.name)),
        );
        all.extend(
            self.places
                .iter()
                .map(|p| page(Folder::Places, &p.id, &p.name)),
        );
        all.extend(
            self.items
                .iter()
                .map(|i| page(Folder::Items, &i.id, &i.name)),
        );
        all
    }

    fn aliases(&self, page: &Page) -> &[String] {
        let found = match page.folder {
            Folder::Scenes => None,
            Folder::Characters => self
                .characters
                .iter()
                .find(|c| c.id == page.id)
                .map(|c| &c.aliases),
            Folder::Places => self
                .places
                .iter()
                .find(|p| p.id == page.id)
                .map(|p| &p.aliases),
            Folder::Items => self
                .items
                .iter()
                .find(|i| i.id == page.id)
                .map(|i| &i.aliases),
        };
        found.map_or(&[], Vec::as_slice)
    }

    /// The page a `[[link]]` points at, by name, alias or file name.
    pub fn resolve_link(&self, target: &str) -> Option<Page> {
        let pages = self.pages();
        let by_name = pages.iter().find(|p| same_name(&p.name, target));
        let by_alias = || {
            pages
                .iter()
                .find(|p| self.aliases(p).iter().any(|a| same_name(a, target)))
        };
        let by_id = || pages.iter().find(|p| same_name(&p.id, target));
        by_name.or_else(by_alias).or_else(by_id).cloned()
    }

    fn links_of(&self, page: &Page) -> &[String] {
        let id = &page.id;
        let found = match page.folder {
            Folder::Scenes => self.scenes.iter().find(|s| &s.id == id).map(|s| &s.links),
            Folder::Characters => self
                .characters
                .iter()
                .find(|c| &c.id == id)
                .map(|c| &c.links),
            Folder::Places => self.places.iter().find(|p| &p.id == id).map(|p| &p.links),
            Folder::Items => self.items.iter().find(|i| &i.id == id).map(|i| &i.links),
        };
        found.map_or(&[], Vec::as_slice)
    }

    /// The pages this page links to.
    pub fn links_from(&self, page: &Page) -> Vec<Page> {
        let mut found: Vec<Page> = Vec::new();
        for target in self.links_of(page) {
            if let Some(to) = self.resolve_link(target) {
                if &to != page && !found.contains(&to) {
                    found.push(to);
                }
            }
        }
        found
    }

    /// The pages that link to this page.
    pub fn backlinks(&self, page: &Page) -> Vec<Page> {
        self.pages()
            .into_iter()
            .filter(|from| self.links_from(from).contains(page))
            .collect()
    }
}

/// One matching line.
#[derive(Debug, Clone)]
pub struct Hit {
    pub page: Page,
    pub line: String,
}

/// Looks through every page and the ideas, ignoring case. Reads one file at a
/// time, and stops at `limit` matches.
pub fn search(project: &Project, query: &str, limit: usize) -> Vec<Hit> {
    let query = query.trim().to_lowercase();
    let mut hits = Vec::new();
    if query.is_empty() {
        return hits;
    }
    for page in project.pages() {
        let path = project
            .root
            .join(page.folder.dir())
            .join(format!("{}.md", page.id));
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };
        for line in text.lines() {
            if hits.len() >= limit {
                return hits;
            }
            if line.to_lowercase().contains(&query) {
                hits.push(Hit {
                    page: page.clone(),
                    line: line.trim().chars().take(120).collect(),
                });
            }
        }
    }
    hits
}

fn read_or_empty(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
    }
}

const IDEAS: &str = "ideas.md";

/// The idea parking lot: each `- ` line of `ideas.md`.
pub fn ideas(project: &Path) -> Vec<String> {
    read_or_empty(&project.join(IDEAS))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.strip_prefix("- "))
        .map(str::to_string)
        .collect()
}

pub fn add_idea(project: &Path, idea: &str) -> io::Result<()> {
    let idea = idea.split_whitespace().collect::<Vec<_>>().join(" ");
    if idea.is_empty() {
        return Ok(());
    }
    let mut text = read_or_empty(&project.join(IDEAS))?;
    if text.is_empty() {
        text.push_str("# Ideas\n\n");
    } else if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("- {idea}\n"));
    replace(&project.join(IDEAS), &text)
}

/// Removes the first idea that reads exactly like this.
pub fn remove_idea(project: &Path, idea: &str) -> io::Result<()> {
    let text = read_or_empty(&project.join(IDEAS))?;
    let mut removed = false;
    let kept: String = text
        .lines()
        .filter(|line| {
            let this = !removed && line.strip_prefix("- ") == Some(idea);
            removed |= this;
            !this
        })
        .map(|line| format!("{line}\n"))
        .collect();
    replace(&project.join(IDEAS), &kept)
}

const FILTERS: &str = "filters.txt";

/// Filters the writer has saved, as `(name, filter)`.
pub fn saved_filters(project: &Path) -> Vec<(String, String)> {
    read_or_empty(&project.join(FILTERS))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(n, f)| (n.trim().to_string(), f.trim().to_string()))
        .collect()
}

/// Saves a filter under a name; an empty filter removes the name.
pub fn save_filter(project: &Path, name: &str, filter: &str) -> io::Result<()> {
    let name = name.replace(['=', '\n'], " ");
    let name = name.trim();
    if name.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "give the filter a name",
        ));
    }
    let mut all = saved_filters(project);
    all.retain(|(n, _)| n != name);
    if !filter.trim().is_empty() {
        all.push((name.to_string(), filter.trim().replace('\n', " ")));
    }
    let text: String = all.iter().map(|(n, f)| format!("{n} = {f}\n")).collect();
    replace(&project.join(FILTERS), &text)
}

const FEEDBACK: &str = "feedback.md";

/// Something left to do before the story is finished.
#[derive(Debug, Clone)]
pub struct Task {
    pub scene: Option<usize>,
    /// "Finding", "Note to self" or "Reader comment".
    pub source: &'static str,
    pub text: String,
}

/// Open findings, notes to self in the scenes, and comments from readers.
pub fn revision_list(project: &Project, findings: &[Finding]) -> Vec<Task> {
    let mut tasks: Vec<Task> = findings
        .iter()
        .filter(|f| !project.dismissed.contains(&f.id))
        .map(|f| Task {
            scene: Some(f.scene),
            source: "Finding",
            text: format!("{}: {}", f.kind.label(), f.message),
        })
        .collect();
    for (i, scene) in project.scenes.iter().enumerate() {
        tasks.extend(scene.notes.iter().map(|note| Task {
            scene: Some(i),
            source: "Note to self",
            text: note.clone(),
        }));
    }
    let feedback = read_or_empty(&project.root.join(FEEDBACK)).unwrap_or_default();
    for line in feedback.lines().filter_map(|l| l.strip_prefix("- ")) {
        // `- [scene-id] comment`
        let (scene, text) = match line.strip_prefix('[').and_then(|l| l.split_once("] ")) {
            Some((id, text)) => (project.scenes.iter().position(|s| s.id == id), text),
            None => (None, line),
        };
        tasks.push(Task {
            scene,
            source: "Reader comment",
            text: text.to_string(),
        });
    }
    tasks.sort_by_key(|t| t.scene.unwrap_or(usize::MAX));
    tasks
}

/// Adds the comments file a reader sent back from a shared page. Returns how
/// many comments it held.
pub fn import_comments(project: &Path, comments: &str) -> io::Result<usize> {
    let new: Vec<&str> = comments.lines().filter(|l| l.starts_with("- ")).collect();
    if new.is_empty() {
        return Ok(0);
    }
    let mut text = read_or_empty(&project.join(FEEDBACK))?;
    if text.is_empty() {
        text.push_str("# Comments from readers\n\n");
    } else if !text.ends_with('\n') {
        text.push('\n');
    }
    for line in &new {
        text.push_str(line);
        text.push('\n');
    }
    replace(&project.join(FEEDBACK), &text)?;
    Ok(new.len())
}

/// Creates `items/<id>.md` and returns the id. Never replaces a file.
pub fn add_item(project: &Path, name: &str) -> io::Result<String> {
    let name = crate::character::checked_name(name)?;
    let existing = Project::load(project).map_err(io::Error::other)?;
    if existing.items.iter().any(|i| same_name(&i.name, name)) {
        return Err(crate::character::invalid(
            "there's already an item with that name",
        ));
    }
    crate::character::create(
        &project.join("items"),
        name,
        "item",
        &format!("---\nname: \"{name}\"\n---\n\n"),
    )
}

/// Sets `key = value` in `project.toml`; an empty value removes the line.
pub fn set_setting(project: &Path, key: &str, value: &str) -> io::Result<()> {
    let path = project.join("project.toml");
    let text = fs::read_to_string(&path)?;
    let value = value.replace(['\n', '"'], " ");
    let value = value.trim();
    let line = match value {
        "" => None,
        "true" | "false" => Some(format!("{key} = {value}")),
        _ => Some(format!("{key} = \"{value}\"")),
    };
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    // Only look above the first [section].
    let end = lines
        .iter()
        .position(|l| l.trim_start().starts_with('['))
        .unwrap_or(lines.len());
    let found = lines[..end]
        .iter()
        .position(|l| l.split_once('=').is_some_and(|(k, _)| k.trim() == key));
    match (found, line) {
        (Some(at), Some(line)) => lines[at] = line,
        (Some(at), None) => {
            lines.remove(at);
        }
        (None, Some(line)) => lines.insert(end, line),
        (None, None) => {}
    }
    let new: String = lines.iter().map(|l| format!("{l}\n")).collect();
    replace(&path, &new)
}

/// Copies a character, place or item into the series folder so other books can
/// use it. The story's own copy is moved to the trash.
pub fn share_with_series(project: &Project, page: &Page, series: &Path) -> io::Result<()> {
    if page.folder == Folder::Scenes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "scenes belong to one book",
        ));
    }
    let name = format!("{}.md", slug(&page.id));
    let from = project.root.join(page.folder.dir()).join(&name);
    let folder = series.join(page.folder.dir());
    fs::create_dir_all(&folder)?;
    let text = fs::read_to_string(&from)?;
    // Never replace what another book already put there.
    let mut file = fs::File::create_new(folder.join(&name))?;
    io::Write::write_all(&mut file, text.as_bytes())?;
    file.sync_all()?;
    let trash = project.root.join(".chekhov").join("trash");
    fs::create_dir_all(&trash)?;
    fs::rename(from, trash.join(format!("shared-{name}")))
}
