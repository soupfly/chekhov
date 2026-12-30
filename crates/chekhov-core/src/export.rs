//! Getting a story out of Chekhov: manuscripts, outlines and pages to share.
//! Tags, notes to self and link brackets never appear in what is exported.

use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::analysis::{knowledge_at, relationships_at, traits_at};
use crate::{body, history, text, zip, Project, Scene};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Markdown,
    Word,
    Fountain,
    Outline,
    Board,
    Share,
    Wiki,
    Scrivener,
    Obsidian,
}

impl Format {
    pub const ALL: [Format; 9] = [
        Format::Markdown,
        Format::Word,
        Format::Fountain,
        Format::Outline,
        Format::Board,
        Format::Share,
        Format::Wiki,
        Format::Scrivener,
        Format::Obsidian,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Format::Markdown => "Manuscript (Markdown)",
            Format::Word => "Manuscript (Word .docx)",
            Format::Fountain => "Screenplay (Fountain)",
            Format::Outline => "Outline (plain text)",
            Format::Board => "Scene cards (printable page)",
            Format::Share => "Page for readers to comment on",
            Format::Wiki => "Spoiler-safe wiki",
            Format::Scrivener => "Folder to import into Scrivener",
            Format::Obsidian => "Obsidian vault",
        }
    }

    /// The word used on the command line.
    pub fn word(self) -> &'static str {
        match self {
            Format::Markdown => "markdown",
            Format::Word => "docx",
            Format::Fountain => "fountain",
            Format::Outline => "outline",
            Format::Board => "board",
            Format::Share => "share",
            Format::Wiki => "wiki",
            Format::Scrivener => "scrivener",
            Format::Obsidian => "obsidian",
        }
    }

    /// The name of the file or folder to make, given the story's file name.
    pub fn file_name(self, stem: &str) -> String {
        match self {
            Format::Markdown => format!("{stem}.md"),
            Format::Word => format!("{stem}.docx"),
            Format::Fountain => format!("{stem}.fountain"),
            Format::Outline => format!("{stem}-outline.txt"),
            Format::Board => format!("{stem}-cards.html"),
            Format::Share => format!("{stem}-for-readers.html"),
            Format::Wiki => format!("{stem}-wiki.html"),
            Format::Scrivener => format!("{stem}-scrivener"),
            Format::Obsidian => format!("{stem}-obsidian"),
        }
    }
}

/// Writes an export to `to`, which must not exist yet. `upto` is the last scene
/// the wiki may give away.
pub fn export(project: &Project, format: Format, to: &Path, upto: usize) -> io::Result<()> {
    let bytes = match format {
        Format::Markdown => markdown(project)?.into_bytes(),
        Format::Word => word(project)?,
        Format::Fountain => fountain(project)?.into_bytes(),
        Format::Outline => outline(project).into_bytes(),
        Format::Board => board(project).into_bytes(),
        Format::Share => share(project)?.into_bytes(),
        Format::Wiki => wiki(project, upto).into_bytes(),
        Format::Scrivener => return scrivener(project, to),
        Format::Obsidian => return obsidian(project, to),
    };
    let mut file = fs::File::create_new(to)?;
    file.write_all(&bytes)?;
    file.sync_all()
}

/// A scene's prose as a reader should see it.
fn prose(project: &Project, scene: &Scene) -> io::Result<String> {
    let path = project.root.join("scenes").join(format!("{}.md", scene.id));
    let file = fs::read_to_string(path)?;
    let lines: Vec<String> = text::prose(body(&file)).map(unlink).collect();
    // Removing tags can leave several blank lines together.
    let mut out = String::new();
    let mut blank = true;
    for line in lines {
        let empty = line.trim().is_empty();
        if !(empty && blank) {
            out.push_str(line.trim_end());
            out.push('\n');
        }
        blank = empty;
    }
    Ok(out.trim_end().to_string())
}

/// `[[page|shown]]` becomes `shown`, and `[[page]]` becomes `page`.
fn unlink(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some((before, after)) = rest.split_once("[[") {
        let Some((inside, after)) = after.split_once("]]") else {
            break;
        };
        out.push_str(before);
        out.push_str(inside.rsplit('|').next().unwrap_or(inside));
        rest = after;
    }
    out.push_str(rest);
    out
}

/// The manuscript as blocks, shared by Markdown and Word.
enum Block {
    Title(String),
    Chapter(String),
    Break,
    Paragraph(String),
}

fn blocks(project: &Project) -> io::Result<Vec<Block>> {
    let mut blocks = vec![Block::Title(project.title.clone())];
    let mut chapter: Option<&str> = None;
    let mut need_break = false;
    for scene in &project.scenes {
        let here = scene.chapter.as_deref();
        if here != chapter {
            chapter = here;
            if let Some(name) = here {
                blocks.push(Block::Chapter(name.to_string()));
                need_break = false;
            }
        }
        let text = prose(project, scene)?;
        if text.is_empty() {
            continue;
        }
        if need_break {
            blocks.push(Block::Break);
        }
        need_break = true;
        blocks.extend(
            text.split("\n\n")
                .map(|p| Block::Paragraph(p.trim_matches('\n').to_string())),
        );
    }
    Ok(blocks)
}

fn markdown(project: &Project) -> io::Result<String> {
    let mut out = String::new();
    for block in blocks(project)? {
        match block {
            Block::Title(t) => out.push_str(&format!("# {t}\n\n")),
            Block::Chapter(t) => out.push_str(&format!("## {t}\n\n")),
            Block::Break => out.push_str("* * *\n\n"),
            Block::Paragraph(p) => out.push_str(&format!("{p}\n\n")),
        }
    }
    Ok(out)
}

/// Safe to put inside XML or HTML.
fn escape(text: &str) -> String {
    text.chars()
        .filter(|&c| c >= ' ' || c == '\n' || c == '\t')
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            c => c.to_string(),
        })
        .collect()
}

/// A minimal Word document: styled headings and plain paragraphs.
fn word(project: &Project) -> io::Result<Vec<u8>> {
    const NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    let paragraph = |style: &str, text: &str| {
        let style = match style {
            "" => String::new(),
            s => format!("<w:pPr><w:pStyle w:val=\"{s}\"/></w:pPr>"),
        };
        // A single line break within a paragraph is kept as one.
        let runs: Vec<String> = text
            .split('\n')
            .map(|line| format!("<w:t xml:space=\"preserve\">{}</w:t>", escape(line)))
            .collect();
        format!("<w:p>{style}<w:r>{}</w:r></w:p>", runs.join("<w:br/>"))
    };
    let mut content = String::new();
    for block in blocks(project)? {
        content.push_str(&match block {
            Block::Title(t) => paragraph("Title", &t),
            Block::Chapter(t) => paragraph("Heading1", &t),
            Block::Break => paragraph("Break", "* * *"),
            Block::Paragraph(p) => paragraph("", &p),
        });
    }
    let document = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><w:document xmlns:w=\"{NS}\"><w:body>{content}</w:body></w:document>"
    );
    let style = |id: &str, name: &str, paragraph: &str, run: &str| {
        format!(
            "<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/><w:pPr>{paragraph}</w:pPr><w:rPr>{run}</w:rPr></w:style>"
        )
    };
    let styles = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><w:styles xmlns:w=\"{NS}\">{}{}{}{}</w:styles>",
        style(
            "Normal",
            "Normal",
            "<w:spacing w:after=\"160\" w:line=\"360\" w:lineRule=\"auto\"/>",
            "<w:sz w:val=\"24\"/>"
        ),
        style(
            "Title",
            "Title",
            "<w:jc w:val=\"center\"/>",
            "<w:b/><w:sz w:val=\"48\"/>"
        ),
        style(
            "Heading1",
            "heading 1",
            "<w:pageBreakBefore/><w:outlineLvl w:val=\"0\"/>",
            "<w:b/><w:sz w:val=\"32\"/>"
        ),
        style("Break", "Scene break", "<w:jc w:val=\"center\"/>", ""),
    );
    let types = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/></Types>";
    let rels = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>";
    let word_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>";
    Ok(zip::store(&[
        ("[Content_Types].xml", types.as_bytes()),
        ("_rels/.rels", rels.as_bytes()),
        ("word/document.xml", document.as_bytes()),
        ("word/styles.xml", styles.as_bytes()),
        ("word/_rels/document.xml.rels", word_rels.as_bytes()),
    ]))
}

fn place_name<'a>(project: &'a Project, id: &'a str) -> &'a str {
    project
        .places
        .iter()
        .find(|p| p.id == id)
        .map_or(id, |p| &p.name)
}

/// Scenes as a screenplay skeleton in Fountain: a heading for each, its summary
/// as a synopsis, and the prose as action.
fn fountain(project: &Project) -> io::Result<String> {
    let mut out = format!("Title: {}\n\n", project.title);
    for scene in &project.scenes {
        let place = scene
            .place
            .as_deref()
            .map_or(scene.title.as_str(), |p| place_name(project, p));
        let when = scene.field("when");
        // A leading dot marks a scene heading.
        out.push_str(&format!(".{}", place.to_uppercase()));
        if !when.is_empty() {
            out.push_str(&format!(" - {}", when.to_uppercase()));
        }
        out.push_str("\n\n");
        let summary = scene.field("summary");
        if !summary.is_empty() {
            out.push_str(&format!("= {summary}\n\n"));
        }
        let text = prose(project, scene)?;
        if !text.is_empty() {
            out.push_str(&text);
            out.push_str("\n\n");
        }
    }
    Ok(out)
}

/// The fields of a scene card that have something in them.
fn card(project: &Project, scene: &Scene) -> Vec<(&'static str, String)> {
    let mut fields = Vec::new();
    let mut add = |label, value: &str| {
        if !value.is_empty() {
            fields.push((label, value.to_string()));
        }
    };
    add("POV", scene.pov.as_deref().unwrap_or_default());
    add(
        "Place",
        scene
            .place
            .as_deref()
            .map_or("", |p| place_name(project, p)),
    );
    add("When", scene.field("when"));
    add("Status", scene.field("status"));
    add("Summary", scene.field("summary"));
    add("Goal", scene.field("goal"));
    add("Conflict", scene.field("conflict"));
    add("Outcome", scene.field("outcome"));
    fields
}

fn outline(project: &Project) -> String {
    let mut out = format!("{}\n\n", project.title);
    let mut chapter: Option<&str> = None;
    for (i, scene) in project.scenes.iter().enumerate() {
        if scene.chapter.as_deref() != chapter {
            chapter = scene.chapter.as_deref();
            if let Some(name) = chapter {
                let _ = writeln!(out, "{name}");
            }
        }
        let _ = writeln!(out, "{:>3}. {}", i + 1, scene.title);
        for (label, value) in card(project, scene) {
            let _ = writeln!(out, "       {label}: {value}");
        }
    }
    out
}

fn page(title: &str, style: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{}</title><style>body{{font-family:Georgia,serif;margin:2rem auto;max-width:46rem;padding:0 1rem;line-height:1.55}}{style}</style></head><body>\n{body}</body></html>\n",
        escape(title)
    )
}

/// Index cards, laid out to print (or to save as PDF from the browser).
fn board(project: &Project) -> String {
    let mut cards = format!("<h1>{}</h1><div class=\"cards\">", escape(&project.title));
    for (i, scene) in project.scenes.iter().enumerate() {
        let _ = write!(
            cards,
            "<div class=\"card\"><h2>{}. {}</h2>",
            i + 1,
            escape(&scene.title)
        );
        for (label, value) in card(project, scene) {
            let _ = write!(cards, "<p><b>{label}:</b> {}</p>", escape(&value));
        }
        cards.push_str("</div>");
    }
    cards.push_str("</div>");
    page(
        &project.title,
        "body{max-width:none}.cards{display:grid;grid-template-columns:repeat(auto-fill,minmax(15rem,1fr));gap:.8rem}.card{border:1px solid #888;border-radius:6px;padding:.6rem;break-inside:avoid;font-size:.85rem}.card h2{font-size:1rem;margin:.1rem 0}.card p{margin:.25rem 0}",
        &cards,
    )
}

/// One page with the whole story and a comment box under each scene. The
/// reader presses a button to save their comments as a file to send back.
fn share(project: &Project) -> io::Result<String> {
    let mut body = format!(
        "<h1>{}</h1><p><em>Type comments in the boxes, then press <b>Save my comments</b> at the bottom and send the file back.</em></p>",
        escape(&project.title)
    );
    for scene in &project.scenes {
        let _ = write!(body, "<h2>{}</h2>", escape(&scene.title));
        for paragraph in prose(project, scene)?.split("\n\n") {
            let _ = write!(body, "<p>{}</p>", escape(paragraph).replace('\n', "<br>"));
        }
        let _ = write!(
            body,
            "<textarea data-scene=\"{}\" placeholder=\"Your comment on this scene\" aria-label=\"Comment on {}\"></textarea>",
            escape(&scene.id),
            escape(&scene.title)
        );
    }
    body.push_str(
        r#"<p><button id="save">Save my comments</button></p>
<script>
document.getElementById("save").onclick = function () {
  var out = "";
  document.querySelectorAll("textarea").forEach(function (box) {
    var text = box.value.replace(/\s+/g, " ").trim();
    if (text) out += "- [" + box.dataset.scene + "] " + text + "\n";
  });
  var link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([out], { type: "text/plain" }));
  link.download = "comments.txt";
  link.click();
};
</script>
"#,
    );
    Ok(page(
        &project.title,
        "textarea{width:100%;min-height:4rem;font:inherit}button{font:inherit;padding:.4rem 1rem}",
        &body,
    ))
}

/// Pages about characters and places that give away nothing after scene `upto`.
/// It is built only from the scenes up to there; page notes are left out
/// because they may say anything.
fn wiki(project: &Project, upto: usize) -> String {
    let upto = upto.min(project.scenes.len().saturating_sub(1));
    // An alias may be a disguise the reader hasn't seen through, so nothing
    // said under one is put under the real name.
    let mut project = project.clone();
    for scene in &mut project.scenes {
        scene.tags.retain(|t| !t.alias);
        scene.present.retain(|p| !scene.by_alias.contains(p));
    }
    let project = &project;
    let seen = &project.scenes[..project.scenes.len().min(upto + 1)];
    let mut body = format!(
        "<h1>{}</h1><p><em>Safe to read after scene {} of {}.</em></p><h2>Characters</h2>",
        escape(&project.title),
        upto + 1,
        project.scenes.len()
    );
    let appears = |name: &str| {
        seen.iter()
            .any(|s| s.present.iter().any(|p| p.eq_ignore_ascii_case(name)))
    };
    // Relationships and traits as of the latest moment the reader has reached.
    let relationships = relationships_at(project, upto);
    for person in project.characters.iter().filter(|c| appears(&c.name)) {
        let _ = write!(body, "<h3>{}</h3><ul>", escape(&person.name));
        let scenes: Vec<String> = seen
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                s.present
                    .iter()
                    .any(|p| p.eq_ignore_ascii_case(&person.name))
            })
            .map(|(i, _)| (i + 1).to_string())
            .collect();
        let _ = write!(body, "<li>In scenes {}</li>", scenes.join(", "));
        // Only what the reader has been shown.
        let shown = |wanted: &str, who: &str| {
            seen.iter().flat_map(|s| &s.tags).any(|t| {
                t.target == wanted
                    && t.who
                        .as_deref()
                        .is_some_and(|w| w.eq_ignore_ascii_case(who) || w == "reader")
            })
        };
        for (fact, mind) in knowledge_at(project, &person.name, upto) {
            if shown(&fact, &person.name) {
                let _ = write!(body, "<li>{} {}</li>", mind.label(), escape(&fact));
            }
        }
        for (name, value) in traits_at(project, &person.name, upto) {
            let _ = write!(body, "<li>{}: {}</li>", escape(&name), escape(&value));
        }
        for r in relationships.iter().filter(|r| r.from == person.name) {
            if appears(&r.to) {
                let _ = write!(body, "<li>{}: {}</li>", escape(&r.to), escape(&r.feeling));
            }
        }
        body.push_str("</ul>");
    }
    body.push_str("<h2>Places</h2><ul>");
    for place in &project.places {
        if seen.iter().any(|s| s.place.as_deref() == Some(&place.id)) {
            let _ = write!(body, "<li>{}</li>", escape(&place.name));
        }
    }
    body.push_str("</ul>");
    page(&project.title, "", &body)
}

/// A name that is safe as a file name.
fn safe(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if c.is_control() => ' ',
            c => c,
        })
        .take(60)
        .collect();
    cleaned.trim().trim_start_matches('.').to_string()
}

/// A folder per chapter and a numbered file per scene, which Scrivener's
/// "Import files and folders" turns into a binder.
fn scrivener(project: &Project, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    let mut folder = to.to_path_buf();
    let mut chapter: Option<&str> = None;
    let mut number = 0;
    for (i, scene) in project.scenes.iter().enumerate() {
        if scene.chapter.as_deref() != chapter {
            chapter = scene.chapter.as_deref();
            folder = match chapter {
                Some(name) => {
                    number += 1;
                    to.join(format!("{number:02} {}", safe(name)))
                }
                None => to.to_path_buf(),
            };
            fs::create_dir_all(&folder)?;
        }
        let name = format!("{:03} {}.md", i + 1, safe(&scene.title));
        fs::write(folder.join(name), prose(project, scene)? + "\n")?;
    }
    Ok(())
}

/// A copy of the story whose links Obsidian can follow: it links by file name,
/// so `[[Old Tom]]` becomes `[[old-tom|Old Tom]]`. Chekhov reads both forms.
fn obsidian(project: &Project, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    for file in history::story_files(&project.root)? {
        let target = to.join(&file);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = fs::read_to_string(project.root.join(&file))?;
        let text = if file.ends_with(".md") {
            text.split_inclusive('\n')
                .map(|line| {
                    if line.trim_start().starts_with('@') {
                        line.to_string()
                    } else {
                        relink(project, line)
                    }
                })
                .collect()
        } else {
            text
        };
        fs::write(target, text)?;
    }
    Ok(())
}

fn relink(project: &Project, line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some((before, after)) = rest.split_once("[[") {
        let Some((inside, after)) = after.split_once("]]") else {
            break;
        };
        out.push_str(before);
        let page = (!inside.contains('|'))
            .then(|| project.resolve_link(inside))
            .flatten();
        match page {
            Some(page) if page.id != inside => {
                out.push_str(&format!("[[{}|{inside}]]", page.id));
            }
            _ => out.push_str(&format!("[[{inside}]]")),
        }
        rest = after;
    }
    out.push_str(rest);
    out
}
