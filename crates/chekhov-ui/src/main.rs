//! The window: scenes on the left, an editor in the middle, findings on the right.

mod editor;
mod start;

use std::path::PathBuf;

use chekhov_core::Direction;
use editor::{Editor, AUTOSAVE_AFTER};
use eframe::egui::{self, RichText};
use start::Start;

fn main() -> eframe::Result {
    // With a folder, open it straight away; without, show the start screen.
    let folder = std::env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Chekhov",
        options,
        Box::new(|_| {
            let mut app = App {
                editor: None,
                start: Start::new(),
                characters_tab: false,
                new_name: String::new(),
                new_title: String::new(),
            };
            if let Some(folder) = folder {
                app.open(folder);
            }
            Ok(Box::new(app))
        }),
    )
}

struct App {
    /// The open story, or `None` on the start screen.
    editor: Option<Editor>,
    start: Start,
    /// Which list is showing on the left.
    characters_tab: bool,
    /// What has been typed into the "new character" box.
    new_name: String,
    /// What has been typed into the "new scene" box.
    new_title: String,
}

/// Buttons and links are acted on after drawing, once nothing is borrowed.
enum Action {
    /// Back to the start screen.
    Close,
    Select(usize),
    SelectCharacter(String),
    ShowScenes,
    ShowCharacters,
    AddCharacter,
    AddScene,
    Move(Direction),
    Delete,
    UndoDelete,
    Save,
    Refresh,
    KeepMine,
    TakeTheirs,
    /// A finding id, and whether to hide it.
    Dismiss(String, bool),
}

impl App {
    fn open(&mut self, folder: PathBuf) {
        self.start.remember(&folder);
        self.editor = Some(Editor::open(folder));
        self.characters_tab = false;
        self.new_name.clear();
        self.new_title.clear();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let Some(editor) = &mut self.editor else {
            if let Some(folder) = self.start.show(ui) {
                self.open(folder);
            }
            return;
        };
        let mut close = false;
        let characters_tab = self.characters_tab;
        let new_name = &mut self.new_name;
        let new_title = &mut self.new_title;
        let mut action = None;

        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            action = Some(Action::Save);
        }
        // Coming back to the window: another editor may have changed things.
        let refocused = ui.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::WindowFocused(true)))
        });
        if refocused {
            editor.refresh();
        }

        let unsaved = editor.unsaved();
        let Some((project, findings)) = &editor.story else {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.heading("Couldn't open this story");
                ui.label(editor.error.as_deref().unwrap_or_default());
                if ui.button("Try again").clicked() {
                    action = Some(Action::Refresh);
                }
                if ui.button("Back to stories").clicked() {
                    action = Some(Action::Close);
                }
            });
            match action {
                Some(Action::Close) => self.editor = None,
                Some(_) => editor.refresh(),
                None => {}
            }
            return;
        };

        egui::Panel::top("title").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Stories").clicked() {
                    action = Some(Action::Close);
                }
                ui.heading(&project.title);
                if ui.button("Reload").clicked() {
                    action = Some(Action::Refresh);
                }
                // Words, not icons: the built-in font lacks the theme symbols.
                let dark = ui.visuals().dark_mode;
                let label = if dark { "Light mode" } else { "Dark mode" };
                if ui.button(label).clicked() {
                    ui.ctx().set_theme(if dark {
                        egui::Theme::Light
                    } else {
                        egui::Theme::Dark
                    });
                }
                ui.weak(if unsaved { "Not saved yet" } else { "Saved" });
            });
            if editor.conflict {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    "Another program changed this file while you were editing it.",
                );
                ui.horizontal(|ui| {
                    if ui.button("Keep mine").clicked() {
                        action = Some(Action::KeepMine);
                    }
                    if ui.button("Use the other version").clicked() {
                        action = Some(Action::TakeTheirs);
                    }
                    ui.weak("Whichever you don't pick is saved in the backups.");
                });
            }
            if let Some(error) = &editor.error {
                ui.colored_label(ui.visuals().warn_fg_color, error);
            }
            if let Some(deleted) = &editor.deleted {
                ui.horizontal(|ui| {
                    ui.label(format!("Deleted \"{}\".", deleted.title));
                    if ui.button("Undo").clicked() {
                        action = Some(Action::UndoDelete);
                    }
                });
            }
        });

        let (dismissed, active): (Vec<_>, Vec<_>) = findings
            .iter()
            .partition(|f| project.dismissed.contains(&f.id));

        egui::Panel::left("scenes")
            .default_size(220.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.selectable_label(!characters_tab, "Scenes").clicked() {
                        action = Some(Action::ShowScenes);
                    }
                    if ui.selectable_label(characters_tab, "Characters").clicked() {
                        action = Some(Action::ShowCharacters);
                    }
                });
                ui.separator();
                if characters_tab {
                    if add_box(ui, new_name, "New character") {
                        action = Some(Action::AddCharacter);
                    }
                } else if add_box(ui, new_title, "New scene title") {
                    action = Some(Action::AddScene);
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if characters_tab {
                        for character in &project.characters {
                            let open = editor.character.as_ref() == Some(&character.id);
                            if ui.selectable_label(open, &character.name).clicked() {
                                action = Some(Action::SelectCharacter(character.id.clone()));
                            }
                        }
                    } else {
                        let mut chapter = None;
                        for (i, scene) in project.scenes.iter().enumerate() {
                            // A heading wherever the chapter changes.
                            if scene.chapter != chapter {
                                chapter.clone_from(&scene.chapter);
                                if let Some(name) = &chapter {
                                    ui.add_space(4.0);
                                    ui.strong(name);
                                }
                            }
                            let count = active.iter().filter(|f| f.scene == i).count();
                            let mut label = format!("{}. {}", i + 1, scene.title);
                            if count > 0 {
                                label.push_str(&format!("  (! {count})"));
                            }
                            let open = editor.character.is_none() && i == editor.selected;
                            if ui.selectable_label(open, label).clicked() {
                                action = Some(Action::Select(i));
                            }
                        }
                    }
                });
            });

        egui::Panel::right("findings")
            .default_size(280.0)
            .show(ui, |ui| {
                ui.strong(format!("Findings ({})", active.len()));
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if active.is_empty() {
                        ui.label("No continuity problems found.");
                    }
                    for finding in &active {
                        ui.group(|ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(finding.kind.label())
                                    .color(ui.visuals().warn_fg_color),
                            );
                            ui.label(&finding.message);
                            ui.horizontal(|ui| {
                                let link = format!("Go to scene {}", finding.scene + 1);
                                if ui.link(link).clicked() {
                                    action = Some(Action::Select(finding.scene));
                                }
                                if ui.button("Dismiss").clicked() {
                                    action = Some(Action::Dismiss(finding.id.clone(), true));
                                }
                            });
                        });
                    }
                    for problem in &project.problems {
                        ui.label(format!("{}: {}", problem.file, problem.message));
                    }
                    if !dismissed.is_empty() {
                        ui.separator();
                        // A fixed id, so it stays open as the count changes.
                        egui::CollapsingHeader::new(format!("Dismissed ({})", dismissed.len()))
                            .id_salt("dismissed")
                            .show(ui, |ui| {
                                for finding in &dismissed {
                                    ui.weak(finding.kind.label());
                                    ui.weak(&finding.message);
                                    if ui.button("Restore").clicked() {
                                        action = Some(Action::Dismiss(finding.id.clone(), false));
                                    }
                                    ui.add_space(6.0);
                                }
                            });
                    }
                });
            });

        let character = editor
            .character
            .as_ref()
            .and_then(|id| project.characters.iter().find(|c| &c.id == id));
        // The file being edited: a name for the heading, and a key that gives
        // each file its own scroll position and undo history.
        let open = if characters_tab {
            character.map(|c| (c.name.as_str(), ("character", &c.id)))
        } else {
            project
                .scenes
                .get(editor.selected)
                .filter(|_| editor.character.is_none())
                .map(|s| (s.title.as_str(), ("scene", &s.id)))
        };
        let open = open.filter(|_| editor.has_file());
        let position = (editor.selected, project.scenes.len());

        let mut typed = false;
        let text = &mut editor.text;
        egui::CentralPanel::default().show(ui, |ui| {
            let Some((heading, key)) = open else {
                ui.label(if characters_tab {
                    "Pick a character on the left, or add one."
                } else {
                    "There's no scene to edit."
                });
                return;
            };
            ui.heading(heading);
            if !characters_tab {
                let (index, count) = position;
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(index > 0, egui::Button::new("Move up"))
                        .clicked()
                    {
                        action = Some(Action::Move(Direction::Up));
                    }
                    if ui
                        .add_enabled(index + 1 < count, egui::Button::new("Move down"))
                        .clicked()
                    {
                        action = Some(Action::Move(Direction::Down));
                    }
                    if ui.button("Delete scene").clicked() {
                        action = Some(Action::Delete);
                    }
                });
            }
            if let Some(character) = character {
                ui.horizontal_wrapped(|ui| {
                    let scenes = project.scenes_with(&character.name);
                    ui.label(if scenes.is_empty() {
                        "Not in any scene yet."
                    } else {
                        "In scenes:"
                    });
                    for i in scenes {
                        if ui.link((i + 1).to_string()).clicked() {
                            action = Some(Action::Select(i));
                        }
                    }
                });
                ui.weak("List what they know before the story starts after \"knows:\".");
            }
            ui.separator();
            egui::ScrollArea::vertical().id_salt(key).show(ui, |ui| {
                let response = ui.add(
                    egui::TextEdit::multiline(text)
                        .id_salt(key)
                        .desired_width(f32::INFINITY)
                        .desired_rows(24),
                );
                typed = response.changed();
            });
        });

        if typed {
            editor.typed();
        }
        match action {
            // Only leave once everything is saved.
            Some(Action::Close) => close = editor.save(),
            Some(Action::Select(scene)) => {
                editor.select(scene);
                // Stay on the character if it couldn't be saved.
                self.characters_tab = editor.character.is_some();
            }
            Some(Action::SelectCharacter(id)) => editor.select_character(&id),
            Some(Action::ShowScenes) => {
                editor.select(editor.selected);
                self.characters_tab = editor.character.is_some();
            }
            Some(Action::ShowCharacters) => {
                self.characters_tab = true;
                let first = editor
                    .story
                    .as_ref()
                    .and_then(|(p, _)| p.characters.first())
                    .map(|c| c.id.clone());
                if let (None, Some(id)) = (&editor.character, first) {
                    editor.select_character(&id);
                }
            }
            Some(Action::Move(direction)) => editor.move_scene(direction),
            Some(Action::Delete) => editor.delete_scene(),
            Some(Action::UndoDelete) => {
                editor.undo_delete();
                self.characters_tab = editor.character.is_some();
            }
            Some(Action::AddScene) => {
                if editor.add_scene(new_title) {
                    new_title.clear();
                }
            }
            Some(Action::AddCharacter) => {
                if editor.add_character(new_name) {
                    new_name.clear();
                }
            }
            Some(Action::Save) => {
                editor.save();
            }
            Some(Action::Refresh) => editor.refresh(),
            Some(Action::KeepMine) => editor.keep_mine(),
            Some(Action::TakeTheirs) => editor.take_theirs(),
            Some(Action::Dismiss(id, hide)) => editor.set_dismissed(&id, hide),
            None => {}
        }

        editor.autosave();
        if editor.unsaved() {
            // Wake up for the autosave even if nothing else happens.
            ui.ctx().request_repaint_after(AUTOSAVE_AFTER);
        }
        // Closing saves first. If that fails, stay open so nothing is lost.
        if ui.input(|i| i.viewport().close_requested()) && !editor.save() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        if close {
            self.editor = None;
        }
    }
}

/// A text box with an Add button. True when the writer presses it or Enter.
fn add_box(ui: &mut egui::Ui, text: &mut String, hint: &str) -> bool {
    ui.horizontal(|ui| {
        let field = ui.add(
            egui::TextEdit::singleline(text)
                .hint_text(hint)
                .desired_width(140.0),
        );
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.button("Add").clicked() || enter
    })
    .inner
}
