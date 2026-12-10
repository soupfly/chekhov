//! The window: scenes on the left, an editor in the middle, findings on the right.

mod editor;

use std::path::PathBuf;

use editor::{Editor, AUTOSAVE_AFTER};
use eframe::egui::{self, RichText};

fn main() -> eframe::Result {
    let folder = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Chekhov",
        options,
        Box::new(|_| Ok(Box::new(App(Editor::open(folder))))),
    )
}

struct App(Editor);

/// Buttons and links are acted on after drawing, once nothing is borrowed.
enum Action {
    Select(usize),
    Save,
    Refresh,
    KeepMine,
    TakeTheirs,
    /// A finding id, and whether to hide it.
    Dismiss(String, bool),
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let editor = &mut self.0;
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
            });
            if action.is_some() {
                editor.refresh();
            }
            return;
        };

        egui::Panel::top("title").show(ui, |ui| {
            ui.horizontal(|ui| {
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
                    "Another program changed this scene while you were editing it.",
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
        });

        let (dismissed, active): (Vec<_>, Vec<_>) = findings
            .iter()
            .partition(|f| project.dismissed.contains(&f.id));

        egui::Panel::left("scenes")
            .default_size(220.0)
            .show(ui, |ui| {
                ui.strong("Scenes");
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, scene) in project.scenes.iter().enumerate() {
                        let count = active.iter().filter(|f| f.scene == i).count();
                        let mut label = format!("{}. {}", i + 1, scene.title);
                        if count > 0 {
                            label.push_str(&format!("  (! {count})"));
                        }
                        if ui.selectable_label(i == editor.selected, label).clicked() {
                            action = Some(Action::Select(i));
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

        let scene = project.scenes.get(editor.selected);
        let mut typed = false;
        let has_scene = editor.has_scene();
        let text = &mut editor.text;
        egui::CentralPanel::default().show(ui, |ui| {
            let Some(scene) = scene.filter(|_| has_scene) else {
                ui.label("There's no scene to edit.");
                return;
            };
            ui.heading(&scene.title);
            ui.separator();
            // Each scene gets its own scroll position and undo history.
            egui::ScrollArea::vertical()
                .id_salt(&scene.id)
                .show(ui, |ui| {
                    let response = ui.add(
                        egui::TextEdit::multiline(text)
                            .id_salt(&scene.id)
                            .desired_width(f32::INFINITY)
                            .desired_rows(28),
                    );
                    typed = response.changed();
                });
        });

        if typed {
            editor.typed();
        }
        match action {
            Some(Action::Select(scene)) => editor.select(scene),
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
    }
}
