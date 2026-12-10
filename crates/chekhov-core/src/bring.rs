//! Bringing in characters, places and scenes from elsewhere: spreadsheets (CSV),
//! folders of Markdown notes, and Scrivener projects. The original files are
//! only ever read.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::{add_character, add_item, add_place, add_scene, header, templates, Folder};

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

/// A name that the story's files can hold.
fn tidy(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '[' | '(' => ' ',
            ']' | ')' => ' ',
            ',' => ';',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Adds one page with some header values and notes. Returns false if there is
/// already a character, place or item with that name.
fn add_page(
    story: &Path,
    folder: Folder,
    name: &str,
    fields: &[(String, String)],
    notes: &str,
) -> io::Result<bool> {
    let name = tidy(name);
    if name.is_empty() {
        return Ok(false);
    }
    let added = match folder {
        Folder::Scenes => add_scene(story, &name),
        Folder::Characters => add_character(story, &name),
        Folder::Places => add_place(story, &name),
        Folder::Items => add_item(story, &name),
    };
    let id = match added {
        Ok(id) => id,
        Err(e) if e.to_string().starts_with("there's already") => return Ok(false),
        Err(e) => return Err(e),
    };
    let path = story.join(folder.dir()).join(format!("{id}.md"));
    let mut text = fs::read_to_string(&path)?;
    for (key, value) in fields {
        text = header::set_value(&text, key, value).map_err(invalid)?;
    }
    if !notes.trim().is_empty() {
        text.push_str(notes.trim());
        text.push('\n');
    }
    crate::save::replace(&path, &text)?;
    Ok(true)
}

/// Splits CSV into rows, allowing quoted cells with commas and line breaks.
fn rows(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            '"' if quoted => quoted = false,
            '"' if cell.is_empty() => quoted = true,
            ',' if !quoted => row.push(std::mem::take(&mut cell)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            c => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows.retain(|r| r.iter().any(|c| !c.trim().is_empty()));
    rows
}

/// Each row becomes a page. The first row names the columns; one must be
/// `name` or `title`. A `notes`, `description` or `text` column becomes the
/// page's text and other columns go in its header. Returns how many were added.
pub fn import_csv(story: &Path, csv: &str, folder: Folder) -> io::Result<usize> {
    let rows = rows(csv);
    let Some((first, rest)) = rows.split_first() else {
        return Ok(0);
    };
    let columns: Vec<String> = first
        .iter()
        .map(|c| c.trim().to_lowercase().replace(' ', "-"))
        .collect();
    let name_at = columns
        .iter()
        .position(|c| c == "name" || c == "title")
        .ok_or_else(|| invalid("the first row needs a \"name\" or \"title\" column"))?;
    let mut added = 0;
    for row in rest {
        let name = row.get(name_at).map_or("", String::as_str);
        let mut fields = Vec::new();
        let mut notes = String::new();
        for (i, (column, value)) in columns.iter().zip(row).enumerate() {
            let value = value.trim();
            if i == name_at || value.is_empty() {
                continue;
            }
            let plain = column
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_');
            match column.as_str() {
                "notes" | "description" | "text" => notes = value.to_string(),
                "present" | "knows" | "labels" | "threads" | "aliases" => {
                    fields.push((column.clone(), format!("[{}]", value.replace(';', ","))));
                }
                "name" | "title" => {}
                _ if plain && !column.is_empty() => {
                    fields.push((column.clone(), value.to_string()));
                }
                _ => {}
            }
        }
        added += usize::from(add_page(story, folder, name, &fields, &notes)?);
    }
    Ok(added)
}

/// Each `.md` or `.txt` file in `source` becomes a page named after the file,
/// keeping any header it already has. Returns how many were added.
pub fn import_notes(story: &Path, source: &Path, folder: Folder) -> io::Result<usize> {
    let mut files: Vec<PathBuf> = fs::read_dir(source)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "md" || e == "txt") && p.is_file())
        .collect();
    files.sort();
    let mut added = 0;
    for file in files {
        let text = fs::read_to_string(&file)?;
        let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let (head, notes) = match header::split(&text) {
            Ok((head, body)) => (head.fields(), body),
            Err(_) => (Default::default(), text.as_str()),
        };
        let name = head
            .get("name")
            .or_else(|| head.get("title"))
            .map_or(stem, String::as_str);
        let fields: Vec<(String, String)> = head
            .iter()
            .filter(|(k, _)| *k != "name" && *k != "title")
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        added += usize::from(add_page(story, folder, name, &fields, notes)?);
    }
    Ok(added)
}

/// The plain text of an RTF document, which is what Scrivener stores.
fn plain(rtf: &str) -> String {
    let mut out = String::new();
    let mut chars = rtf.chars().peekable();
    // Whether each open group is one to ignore, such as the font table.
    let mut skipping = vec![false];
    // How many plain characters follow a \u escape as its fallback.
    let mut fallback = 1;
    let mut to_skip = 0;
    while let Some(c) = chars.next() {
        let skip = *skipping.last().unwrap_or(&false);
        let mut emit = |text: &str, to_skip: &mut usize| {
            if *to_skip > 0 {
                *to_skip -= 1;
            } else if !skip {
                out.push_str(text);
            }
        };
        match c {
            '{' => skipping.push(skip),
            '}' => {
                skipping.pop();
            }
            '\r' | '\n' => {}
            '\\' => match chars.next() {
                Some(c @ ('\\' | '{' | '}')) => emit(&c.to_string(), &mut to_skip),
                Some('*') => {
                    if let Some(top) = skipping.last_mut() {
                        *top = true;
                    }
                }
                Some('~') => emit(" ", &mut to_skip),
                Some('\n' | '\r') => emit("\n\n", &mut to_skip),
                Some('\'') => {
                    let hex: String = chars.by_ref().take(2).collect();
                    if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                        emit(&windows_1252(byte).to_string(), &mut to_skip);
                    }
                }
                Some(first) if first.is_ascii_alphabetic() => {
                    let mut word = first.to_string();
                    while let Some(c) = chars.next_if(char::is_ascii_alphabetic) {
                        word.push(c);
                    }
                    let mut number = String::new();
                    if let Some(c) = chars.next_if_eq(&'-') {
                        number.push(c);
                    }
                    while let Some(c) = chars.next_if(char::is_ascii_digit) {
                        number.push(c);
                    }
                    chars.next_if_eq(&' ');
                    let number: Option<i32> = number.parse().ok();
                    match word.as_str() {
                        "par" => emit("\n\n", &mut to_skip),
                        "line" => emit("\n", &mut to_skip),
                        "tab" => emit("\t", &mut to_skip),
                        "emdash" => emit("—", &mut to_skip),
                        "endash" => emit("–", &mut to_skip),
                        "lquote" => emit("‘", &mut to_skip),
                        "rquote" => emit("’", &mut to_skip),
                        "ldblquote" => emit("“", &mut to_skip),
                        "rdblquote" => emit("”", &mut to_skip),
                        "uc" => fallback = number.unwrap_or(1).clamp(0, 8) as usize,
                        "u" => {
                            let code = number.unwrap_or(0);
                            let code = if code < 0 { code + 65536 } else { code };
                            if let Some(c) = char::from_u32(code as u32) {
                                to_skip = 0;
                                emit(&c.to_string(), &mut to_skip);
                                to_skip = fallback;
                            }
                        }
                        "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" => {
                            if let Some(top) = skipping.last_mut() {
                                *top = true;
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            },
            c => emit(&c.to_string(), &mut to_skip),
        }
    }
    out.trim().to_string()
}

/// The Windows character set RTF falls back on.
fn windows_1252(byte: u8) -> char {
    const HIGH: [char; 32] = [
        '€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘',
        '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', ' ', 'ž', 'Ÿ',
    ];
    match byte {
        0x80..=0x9F => HIGH[usize::from(byte - 0x80)],
        b => char::from(b),
    }
}

/// One entry in a Scrivener binder.
#[derive(Default, Clone)]
struct Binder {
    id: String,
    kind: String,
    title: String,
    /// Indexes of the folders it sits in, outermost first.
    parents: Vec<usize>,
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn attribute(tag: &str, name: &str) -> Option<String> {
    let (_, rest) = tag.split_once(&format!(" {name}=\""))?;
    Some(unescape(rest.split_once('"')?.0))
}

/// Reads the binder out of a `.scrivx` file, in order.
fn binder(xml: &str) -> Vec<Binder> {
    let mut items: Vec<Binder> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut rest = xml;
    while let Some((_, after)) = rest.split_once('<') {
        let Some((tag, after)) = after.split_once('>') else {
            break;
        };
        rest = after;
        if tag.starts_with("BinderItem ") {
            let id = attribute(tag, "UUID").or_else(|| attribute(tag, "ID"));
            items.push(Binder {
                // Used as part of a path, so nothing that could climb out.
                id: id
                    .unwrap_or_default()
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
                    .collect(),
                kind: attribute(tag, "Type").unwrap_or_default(),
                title: String::new(),
                parents: open.clone(),
            });
            if !tag.ends_with('/') {
                open.push(items.len() - 1);
            }
        } else if tag == "/BinderItem" {
            open.pop();
        } else if tag == "Title" {
            if let (Some(&current), Some((title, _))) = (open.last(), rest.split_once('<')) {
                if items[current].title.is_empty() {
                    items[current].title = unescape(title);
                }
            }
        }
    }
    items
}

/// Makes a new story from a Scrivener project (a `.scriv` folder): the draft
/// becomes scenes, and folders called Characters or Places become pages.
/// Returns the number of pages brought in.
pub fn import_scrivener(scriv: &Path, to: &Path) -> io::Result<usize> {
    let index = fs::read_dir(scriv)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "scrivx"))
        .ok_or_else(|| invalid("that isn't a Scrivener project (no .scrivx file in it)"))?;
    let items = binder(&fs::read_to_string(index)?);
    let title = scriv
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Story");
    templates::empty_story(to, title)?;

    let text_of = |item: &Binder| -> String {
        let newer = scriv.join("Files/Data").join(&item.id).join("content.rtf");
        let older = scriv.join("Files/Docs").join(format!("{}.rtf", item.id));
        [newer, older]
            .iter()
            .find_map(|p| fs::read(p).ok())
            .map(|bytes| plain(&String::from_utf8_lossy(&bytes)))
            .unwrap_or_default()
    };
    let mut seen: HashMap<Folder, usize> = HashMap::new();
    for item in &items {
        if item.kind != "Text" {
            continue;
        }
        let above: Vec<&Binder> = item.parents.iter().map(|&i| &items[i]).collect();
        let named = |words: &[&str]| {
            above
                .iter()
                .any(|a| words.iter().any(|w| a.title.eq_ignore_ascii_case(w)))
        };
        let folder = if above.iter().any(|a| a.kind == "DraftFolder") {
            Folder::Scenes
        } else if named(&["Characters"]) {
            Folder::Characters
        } else if named(&["Places", "Locations", "Settings"]) {
            Folder::Places
        } else {
            continue;
        };
        let mut fields = Vec::new();
        if folder == Folder::Scenes {
            // The nearest folder below the draft is the chapter.
            if let Some(chapter) = above.last().filter(|a| a.kind != "DraftFolder") {
                fields.push(("chapter".to_string(), tidy(&chapter.title)));
            }
        }
        let name = if item.title.is_empty() {
            "Untitled"
        } else {
            &item.title
        };
        if add_page(to, folder, name, &fields, &text_of(item))? {
            *seen.entry(folder).or_default() += 1;
        }
    }
    Ok(seen.values().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_csv_with_quotes() {
        let got = rows("name,notes\r\n\"Tom, Old\",\"He said \"\"no\"\".\nTwice.\"\n\n");
        assert_eq!(
            got,
            [
                vec!["name", "notes"],
                vec!["Tom, Old", "He said \"no\".\nTwice."]
            ]
        );
    }

    #[test]
    fn strips_rtf_down_to_text() {
        let rtf = r"{\rtf1\ansi{\fonttbl{\f0 Times;}}\f0 She said \'93no\'94\u8212?twice.\par Then {\i left}.{\*\hidden x}}";
        assert_eq!(plain(rtf), "She said “no”—twice.\n\nThen left.");
    }
}
