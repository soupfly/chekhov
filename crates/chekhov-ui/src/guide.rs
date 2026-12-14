//! The guide, built into the program and shown in its own window, so help
//! works offline. It is `docs/GUIDE.md`, read with a small Markdown reader
//! that knows only what the guide uses.

use std::sync::OnceLock;

use eframe::egui::{self, text::LayoutJob, Align, FontId, RichText, TextFormat};

const GUIDE: &str = include_str!("../../../docs/GUIDE.md");

#[derive(Debug, PartialEq)]
enum Block {
    /// Level (1 to 3) and text.
    Heading(usize, String),
    Paragraph(String),
    /// Each item, and whether the list is numbered.
    List(Vec<String>, bool),
    /// Rows of cells; the first row is the header.
    Table(Vec<Vec<String>>),
    Code(String),
}

fn blocks() -> &'static [Block] {
    static BLOCKS: OnceLock<Vec<Block>> = OnceLock::new();
    BLOCKS.get_or_init(|| parse(GUIDE))
}

/// The start of a list item, and the text after its marker.
fn item(line: &str) -> Option<(&str, bool)> {
    if let Some(rest) = line.strip_prefix("- ") {
        return Some((rest, false));
    }
    let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let rest = line[digits..].strip_prefix(". ")?;
    (digits > 0).then_some((rest, true))
}

/// Splits a table row on `|`, keeping `\|` as a bar inside a cell.
fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = vec![String::new()];
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cells.last_mut().unwrap().push('|');
                chars.next();
            }
            '|' => cells.push(String::new()),
            c => cells.last_mut().unwrap().push(c),
        }
    }
    cells.iter().map(|c| c.trim().to_string()).collect()
}

fn parse(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("![") {
            continue;
        }
        if trimmed.starts_with("```") {
            let mut code = Vec::new();
            for line in lines.by_ref() {
                if line.trim().starts_with("```") {
                    break;
                }
                code.push(line);
            }
            blocks.push(Block::Code(code.join("\n")));
        } else if let Some(level) =
            (1..=3).find(|&n| trimmed.starts_with(&"#".repeat(n)) && trimmed[n..].starts_with(' '))
        {
            blocks.push(Block::Heading(level, trimmed[level..].trim().to_string()));
        } else if trimmed.starts_with('|') {
            let mut rows = vec![cells(trimmed)];
            while let Some(next) = lines.peek().filter(|l| l.trim().starts_with('|')) {
                // The `|---|---|` line under the header.
                if !next.contains(|c: char| c.is_alphanumeric()) {
                    lines.next();
                    continue;
                }
                rows.push(cells(next));
                lines.next();
            }
            blocks.push(Block::Table(rows));
        } else if let Some((first, numbered)) = item(trimmed) {
            let mut items = vec![first.to_string()];
            while let Some(next) = lines.peek() {
                if next.trim().is_empty() {
                    break;
                }
                // An indented line carries on the item, even one like "1952. It".
                if next.starts_with(' ') {
                    let last = items.last_mut().unwrap();
                    last.push(' ');
                    last.push_str(next.trim());
                } else if let Some((text, _)) = item(next) {
                    items.push(text.to_string());
                } else {
                    break;
                }
                lines.next();
            }
            // The guide's own table of contents: the window makes its own.
            if items
                .iter()
                .all(|i| i.starts_with('[') && i.contains("](#"))
            {
                continue;
            }
            blocks.push(Block::List(items, numbered));
        } else {
            let mut paragraph = trimmed.to_string();
            while let Some(next) = lines.peek() {
                let next = next.trim();
                if next.is_empty()
                    || next.starts_with('#')
                    || next.starts_with('|')
                    || next.starts_with("```")
                    || item(next).is_some()
                {
                    break;
                }
                paragraph.push(' ');
                paragraph.push_str(next);
                lines.next();
            }
            blocks.push(Block::Paragraph(paragraph));
        }
    }
    blocks
}

/// A run of text and how it looks.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Style {
    bold: bool,
    italic: bool,
    code: bool,
    link: bool,
}

/// Splits `**bold**`, `*italic*`, `` `code` `` and `[links](to)` into runs.
/// Links keep only their text.
fn spans(text: &str) -> Vec<(String, Style)> {
    let mut out: Vec<(String, Style)> = Vec::new();
    let mut style = Style::default();
    let mut push = |c: &str, style: Style| match out.last_mut() {
        Some((text, last)) if *last == style => text.push_str(c),
        _ => out.push((c.to_string(), style)),
    };
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if style.code && c != '`' {
            push(&rest[..c.len_utf8()], style);
            rest = &rest[c.len_utf8()..];
            continue;
        }
        if c == '`' {
            style.code = !style.code;
            rest = &rest[1..];
        } else if let Some(after) = rest.strip_prefix("**") {
            style.bold = !style.bold;
            rest = after;
        } else if c == '*' && (style.italic || rest[1..].starts_with(|n: char| !n.is_whitespace()))
        {
            style.italic = !style.italic;
            rest = &rest[1..];
        } else if c == '[' && rest.contains("](") {
            let close = rest.find("](").unwrap();
            let end = rest[close..].find(')').map(|e| close + e);
            match end {
                Some(end) if !rest[1..close].contains('[') => {
                    push(
                        &rest[1..close],
                        Style {
                            link: true,
                            ..style
                        },
                    );
                    rest = &rest[end + 1..];
                }
                _ => {
                    push("[", style);
                    rest = &rest[1..];
                }
            }
        } else {
            push(&rest[..c.len_utf8()], style);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

fn job(ui: &egui::Ui, text: &str, size: f32) -> LayoutJob {
    let visuals = ui.visuals();
    let mut job = LayoutJob::default();
    for (run, style) in spans(text) {
        let mut format = TextFormat {
            font_id: FontId::proportional(size),
            color: visuals.text_color(),
            italics: style.italic,
            ..Default::default()
        };
        if style.bold {
            format.color = visuals.strong_text_color();
        }
        if style.code {
            format.font_id = FontId::monospace(size - 1.0);
            format.background = visuals.extreme_bg_color;
        }
        if style.link {
            format.color = visuals.hyperlink_color;
            format.underline = egui::Stroke::new(1.0, visuals.hyperlink_color);
        }
        job.append(&run, 0.0, format);
    }
    job
}

const TEXT: f32 = 14.0;

#[derive(Default)]
pub struct Guide {
    pub open: bool,
    /// The heading (a block index) to scroll to on the next frame.
    jump: Option<usize>,
}

impl Guide {
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        let mut open = true;
        egui::Window::new("Chekhov guide")
            .open(&mut open)
            .default_size([620.0, 560.0])
            .resizable(true)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong("Contents:");
                    for (i, block) in blocks().iter().enumerate() {
                        if let Block::Heading(2, title) = block {
                            if ui.link(title).clicked() {
                                self.jump = Some(i);
                            }
                        }
                    }
                });
                ui.weak("Press F1 to open or close this guide.");
                ui.separator();
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| self.contents(ui));
            });
        self.open = open;
    }

    fn contents(&mut self, ui: &mut egui::Ui) {
        for (i, block) in blocks().iter().enumerate() {
            match block {
                Block::Heading(level, text) => {
                    let size = match level {
                        1 => 24.0,
                        2 => 19.0,
                        _ => 16.0,
                    };
                    ui.add_space(if *level == 3 { 6.0 } else { 12.0 });
                    let heading = ui.label(RichText::new(text).size(size).strong());
                    if self.jump == Some(i) {
                        // Straight there: an animated scroll through the whole guide is slow.
                        heading.scroll_to_me_animation(
                            Some(Align::TOP),
                            egui::style::ScrollAnimation::none(),
                        );
                        self.jump = None;
                    }
                }
                Block::Paragraph(text) => {
                    ui.add(egui::Label::new(job(ui, text, TEXT)).wrap());
                    ui.add_space(4.0);
                }
                Block::List(items, numbered) => {
                    for (n, text) in items.iter().enumerate() {
                        ui.horizontal_top(|ui| {
                            let marker = if *numbered {
                                format!("{}.", n + 1)
                            } else {
                                "•".to_string()
                            };
                            ui.add_sized([18.0, 0.0], egui::Label::new(marker));
                            ui.add(egui::Label::new(job(ui, text, TEXT)).wrap());
                        });
                    }
                    ui.add_space(4.0);
                }
                Block::Table(rows) => {
                    let columns = rows.first().map_or(1, Vec::len).max(1);
                    let width = (ui.available_width() / columns as f32 - 12.0).max(80.0);
                    egui::Grid::new(("guide-table", i))
                        .striped(true)
                        .num_columns(columns)
                        .show(ui, |ui| {
                            for (r, row) in rows.iter().enumerate() {
                                for cell in row {
                                    let text = if r == 0 {
                                        format!("**{cell}**")
                                    } else {
                                        cell.clone()
                                    };
                                    ui.scope(|ui| {
                                        ui.set_max_width(width);
                                        ui.add(egui::Label::new(job(ui, &text, TEXT)).wrap());
                                    });
                                }
                                ui.end_row();
                            }
                        });
                    ui.add_space(6.0);
                }
                Block::Code(code) => {
                    egui::Frame::group(ui.style())
                        .fill(ui.visuals().extreme_bg_color)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.monospace(code);
                        });
                    ui.add_space(4.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_whole_guide() {
        let blocks = parse(GUIDE);
        let headings = blocks
            .iter()
            .filter(|b| matches!(b, Block::Heading(2, _)))
            .count();
        assert!(headings >= 10, "only {headings} sections");
        // The guide's own contents list is left out; the window has its own.
        assert!(!blocks.iter().any(|b| matches!(b, Block::List(items, _)
            if items.iter().any(|i| i.contains("](#getting-started)")))));
        assert!(blocks.iter().any(|b| matches!(b, Block::Table(_))));
        assert!(blocks.iter().any(|b| matches!(b, Block::Code(_))));
    }

    #[test]
    fn reads_lists_tables_and_paragraphs() {
        let text = "# Title\n\nOne line\nand the next.\n\n- first\n  1952. more\n- second\n\n1. a\n2. b\n\n| A | B |\n|---|---|\n| x \\| y | z |\n";
        assert_eq!(
            parse(text),
            vec![
                Block::Heading(1, "Title".into()),
                Block::Paragraph("One line and the next.".into()),
                Block::List(vec!["first 1952. more".into(), "second".into()], false),
                Block::List(vec!["a".into(), "b".into()], true),
                Block::Table(vec![
                    vec!["A".into(), "B".into()],
                    vec!["x | y".into(), "z".into()],
                ]),
            ]
        );
    }

    #[test]
    fn styles_bold_italic_code_and_links() {
        let plain = Style::default();
        let bold = Style {
            bold: true,
            ..plain
        };
        let code = Style {
            code: true,
            ..plain
        };
        let link = Style {
            link: true,
            ..plain
        };
        assert_eq!(
            spans("A **bold** `x*y` [guide](docs/GUIDE.md)."),
            vec![
                ("A ".to_string(), plain),
                ("bold".to_string(), bold),
                (" ".to_string(), plain),
                ("x*y".to_string(), code),
                (" ".to_string(), plain),
                ("guide".to_string(), link),
                (".".to_string(), plain),
            ]
        );
        let italic = Style {
            italic: true,
            ..plain
        };
        assert_eq!(
            spans("*The Salt Road* and 2 * 3"),
            vec![
                ("The Salt Road".to_string(), italic),
                (" and 2 * 3".to_string(), plain),
            ]
        );
    }
}
