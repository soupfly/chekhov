//! Reading a project folder. Nothing here ever writes to it.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::header::{self, unquote, Header};
use crate::{
    dismiss, names, order, place, text, time, Calendar, Character, Item, Place, Problem, Scene,
    Tag, Verb,
};

/// The newest project format this version understands.
const FORMAT_VERSION: u32 = 1;

/// The choices in `project.toml`.
#[derive(Debug, Clone, Default)]
pub struct Settings {
    pub calendar: Calendar,
    /// Look for misspelled names and characters missing from `present`.
    pub pattern_checks: bool,
    /// Scenes lead to one another by `choices:`.
    pub interactive: bool,
    /// A folder of pages shared with other books.
    pub series: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct Project {
    pub title: String,
    pub root: PathBuf,
    pub settings: Settings,
    /// In reading order: as listed in `order.txt`, otherwise by file name.
    pub scenes: Vec<Scene>,
    pub characters: Vec<Character>,
    pub places: Vec<Place>,
    pub items: Vec<Item>,
    pub problems: Vec<Problem>,
    /// Ids of findings the writer has dismissed.
    pub dismissed: HashSet<String>,
    /// Why, for those where the writer said.
    pub reasons: HashMap<String, String>,
}

#[derive(Debug)]
pub struct LoadError {
    pub path: PathBuf,
    pub message: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.message)
    }
}

impl std::error::Error for LoadError {}

fn error(path: &Path, message: impl ToString) -> LoadError {
    LoadError {
        path: path.to_path_buf(),
        message: message.to_string(),
    }
}

/// A file about a character, place or item, before it's known which.
struct Sheet {
    id: String,
    name: String,
    header: Header,
    links: Vec<String>,
    shared: Option<PathBuf>,
}

/// Every file in `folder` of this story, then any in the series that this story
/// doesn't have its own version of.
fn sheets(root: &Path, series: Option<&Path>, folder: &str) -> Result<Vec<Sheet>, LoadError> {
    let mut sheets: Vec<Sheet> = Vec::new();
    for (base, shared) in [(Some(root), false), (series, true)] {
        let Some(base) = base else { continue };
        for (id, path) in markdown_files(&base.join(folder))? {
            if sheets.iter().any(|s| s.id == id) {
                continue;
            }
            let text = read(&path)?;
            let (header, body) = header::split(&text).map_err(|m| error(&path, m))?;
            sheets.push(Sheet {
                name: header.text("name").unwrap_or_else(|| id.clone()),
                links: text::links(body),
                shared: shared.then(|| base.to_path_buf()),
                id,
                header,
            });
        }
    }
    sheets.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(sheets)
}

impl Project {
    pub fn load(root: &Path) -> Result<Project, LoadError> {
        let manifest = root.join("project.toml");
        if !manifest.is_file() {
            return Err(error(root, "not a Chekhov project (no project.toml)"));
        }
        let text = read(&manifest)?;
        let title = toml_value(&text, "title").unwrap_or_else(|| "Untitled".into());
        if let Some(version) = toml_value(&text, "format_version") {
            match version.parse::<u32>() {
                Ok(v) if v <= FORMAT_VERSION => {}
                _ => {
                    return Err(error(
                        &manifest,
                        format!("format_version {version} is not supported; update Chekhov"),
                    ))
                }
            }
        }

        let mut problems = Vec::new();
        let mut complain = |file: &str, message: String| {
            problems.push(Problem {
                file: file.to_string(),
                message,
            })
        };

        let calendar = match toml_value(&text, "months") {
            Some(months) => Calendar::parse(&months).unwrap_or_else(|| {
                complain(
                    "project.toml",
                    "can't read the months; use \"Name:30, Name:31\"".into(),
                );
                Calendar::default()
            }),
            None => Calendar::default(),
        };
        let flag = |key| toml_value(&text, key).is_some_and(|v| v == "true");
        // A branch lives inside `.chekhov`, so paths count from the real story.
        let home = root
            .ancestors()
            .find(|a| a.file_name().is_some_and(|n| n == ".chekhov"))
            .and_then(Path::parent)
            .unwrap_or(root);
        // A folder of characters, places and items shared between books.
        let series = toml_value(&text, "series").map(|path| home.join(path));
        let settings = Settings {
            series: series.clone(),
            calendar,
            pattern_checks: flag("pattern_checks"),
            interactive: flag("interactive"),
        };
        if let Some(series) = series.as_deref().filter(|s| !s.is_dir()) {
            complain(
                "project.toml",
                format!("can't find the series folder {}", series.display()),
            );
        }
        let series = series.as_deref();

        let mut characters = Vec::new();
        for sheet in sheets(root, series, "characters")? {
            let h = &sheet.header;
            let mut date = |key: &str| {
                let written = h.text(key)?;
                let day = time::absolute(&written, &settings.calendar);
                if day.is_none() {
                    complain(
                        &format!("characters/{}.md", sheet.id),
                        format!("can't work out the date \"{written}\""),
                    );
                }
                day
            };
            let born = date("born");
            let died = date("died");
            characters.push(Character {
                knows: h.list("knows"),
                born,
                died,
                traits: h.map("traits"),
                relationships: h.map("relationships"),
                aliases: h.list("aliases"),
                labels: h.list("labels"),
                fields: h.fields(),
                links: sheet.links,
                shared: sheet.shared,
                name: sheet.name,
                id: sheet.id,
            });
        }

        let mut places = Vec::new();
        for sheet in sheets(root, series, "places")? {
            let mut travel = Vec::new();
            for (to, how_long) in sheet.header.map("travel") {
                match time::duration(&how_long) {
                    Some(days) => travel.push((to, days)),
                    None => complain(
                        &format!("places/{}.md", sheet.id),
                        format!("can't read the travel time \"{how_long}\""),
                    ),
                }
            }
            places.push(Place {
                travel,
                aliases: sheet.header.list("aliases"),
                labels: sheet.header.list("labels"),
                fields: sheet.header.fields(),
                links: sheet.links,
                shared: sheet.shared,
                name: sheet.name,
                id: sheet.id,
            });
        }
        // A writer may refer to a place by its name; the checks use its id.
        let known = places.clone();
        let id_of = |text: String| place::find(&known, &text).map_or(text, |p| p.id.clone());
        for p in &mut places {
            for (to, _) in &mut p.travel {
                *to = id_of(std::mem::take(to));
            }
        }

        let items = sheets(root, series, "items")?
            .into_iter()
            .map(|sheet| Item {
                aliases: sheet.header.list("aliases"),
                labels: sheet.header.list("labels"),
                fields: sheet.header.fields(),
                links: sheet.links,
                shared: sheet.shared,
                name: sheet.name,
                id: sheet.id,
            })
            .collect();

        let mut scenes = Vec::new();
        let mut files = markdown_files(&root.join("scenes"))?;
        let listed = order::read(root).map_err(|e| error(&root.join("order.txt"), e))?;
        let position: HashMap<&str, usize> = listed
            .iter()
            .enumerate()
            .map(|(i, id)| (id.as_str(), i))
            .collect();
        // Stable, so unlisted scenes stay in file-name order at the end.
        files.sort_by_key(|(id, _)| position.get(id.as_str()).copied().unwrap_or(usize::MAX));
        for (id, path) in files {
            let text = read(&path)?;
            let (header, body) = header::split(&text).map_err(|m| error(&path, m))?;

            let mut tags = Vec::new();
            let first_body_line = text.lines().count() - body.lines().count() + 1;
            for (n, line) in body.lines().enumerate() {
                let line = line.trim();
                if !line.starts_with('@') {
                    continue;
                }
                match parse_tag(line) {
                    Some(tag) => tags.push(tag),
                    None => complain(
                        &format!("scenes/{id}.md"),
                        format!(
                            "line {}: can't read the tag \"{line}\"",
                            first_body_line + n
                        ),
                    ),
                }
            }

            let pov = header.text("pov");
            let mut present = header.list("present");
            if let Some(pov) = &pov {
                if !present.iter().any(|p| same_name(p, pov)) {
                    present.push(pov.clone());
                }
            }

            scenes.push(Scene {
                title: header.text("title").unwrap_or_else(|| id.clone()),
                chapter: header.text("chapter"),
                place: header.text("place").map(id_of),
                pov,
                present,
                by_alias: Vec::new(),
                day: 0,
                dated: false,
                minute: None,
                tags,
                fields: header.fields(),
                threads: header.list("threads"),
                labels: header.list("labels"),
                choices: header.list("choices"),
                words: text::word_count(body),
                links: text::links(body),
                notes: text::notes(body),
                proper_words: if settings.pattern_checks {
                    text::proper_words(body)
                } else {
                    Vec::new()
                },
                id,
            });
        }

        for folder in ["scenes", "characters", "places", "items"] {
            for (id, _) in markdown_files(&root.join(folder))? {
                if is_conflict_copy(&id) {
                    problems.push(Problem {
                        file: format!("{folder}/{id}.md"),
                        message: "looks like a copy made by a syncing tool; compare it with \
                                  the original, then delete one"
                            .to_string(),
                    });
                }
            }
        }
        time::resolve(&mut scenes, &settings.calendar, &mut problems);
        names::settle(&mut characters, &mut scenes);
        let reasons = dismiss::read(root).map_err(|e| error(&root.join("dismissed.txt"), e))?;

        Ok(Project {
            title,
            root: root.to_path_buf(),
            settings,
            scenes,
            characters,
            places,
            items,
            problems,
            dismissed: reasons.keys().cloned().collect(),
            reasons: reasons.into_iter().filter(|(_, r)| !r.is_empty()).collect(),
        })
    }
}

pub(crate) fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn read(path: &Path) -> Result<String, LoadError> {
    fs::read_to_string(path).map_err(|e| error(path, e))
}

/// Names that Syncthing, Dropbox and others give a second version of a file.
fn is_conflict_copy(name: &str) -> bool {
    let name = name.to_lowercase();
    name.contains(".sync-conflict-") || name.contains("conflicted copy")
}

/// `(id, path)` for each `.md` file in `dir`, sorted. A missing folder is empty.
pub(crate) fn markdown_files(dir: &Path) -> Result<Vec<(String, PathBuf)>, LoadError> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| error(dir, e))? {
        let path = entry.map_err(|e| error(dir, e))?.path();
        if path.extension().is_some_and(|e| e == "md") {
            if let Some(id) = path.file_stem().and_then(|s| s.to_str()) {
                files.push((id.to_string(), path.clone()));
            }
        }
    }
    files.sort();
    Ok(files)
}

/// A top-level `key = value` from `project.toml`.
pub(crate) fn toml_value(text: &str, key: &str) -> Option<String> {
    text.lines()
        .take_while(|line| !line.trim_start().starts_with('['))
        .filter_map(|line| line.split_once('='))
        .find(|(k, _)| k.trim() == key)
        .map(|(_, v)| unquote(v))
}

/// `@Who verb [[target]]`, `@[[Long Name]] verb [[target]]`, or `@plants [[x]]`.
pub(crate) fn parse_tag(line: &str) -> Option<Tag> {
    let rest = line.strip_prefix('@')?;
    let (first, rest) = match rest.strip_prefix("[[") {
        Some(bracketed) => {
            let (name, rest) = bracketed.split_once("]]")?;
            (name, rest)
        }
        None => rest.split_once(char::is_whitespace)?,
    };
    let rest = rest.trim();

    let find = |word: &str| Verb::ALL.into_iter().find(|v| v.word() == word);
    let (who, verb, target) = match find(first).filter(|v| !v.needs_who()) {
        Some(verb) => (None, verb, rest),
        None => {
            let (word, target) = rest.split_once(char::is_whitespace)?;
            let verb = find(word).filter(|v| v.needs_who())?;
            (Some(first.trim().to_string()), verb, target.trim())
        }
    };

    let target = target.strip_prefix("[[")?.strip_suffix("]]")?.trim();
    if target.is_empty() || target.contains(['[', ']']) {
        return None;
    }
    Some(Tag {
        who,
        verb,
        target: target.to_string(),
        alias: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tags() {
        let tag = parse_tag("@[[Old Tom]] learns [[sisters]]").unwrap();
        assert_eq!(tag.who.as_deref(), Some("Old Tom"));
        assert_eq!(tag.verb, Verb::Learns);
        assert_eq!(tag.target, "sisters");

        let tag = parse_tag("@plants [[silver-whistle]]").unwrap();
        assert_eq!(tag.who, None);
        assert_eq!(tag.verb, Verb::Plants);

        let tag = parse_tag("@Mara has [[eyes: green]]").unwrap();
        assert_eq!(tag.verb, Verb::Has);
    }

    #[test]
    fn rejects_bad_tags() {
        for line in [
            "@Jonah knowz [[key]]",
            "@Jonah learns key",
            "@Jonah learns [[]]",
            "@Old Tom learns [[key]]",
            "@plants",
            "@Jonah plants [[key]]",
            "@Jonah learns [[a]] [[b]]",
        ] {
            assert!(parse_tag(line).is_none(), "{line}");
        }
    }
}
