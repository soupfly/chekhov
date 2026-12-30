//! Renaming a character or a fact everywhere it is recorded.
//!
//! Headers, tags and `[[links]]` change; the writer's prose never does. A
//! snapshot is taken first, every new file is worked out before any is written,
//! and each is written through the safe-save code.

use std::io;
use std::path::Path;

use crate::analysis::{facts, READER};
use crate::character::{checked_name, invalid};
use crate::load::same_name;
use crate::save::replace;
use crate::{set_value, take_snapshot, Folder, Project, TextFile, Verb};

/// What a rename did.
#[derive(Debug, Clone)]
pub struct Renamed {
    /// How many files changed, not counting `dismissed.txt`.
    pub files: usize,
    /// The snapshot holding the story as it was.
    pub snapshot: String,
}

/// Gives a character a new name. `old` may be their name or an alias; their
/// aliases, and the text written under them, stay as they are.
pub fn rename_character(root: &Path, old: &str, new: &str) -> io::Result<Renamed> {
    let project = Project::load(root).map_err(io::Error::other)?;
    let new = checked_name(new)?;
    if new.contains([':', '"']) {
        return Err(invalid("a name can't contain colons or quotes"));
    }
    let person = project
        .character(old)
        .ok_or_else(|| invalid("there's no character page with that name"))?;
    if person.shared.is_some() {
        return Err(invalid(
            "this character is shared with the series, so other books use the name too",
        ));
    }
    let taken = project.characters.iter().any(|c| {
        c.id != person.id
            && (same_name(&c.name, new) || c.aliases.iter().any(|a| same_name(a, new)))
    });
    if taken || same_name(new, READER) {
        return Err(invalid("that name is already taken"));
    }
    let old = person.name.clone();
    // A link may point at another page that happens to share the name.
    let links = project
        .resolve_link(&old)
        .is_some_and(|p| p.folder == Folder::Characters && p.id == person.id);
    if let Some(shared) = project
        .characters
        .iter()
        .find(|c| c.shared.is_some() && c.relationships.iter().any(|(to, _)| same_name(to, &old)))
    {
        return Err(shared_refers(&shared.name));
    }

    let id = person.id.clone();
    let change = |folder: Folder, page: &str, text: &str| {
        let mut text = header_names(text, &["pov", "present"], &old, new);
        text = header_keys(&text, "relationships", &old, new);
        if folder == Folder::Characters && page == id {
            text = set_value(&text, "name", new).map_err(invalid)?;
        }
        if folder == Folder::Scenes {
            text = tags(&text, |verb, who, target| {
                if who.as_deref().is_some_and(|w| same_name(w, &old)) {
                    *who = Some(new.to_string());
                }
                if verb == Verb::Feels {
                    if let Some((to, feeling)) = target.split_once(':') {
                        if same_name(to.trim(), &old) {
                            *target = format!("{new}: {}", feeling.trim());
                        }
                    }
                }
            });
        }
        if links {
            text = prose_links(&text, &old, new);
        }
        Ok(text)
    };
    let dismissed = |kind: &str, parts: &mut [String]| {
        // Where the person's name sits in each kind of finding id.
        let at = match kind {
            "leak" | "unborn" | "dead" | "trait" => 2,
            "journey" | "twice" => 3,
            _ => return,
        };
        if parts.get(at).is_some_and(|p| same_name(p, &old)) {
            parts[at] = new.to_lowercase();
        }
    };
    apply(
        root,
        &format!("Before renaming {old} to {new}"),
        change,
        dismissed,
    )
}

/// Gives a fact a new name. Renaming it to a fact that already exists makes
/// the two one.
pub fn rename_fact(root: &Path, old: &str, new: &str) -> io::Result<Renamed> {
    let project = Project::load(root).map_err(io::Error::other)?;
    let new = new.trim();
    if new.is_empty() {
        return Err(invalid("type a name first"));
    }
    if new.contains(['[', ']', ',', '"']) || new.chars().any(char::is_control) {
        return Err(invalid(
            "a fact's name can't contain brackets, commas or quotes",
        ));
    }
    let old = facts(&project)
        .into_iter()
        .find(|f| same_name(f, old.trim()))
        .ok_or_else(|| invalid("there's no fact with that name"))?;
    if let Some(shared) = project
        .characters
        .iter()
        .find(|c| c.shared.is_some() && c.knows.iter().any(|k| same_name(k, &old)))
    {
        return Err(shared_refers(&shared.name));
    }

    let change = |folder: Folder, _: &str, text: &str| {
        Ok(match folder {
            Folder::Characters => header_names(text, &["knows"], &old, new),
            Folder::Scenes => tags(text, |verb, _, target| {
                if verb.is_about_a_fact() && same_name(target, &old) {
                    *target = new.to_string();
                }
            }),
            _ => text.to_string(),
        })
    };
    let dismissed = |kind: &str, parts: &mut [String]| {
        if kind == "leak" && parts.get(3).is_some_and(|p| same_name(p, &old)) {
            parts[3] = new.to_string();
        }
    };
    apply(
        root,
        &format!("Before renaming {old} to {new}"),
        change,
        dismissed,
    )
}

fn shared_refers(who: &str) -> io::Error {
    invalid(&format!(
        "{who} is shared with the series and uses this name; change it there first"
    ))
}

fn apply(
    root: &Path,
    snapshot: &str,
    change: impl Fn(Folder, &str, &str) -> io::Result<String>,
    dismissed: impl Fn(&str, &mut [String]),
) -> io::Result<Renamed> {
    let mut edits = Vec::new();
    for folder in Folder::ALL {
        let files =
            crate::load::markdown_files(&root.join(folder.dir())).map_err(io::Error::other)?;
        for (id, _) in files {
            let (file, text) = TextFile::page(root, folder.dir(), &id)?;
            let new = change(folder, &id, &text)?;
            if new != text {
                edits.push((file, new));
            }
        }
    }
    let renamed = Renamed {
        files: edits.len(),
        snapshot: snapshot.to_string(),
    };
    take_snapshot(root, snapshot)?;
    let failed = |e: String| {
        io::Error::other(format!(
            "{e}. Some files may be renamed; restore the snapshot \"{snapshot}\" to undo"
        ))
    };
    for (mut file, text) in edits {
        file.save(&text).map_err(|e| failed(e.to_string()))?;
    }

    // Keep dismissed findings dismissed under their new ids.
    let path = root.join("dismissed.txt");
    let old = match std::fs::read_to_string(&path) {
        Ok(old) => old,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(renamed),
        Err(e) => return Err(failed(e.to_string())),
    };
    let mut new = String::new();
    for line in old.split_inclusive('\n') {
        let end = line.find(['\t', '\r', '\n']).unwrap_or(line.len());
        let (id, rest) = line.split_at(end);
        let mut parts: Vec<String> = id.splitn(4, ':').map(str::to_string).collect();
        if !line.starts_with('#') {
            let kind = parts[0].clone();
            dismissed(&kind, &mut parts);
        }
        new.push_str(&parts.join(":"));
        new.push_str(rest);
    }
    if new != old {
        replace(&path, &new).map_err(|e| failed(e.to_string()))?;
    }
    Ok(renamed)
}

/// The text of a file split into its header (with both fences) and the rest.
fn parts(text: &str) -> (&str, &str) {
    text.split_at(text.len() - crate::body(text).len())
}

/// `written` with the name inside swapped, keeping its spaces and quotes.
fn item(written: &str, old: &str, new: &str) -> String {
    let bare = written.trim().trim_matches(['"', '\'']);
    if !bare.is_empty() && same_name(bare, old) {
        written.replacen(bare, new, 1)
    } else {
        written.to_string()
    }
}

/// Swaps a name in header values such as `pov: Ann` or `present: [Ann, Bo]`,
/// or in `- Ann` lines under one of `keys`.
fn header_names(text: &str, keys: &[&str], old: &str, new: &str) -> String {
    let (header, body) = parts(text);
    let mut wanted = false;
    let mut out = String::new();
    for line in header.split_inclusive('\n') {
        let (content, end) = line.split_at(line.trim_end_matches(['\r', '\n']).len());
        let nested = content.starts_with([' ', '\t']) || content.starts_with("- ");
        let split = if nested {
            wanted
                .then(|| content.split_once("- "))
                .flatten()
                .map(|(indent, value)| (format!("{indent}- "), value))
        } else {
            let found = content.split_once(':');
            wanted = found.is_some_and(|(k, _)| keys.contains(&k.trim()));
            found
                .filter(|_| wanted)
                .map(|(key, value)| (format!("{key}:"), value))
        };
        match split {
            Some((start, value)) => {
                let trimmed = value.trim();
                let list = trimmed.starts_with('[') && trimmed.ends_with(']');
                let value = if list {
                    let (before, rest) = value.split_once('[').unwrap_or_default();
                    let (inside, after) = rest.rsplit_once(']').unwrap_or_default();
                    let items: Vec<String> = inside.split(',').map(|i| item(i, old, new)).collect();
                    format!("{before}[{}]{after}", items.join(","))
                } else {
                    let items: Vec<String> = value.split(',').map(|i| item(i, old, new)).collect();
                    items.join(",")
                };
                out.push_str(&start);
                out.push_str(&value);
                out.push_str(end);
            }
            None => out.push_str(line),
        }
    }
    out + body
}

/// Swaps a name used as a key in a nested map, such as under `relationships:`.
fn header_keys(text: &str, under: &str, old: &str, new: &str) -> String {
    let (header, body) = parts(text);
    let mut wanted = false;
    let mut out = String::new();
    for line in header.split_inclusive('\n') {
        if !line.starts_with([' ', '\t']) {
            wanted = line.split_once(':').is_some_and(|(k, _)| k.trim() == under);
        } else if wanted {
            if let Some((key, value)) = line.split_once(':') {
                out.push_str(&item(key, old, new));
                out.push(':');
                out.push_str(value);
                continue;
            }
        }
        out.push_str(line);
    }
    out + body
}

/// Lets `change` alter who and what each tag names. Lines it leaves alone, and
/// lines that aren't readable tags, stay exactly as written.
fn tags(text: &str, change: impl Fn(Verb, &mut Option<String>, &mut String)) -> String {
    let (header, body) = parts(text);
    let mut out = header.to_string();
    for line in body.split_inclusive('\n') {
        let written = line.trim();
        let Some(tag) = written
            .starts_with('@')
            .then(|| crate::load::parse_tag(written))
            .flatten()
        else {
            out.push_str(line);
            continue;
        };
        let (mut who, mut target) = (tag.who.clone(), tag.target.clone());
        change(tag.verb, &mut who, &mut target);
        if who == tag.who && target == tag.target {
            out.push_str(line);
            continue;
        }
        let indent = &line[..line.len() - line.trim_start().len()];
        let end = &line[line.trim_end().len()..];
        let who = match who {
            Some(who) if who.contains(char::is_whitespace) => format!("[[{who}]] "),
            Some(who) => format!("{who} "),
            None => String::new(),
        };
        out.push_str(&format!(
            "{indent}@{who}{} [[{target}]]{end}",
            tag.verb.word()
        ));
    }
    out
}

/// Repoints `[[old]]` and `[[old|shown text]]` in the prose.
fn prose_links(text: &str, old: &str, new: &str) -> String {
    let (header, body) = parts(text);
    let mut out = header.to_string();
    for line in body.split_inclusive('\n') {
        if line.trim_start().starts_with('@') {
            out.push_str(line);
            continue;
        }
        let mut rest = line;
        while let Some((before, after)) = rest.split_once("[[") {
            out.push_str(before);
            out.push_str("[[");
            let end = after.find(['|', '#', ']']).unwrap_or(after.len());
            let (target, after) = after.split_at(end);
            out.push_str(&item(target, old, new));
            rest = after;
        }
        out.push_str(rest);
    }
    out
}
