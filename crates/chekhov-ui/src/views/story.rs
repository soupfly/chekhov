//! Who knows what, which setups pay off, and how the plot threads run.

use chekhov_core::analysis::{self, Mind};
use chekhov_core::Project;
use eframe::egui::{self, RichText};

use crate::editor::Story;
use crate::widgets::color_of;
use crate::Action;

#[derive(Default)]
pub struct State {
    fact: Option<String>,
    /// Show every fact as the reader sees it.
    mystery: bool,
    /// The fact being renamed, and the new name so far.
    rename: (String, String),
}

/// One square of a knowledge grid: always words, so it reads without color.
fn square(ui: &mut egui::Ui, cell: analysis::Cell, reader: bool) -> egui::Response {
    let state = match cell.mind {
        Mind::Unaware => "·",
        Mind::Suspects => "suspects",
        Mind::WronglyBelieves => "wrong",
        Mind::Knows if cell.changes && !reader => "learns",
        Mind::Knows if cell.changes => "finds out",
        Mind::Knows => "knows",
    };
    let mut text = RichText::new(state);
    if cell.leak {
        text = RichText::new("LEAK!")
            .strong()
            .color(ui.visuals().error_fg_color);
    } else if cell.acts {
        text = RichText::new("acts").strong();
    } else if cell.lies {
        text = RichText::new("lies").strong();
    } else if cell.changes {
        text = text.strong();
    } else {
        text = text.weak();
    }
    ui.add(egui::Button::new(text).frame(cell.changes || cell.acts || cell.lies))
}

fn header(ui: &mut egui::Ui, project: &Project, actions: &mut Vec<Action>) {
    ui.strong("");
    for (i, scene) in project.scenes.iter().enumerate() {
        if ui
            .link((i + 1).to_string())
            .on_hover_text(&scene.title)
            .clicked()
        {
            actions.push(Action::OpenScene(i));
        }
    }
    ui.end_row();
}

pub fn knowledge(ui: &mut egui::Ui, story: &Story, state: &mut State, actions: &mut Vec<Action>) {
    let (project, _) = &**story;
    egui::CentralPanel::default().show(ui, |ui| {
        let facts = analysis::facts(project);
        if facts.is_empty() {
            ui.label("No facts yet. In a scene, open \"What changes here?\" and record who learns something.");
            return;
        }
        if !state.fact.as_ref().is_some_and(|f| facts.contains(f)) {
            state.fact = facts.first().cloned();
        }
        let fact = state.fact.clone().unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut state.mystery, false, "One fact");
            ui.selectable_value(&mut state.mystery, true, "What the reader knows");
            if !state.mystery {
                egui::ComboBox::from_id_salt("fact")
                    .selected_text(&fact)
                    .show_ui(ui, |ui| {
                        for f in &facts {
                            ui.selectable_value(&mut state.fact, Some(f.clone()), f);
                        }
                    });
            }
        });
        if !state.mystery {
            if state.rename.0 != fact {
                state.rename = (fact.clone(), String::new());
            }
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.rename.1)
                        .hint_text("New name")
                        .desired_width(140.0),
                );
                let new = state.rename.1.trim().to_string();
                if ui
                    .add_enabled(!new.is_empty(), egui::Button::new("Rename this fact"))
                    .on_hover_text("Using another fact's name makes the two one")
                    .clicked()
                {
                    let old = fact.clone();
                    state.fact = Some(new.clone());
                    state.rename.1.clear();
                    actions.push(Action::Change(Box::new(move |root| {
                        chekhov_core::rename_fact(root, &old, &new)
                            .map(|done| super::write::renamed(&old, &new, &done))
                            .map_err(|e| format!("Couldn't rename: {e}"))
                    })));
                }
            });
        }
        ui.weak("Columns are scenes. The reader goes by the order of the pages; characters go by when things happen.");
        ui.separator();
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            egui::Grid::new("knowledge")
                .striped(true)
                .show(ui, |ui| {
                    header(ui, project, actions);
                    if state.mystery {
                        for f in &facts {
                            ui.strong(f);
                            let rows = analysis::knowledge(project, f);
                            for (i, &cell) in rows[0].cells.iter().enumerate() {
                                if square(ui, cell, true).clicked() {
                                    actions.push(Action::OpenScene(i));
                                }
                            }
                            ui.end_row();
                        }
                    } else {
                        for row in analysis::knowledge(project, &fact) {
                            let reader = row.who == analysis::READER;
                            ui.strong(if reader { "The reader" } else { &row.who });
                            for (i, &cell) in row.cells.iter().enumerate() {
                                if square(ui, cell, reader).clicked() {
                                    actions.push(Action::OpenScene(i));
                                }
                            }
                            ui.end_row();
                        }
                    }
                });
            if !state.mystery {
                ui.add_space(10.0);
                ui.strong(format!("Everything that touches \"{fact}\""));
                for (i, why) in analysis::ripple(project, analysis::Subject::Fact(&fact)) {
                    ui.horizontal(|ui| {
                        if ui.link(format!("Scene {}", i + 1)).clicked() {
                            actions.push(Action::OpenScene(i));
                        }
                        ui.label(why);
                    });
                }
            }
        });
    });
}

pub fn threads(ui: &mut egui::Ui, story: &Story, actions: &mut Vec<Action>) {
    let (project, _) = &**story;
    egui::CentralPanel::default().show(ui, |ui| {
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            ui.heading("Setups and payoffs");
            let setups = analysis::setups(project);
            if setups.is_empty() {
                ui.label("None yet. Tag a scene with @plants [[something]] and later @pays-off [[something]].");
            }
            egui::Grid::new("setups").striped(true).show(ui, |ui| {
                for setup in &setups {
                    ui.strong(&setup.name);
                    ui.label(match (setup.planted.is_empty(), setup.paid.is_empty()) {
                        (false, false) => "paid off",
                        (false, true) => "still open",
                        _ => "no setup",
                    });
                    for (label, scenes) in [
                        ("set up in", &setup.planted),
                        ("paid off in", &setup.paid),
                    ] {
                        // In a table, so these must stay on one line.
                        ui.horizontal(|ui| {
                            if !scenes.is_empty() {
                                ui.label(label);
                            }
                            for &i in scenes {
                                if ui.link((i + 1).to_string()).clicked() {
                                    actions.push(Action::OpenScene(i));
                                }
                            }
                        });
                    }
                    ui.end_row();
                }
            });

            ui.add_space(16.0);
            ui.heading("Plot threads");
            let threads = analysis::threads(project);
            if threads.is_empty() {
                ui.label("None yet. Give scenes a \"Plot threads\" entry on their card.");
                return;
            }
            egui::Grid::new("threads").spacing([3.0, 6.0]).show(ui, |ui| {
                header(ui, project, actions);
                for thread in &threads {
                    ui.strong(&thread.name);
                    let fill = color_of(&thread.name, ui.visuals().dark_mode);
                    for (i, scene) in project.scenes.iter().enumerate() {
                        if thread.scenes.contains(&i) {
                            let button = egui::Button::new("■").fill(fill);
                            if ui.add(button).on_hover_text(&scene.title).clicked() {
                                actions.push(Action::OpenScene(i));
                            }
                        } else {
                            ui.weak("·");
                        }
                    }
                    ui.end_row();
                }
            });
            for thread in &threads {
                for note in &thread.notes {
                    ui.label(format!("{}: {note}", thread.name));
                }
            }
        });
    });
}
