//! Reading a project folder. Nothing here ever writes to it.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{dismiss, order, time, Character, Place, Problem, Scene, Tag, Verb};

/// The newest project format this version understands.
const FORMAT_VERSION: u32 = 1;

#[derive(Debug)]
pub struct Project {
    pub title: String,
    /// In reading order: as listed in `order.txt`, otherwise by file name.
    pub scenes: Vec<Scene>,
    pub characters: Vec<Character>,
    pub places: Vec<Place>,
    pub problems: Vec<Problem>,
    /// Ids of findings the writer has dismissed.
    pub dismissed: HashSet<String>,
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

        let mut characters = Vec::new();
        for (id, path) in markdown_files(&root.join("characters"))? {
            let text = read(&path)?;
            let (header, _) = split_header(&text).map_err(|m| error(&path, m))?;
            characters.push(Character {
                name: header.text("name").unwrap_or_else(|| id.clone()),
                id,
                knows: header.list("knows"),
            });
        }

        let mut places = Vec::new();
        for (id, path) in markdown_files(&root.join("places"))? {
            let text = read(&path)?;
            let (header, _) = split_header(&text).map_err(|m| error(&path, m))?;
            let mut travel = Vec::new();
            for (to, how_long) in header.map("travel") {
                match time::duration(&how_long) {
                    Some(days) => travel.push((to, days)),
                    None => problems.push(Problem {
                        file: format!("places/{id}.md"),
                        message: format!("can't read the travel time \"{how_long}\""),
                    }),
                }
            }
            places.push(Place { id, travel });
        }

        let mut scenes = Vec::new();
        let mut whens = Vec::new();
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
            let (header, body) = split_header(&text).map_err(|m| error(&path, m))?;

            let mut tags = Vec::new();
            let first_body_line = text.lines().count() - body.lines().count() + 1;
            for (n, line) in body.lines().enumerate() {
                let line = line.trim();
                if !line.starts_with('@') {
                    continue;
                }
                match parse_tag(line) {
                    Some(tag) => tags.push(tag),
                    None => problems.push(Problem {
                        file: format!("scenes/{id}.md"),
                        message: format!(
                            "line {}: can't read the tag \"{line}\"",
                            first_body_line + n
                        ),
                    }),
                }
            }

            let mut present = header.list("present");
            if let Some(pov) = header.text("pov") {
                if !present.iter().any(|p| same_name(p, &pov)) {
                    present.push(pov);
                }
            }

            whens.push(header.text("when"));
            scenes.push(Scene {
                title: header.text("title").unwrap_or_else(|| id.clone()),
                chapter: header.text("chapter"),
                place: header.text("place"),
                present,
                day: 0,
                dated: false,
                tags,
                id,
            });
        }

        time::resolve(&mut scenes, &whens, &mut problems);
        let dismissed = dismiss::read(root).map_err(|e| error(&root.join("dismissed.txt"), e))?;

        Ok(Project {
            title,
            scenes,
            characters,
            places,
            problems,
            dismissed,
        })
    }
}

pub(crate) fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn read(path: &Path) -> Result<String, LoadError> {
    fs::read_to_string(path).map_err(|e| error(path, e))
}

/// `(id, path)` for each `.md` file in `dir`, sorted. A missing folder is empty.
fn markdown_files(dir: &Path) -> Result<Vec<(String, PathBuf)>, LoadError> {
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
fn toml_value(text: &str, key: &str) -> Option<String> {
    text.lines()
        .take_while(|line| !line.trim_start().starts_with('['))
        .filter_map(|line| line.split_once('='))
        .find(|(k, _)| k.trim() == key)
        .map(|(_, v)| unquote(v))
}

fn unquote(value: &str) -> String {
    let v = value.trim();
    for quote in ['"', '\''] {
        if let Some(inner) = v.strip_prefix(quote).and_then(|v| v.strip_suffix(quote)) {
            return inner.to_string();
        }
    }
    v.to_string()
}

/// The small part of YAML that Chekhov headers use: `key: value`,
/// `key: [a, b]`, and indented `- item` or `name: value` lines under a key.
#[derive(Default)]
struct Header {
    values: HashMap<String, String>,
    nested: HashMap<String, Vec<String>>,
}

impl Header {
    fn text(&self, key: &str) -> Option<String> {
        self.values
            .get(key)
            .map(|v| unquote(v))
            .filter(|v| !v.is_empty())
    }

    fn list(&self, key: &str) -> Vec<String> {
        if let Some(value) = self.text(key) {
            value
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .map(unquote)
                .filter(|v| !v.is_empty())
                .collect()
        } else {
            self.nested
                .get(key)
                .into_iter()
                .flatten()
                .filter_map(|line| line.strip_prefix("- "))
                .map(unquote)
                .collect()
        }
    }

    fn map(&self, key: &str) -> Vec<(String, String)> {
        self.nested
            .get(key)
            .into_iter()
            .flatten()
            .filter_map(|line| line.split_once(':'))
            .map(|(k, v)| (unquote(k), unquote(v)))
            .collect()
    }
}

/// Splits a file into its `---` header and the text after it.
fn split_header(text: &str) -> Result<(Header, &str), String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut header = Header::default();
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return Ok((header, text));
    };
    if first.trim_end() != "---" {
        return Ok((header, text));
    }

    let mut used = first.len();
    let mut key = String::new();
    for line in lines {
        used += line.len();
        let line = line.trim_end();
        if line == "---" {
            return Ok((header, &text[used..]));
        }
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if line.starts_with([' ', '\t']) || line.starts_with("- ") {
            header
                .nested
                .entry(key.clone())
                .or_default()
                .push(line.trim().to_string());
        } else if let Some((k, v)) = line.split_once(':') {
            key = k.trim().to_string();
            header.values.insert(key.clone(), v.trim().to_string());
        } else {
            return Err(format!("can't read the header line \"{line}\""));
        }
    }
    Err("the header starts with --- but never ends".into())
}

/// `@Who verb [[target]]`, `@[[Long Name]] verb [[target]]`, or `@plants [[x]]`.
fn parse_tag(line: &str) -> Option<Tag> {
    let rest = line.strip_prefix('@')?;
    let (first, rest) = match rest.strip_prefix("[[") {
        Some(bracketed) => {
            let (name, rest) = bracketed.split_once("]]")?;
            (name, rest)
        }
        None => rest.split_once(char::is_whitespace)?,
    };
    let rest = rest.trim();

    let setup_verb = match first {
        "plants" => Some(Verb::Plants),
        "pays-off" => Some(Verb::PaysOff),
        _ => None,
    };
    let (who, verb, target) = match setup_verb {
        Some(verb) => (None, verb, rest),
        None => {
            let (word, target) = rest.split_once(char::is_whitespace)?;
            let verb = match word {
                "learns" => Verb::Learns,
                "suspects" => Verb::Suspects,
                "wrongly-believes" => Verb::WronglyBelieves,
                "lies-about" => Verb::LiesAbout,
                "acts-on" => Verb::ActsOn,
                _ => return None,
            };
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
    }

    #[test]
    fn rejects_bad_tags() {
        for line in [
            "@Jonah knowz [[key]]",
            "@Jonah learns key",
            "@Jonah learns [[]]",
            "@Old Tom learns [[key]]",
            "@plants",
            "@Jonah learns [[a]] [[b]]",
        ] {
            assert!(parse_tag(line).is_none(), "{line}");
        }
    }

    #[test]
    fn reads_headers() {
        let text = "---\ntitle: \"A: b\"\nknows:\n  - one\n  - two\ntravel:\n  harbor: 2 days\n---\nBody\n";
        let (header, body) = split_header(text).unwrap();
        assert_eq!(header.text("title").as_deref(), Some("A: b"));
        assert_eq!(header.list("knows"), ["one", "two"]);
        assert_eq!(header.map("travel"), [("harbor".into(), "2 days".into())]);
        assert_eq!(body, "Body\n");
    }

    #[test]
    fn unfinished_header_is_an_error() {
        assert!(split_header("---\ntitle: x\n").is_err());
    }
}
