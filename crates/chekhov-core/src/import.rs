//! Splitting a Markdown or plain-text manuscript into a new project.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

#[derive(Debug)]
pub struct Manuscript {
    /// Set when the file opens with a single top-level heading above the others.
    pub title: Option<String>,
    pub scenes: Vec<ImportedScene>,
}

#[derive(Debug)]
pub struct ImportedScene {
    pub title: String,
    pub chapter: Option<String>,
    pub text: String,
}

struct Heading {
    level: usize,
    text: String,
}

enum Line<'a> {
    Heading(Heading),
    Break,
    Text(&'a str),
}

/// Starts a new scene at each heading and each scene break. Prose is kept as it is.
pub fn split(source: &str) -> Manuscript {
    let mut lines = classify(source.trim_start_matches('\u{feff}'));
    let title = take_book_title(&mut lines);

    let mut scenes = Vec::new();
    // Headings above the current one, e.g. the part or chapter it sits in.
    let mut parents: Vec<Heading> = Vec::new();
    let mut heading: Option<Heading> = None;
    let mut text: Vec<&str> = Vec::new();
    // How many scenes the current heading has produced.
    let mut part = 0;

    for line in lines {
        match line {
            Line::Text(line) => text.push(line),
            Line::Break => finish(&mut scenes, &parents, &heading, &mut part, &mut text),
            Line::Heading(next) => {
                finish(&mut scenes, &parents, &heading, &mut part, &mut text);
                if let Some(previous) = heading.take() {
                    parents.push(previous);
                }
                parents.retain(|p| p.level < next.level);
                heading = Some(next);
                part = 0;
            }
        }
    }
    finish(&mut scenes, &parents, &heading, &mut part, &mut text);

    Manuscript { title, scenes }
}

/// Turns the collected lines into a scene, unless there is nothing but blank lines.
fn finish(
    scenes: &mut Vec<ImportedScene>,
    parents: &[Heading],
    heading: &Option<Heading>,
    part: &mut usize,
    text: &mut Vec<&str>,
) {
    let start = text.iter().position(|l| !l.trim().is_empty());
    let end = text.iter().rposition(|l| !l.trim().is_empty());
    if let (Some(start), Some(end)) = (start, end) {
        *part += 1;
        let name = match heading {
            Some(h) => h.text.clone(),
            None => "Opening".to_string(),
        };
        scenes.push(ImportedScene {
            title: if *part == 1 {
                name
            } else {
                format!("{name}, part {part}")
            },
            chapter: parents.last().or(heading.as_ref()).map(|h| h.text.clone()),
            text: text[start..=end].join("\n"),
        });
    }
    text.clear();
}

fn classify(source: &str) -> Vec<Line<'_>> {
    let all: Vec<&str> = source.lines().collect();
    let blank = |i: usize| all.get(i).is_none_or(|l| l.trim().is_empty());
    let mut in_code = false;

    all.iter()
        .enumerate()
        .map(|(i, &line)| {
            let trimmed = line.trim();
            if trimmed.starts_with("```") {
                in_code = !in_code;
                return Line::Text(line);
            }
            if in_code {
                return Line::Text(line);
            }
            let after_blank = i == 0 || blank(i - 1);
            if let Some(heading) = markdown_heading(line) {
                Line::Heading(heading)
            } else if after_blank && is_break(trimmed) {
                Line::Break
            } else if after_blank && blank(i + 1) && is_chapter_line(trimmed) {
                Line::Heading(Heading {
                    level: if trimmed.to_lowercase().starts_with("part ") {
                        1
                    } else {
                        2
                    },
                    text: trimmed.to_string(),
                })
            } else {
                Line::Text(line)
            }
        })
        .collect()
}

fn markdown_heading(line: &str) -> Option<Heading> {
    let level = line.chars().take_while(|&c| c == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let text = line[level..].strip_prefix(' ')?;
    let text = text.trim().trim_end_matches('#').trim();
    // `# # #` is a scene break, not a heading.
    if !text.chars().any(char::is_alphanumeric) {
        return None;
    }
    Some(Heading {
        level,
        text: text.to_string(),
    })
}

/// `***`, `* * *`, `---`, `#`, `~~~` and the like, alone on a line.
fn is_break(line: &str) -> bool {
    let marks: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    match marks.first() {
        Some('⁂') => marks.len() == 1,
        Some(&first @ ('*' | '#' | '~' | '-' | '_' | '•')) => {
            marks.iter().all(|&c| c == first) && (matches!(first, '*' | '#') || marks.len() >= 3)
        }
        _ => false,
    }
}

/// Plain-text chapter headings: "Chapter 3", "CHAPTER ONE: Salt", "Prologue".
fn is_chapter_line(line: &str) -> bool {
    if line.chars().count() > 60 {
        return false;
    }
    let lower = line.to_lowercase();
    if matches!(lower.as_str(), "prologue" | "epilogue" | "interlude") {
        return true;
    }
    let Some(rest) = lower
        .strip_prefix("chapter ")
        .or_else(|| lower.strip_prefix("part "))
    else {
        return false;
    };
    let number = rest
        .split(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or_default();
    const WORDS: [&str; 22] = [
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
        "twenty",
        "thirty",
        "forty",
    ];
    !number.is_empty()
        && (number.chars().all(|c| c.is_ascii_digit())
            || number.chars().all(|c| "ivxlc".contains(c))
            || WORDS.contains(&number))
}

/// A lone `# Title` before any prose, with smaller headings below it, names the book.
fn take_book_title(lines: &mut Vec<Line<'_>>) -> Option<String> {
    let headings: Vec<&Heading> = lines
        .iter()
        .filter_map(|l| match l {
            Line::Heading(h) => Some(h),
            _ => None,
        })
        .collect();
    let first = headings.first()?;
    if first.level != 1 || headings.len() < 2 || headings[1..].iter().any(|h| h.level == 1) {
        return None;
    }
    let title = first.text.clone();
    let at = lines.iter().position(|l| matches!(l, Line::Heading(_)))?;
    if lines[..at]
        .iter()
        .any(|l| matches!(l, Line::Text(t) if !t.trim().is_empty()))
    {
        return None;
    }
    lines.remove(at);
    Some(title)
}

/// Creates a project folder from a manuscript. Refuses to touch a folder
/// that already has anything in it.
pub fn write_project(manuscript: &Manuscript, title: &str, folder: &Path) -> io::Result<()> {
    if folder.exists() && fs::read_dir(folder)?.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "that folder isn't empty; choose a new one",
        ));
    }
    let scenes = folder.join("scenes");
    fs::create_dir_all(&scenes)?;

    let width = manuscript.scenes.len().to_string().len().max(3);
    for (i, scene) in manuscript.scenes.iter().enumerate() {
        let number = i + 1;
        let name = format!("{number:0width$}-{}.md", slug(&scene.title));
        let mut file = fs::File::create_new(scenes.join(name))?;
        writeln!(file, "---\ntitle: \"{}\"", scene.title)?;
        if let Some(chapter) = &scene.chapter {
            writeln!(file, "chapter: \"{chapter}\"")?;
        }
        writeln!(file, "---\n\n{}", scene.text)?;
    }

    // Written last: a folder is only a project once all its scenes are there.
    let title = title.replace(['"', '\\'], "'");
    fs::write(folder.join(".gitignore"), ".chekhov/\n")?;
    let mut file = fs::File::create_new(folder.join("project.toml"))?;
    writeln!(file, "format_version = 1\ntitle = \"{title}\"")?;
    file.sync_all()
}

/// A short, file-name-safe version of a title.
pub fn slug(title: &str) -> String {
    let words: String = title
        .to_lowercase()
        .chars()
        .filter(|c| !matches!(c, '\'' | '’'))
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let slug: String = words
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
        .chars()
        .take(40)
        .collect();
    let slug = slug.trim_end_matches('-');
    if slug.is_empty() {
        "scene".to_string()
    } else {
        slug.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(m: &Manuscript) -> Vec<&str> {
        m.scenes.iter().map(|s| s.title.as_str()).collect()
    }

    #[test]
    fn splits_markdown_at_headings_and_breaks() {
        let m = split("# My Book\n\n## One\n\nA.\n\n* * *\n\nB.\n\n## Two\n\nC.\n");
        assert_eq!(m.title.as_deref(), Some("My Book"));
        assert_eq!(titles(&m), ["One", "One, part 2", "Two"]);
        assert_eq!(m.scenes[1].chapter.as_deref(), Some("One"));
        assert_eq!(m.scenes[1].text, "B.");
    }

    #[test]
    fn scenes_under_a_chapter_remember_it() {
        let m = split("# Ch 1\n## Dawn\nA.\n## Dusk\nB.\n# Ch 2\n## Night\nC.\n");
        assert_eq!(m.title, None);
        assert_eq!(titles(&m), ["Dawn", "Dusk", "Night"]);
        let chapters: Vec<_> = m.scenes.iter().map(|s| s.chapter.as_deref()).collect();
        assert_eq!(chapters, [Some("Ch 1"), Some("Ch 1"), Some("Ch 2")]);
    }

    #[test]
    fn splits_plain_text() {
        let m = split(
            "Prologue\n\nA.\r\n\r\nCHAPTER ONE\r\n\r\nB.\n\n#\n\nC.\n\nChapter 2: Salt\n\nD.",
        );
        assert_eq!(
            titles(&m),
            [
                "Prologue",
                "CHAPTER ONE",
                "CHAPTER ONE, part 2",
                "Chapter 2: Salt"
            ]
        );
    }

    #[test]
    fn leaves_ordinary_prose_alone() {
        let m = split("Chapter and verse, he said.\n\nPart of me agreed.\n\n- a list item\n\n```\n# not a heading\n```\n");
        assert_eq!(titles(&m), ["Opening"]);
        assert!(m.scenes[0].text.contains("# not a heading"));
    }

    #[test]
    fn empty_file_has_no_scenes() {
        assert!(split("\n\n***\n\n").scenes.is_empty());
    }
}
