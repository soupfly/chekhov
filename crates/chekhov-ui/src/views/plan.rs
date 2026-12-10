//! Outline, board and timeline: three ways to see the scenes.

use chekhov_core::analysis;
use chekhov_core::{ideas, remove_idea, Folder, Scene};
use eframe::egui::{self, RichText};

use crate::editor::Story;
use crate::widgets::{add_box, color_of, count, place_name};
use crate::Action;

#[derive(Default)]
pub struct State {
    pub new_title: String,
    filter: String,
    idea: String,
    /// Timeline in the order things happen, rather than the order they're read.
    reading_order: bool,
    lanes: bool,
    /// Only this point of view on the timeline.
    pov: Option<String>,
}

pub fn outline(ui: &mut egui::Ui, story: &Story, state: &mut State, actions: &mut Vec<Action>) {
    let (project, findings) = &**story;
    egui::CentralPanel::default().show(ui, |ui| {
        let words: usize = project.scenes.iter().map(|s| s.words).sum();
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!(
                "{}, {words} words",
                count(project.scenes.len(), "scene")
            ));
            ui.add(
                egui::TextEdit::singleline(&mut state.filter)
                    .hint_text("Filter: pov:Mara status:draft")
                    .desired_width(200.0),
            );
        });
        if let Some(title) = add_box(ui, &mut state.new_title, "New scene title", "Add", false) {
            actions.push(Action::Add(Folder::Scenes, title));
        }
        ui.separator();
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            egui::Grid::new("outline")
                .striped(true)
                .spacing([14.0, 6.0])
                .show(ui, |ui| {
                    for heading in ["#", "Scene", "POV", "Status", "Words", "!", "Summary"] {
                        ui.strong(heading);
                    }
                    ui.end_row();
                    let mut chapter = None;
                    for (i, scene) in project.scenes.iter().enumerate() {
                        if !analysis::matches(scene, &state.filter) {
                            continue;
                        }
                        if scene.chapter != chapter {
                            chapter.clone_from(&scene.chapter);
                            if let Some(name) = &chapter {
                                ui.label("");
                                ui.strong(name);
                                ui.end_row();
                            }
                        }
                        ui.label((i + 1).to_string());
                        if ui.link(&scene.title).clicked() {
                            actions.push(Action::OpenScene(i));
                        }
                        ui.label(scene.pov.as_deref().unwrap_or(""));
                        ui.label(scene.field("status"));
                        ui.label(scene.words.to_string());
                        let open = findings
                            .iter()
                            .filter(|f| f.scene == i && !project.dismissed.contains(&f.id))
                            .count();
                        ui.label(if open > 0 {
                            open.to_string()
                        } else {
                            String::new()
                        });
                        ui.label(scene.field("summary"));
                        ui.end_row();
                    }
                });
        });
    });
}

/// Index cards colored by point of view, with the idea parking lot beside them.
pub fn board(ui: &mut egui::Ui, story: &Story, state: &mut State, actions: &mut Vec<Action>) {
    let (project, _) = &**story;
    egui::Panel::left("ideas")
        .default_size(200.0)
        .show(ui, |ui| {
            ui.strong("Idea parking lot");
            if let Some(idea) = add_box(ui, &mut state.idea, "An idea", "Park", false) {
                state.idea.clear();
                actions.push(Action::Idea(idea));
            }
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    for idea in ideas(&project.root) {
                        ui.group(|ui| {
                            ui.set_width(ui.available_width());
                            ui.label(&idea);
                            ui.horizontal(|ui| {
                                if ui.small_button("Make a scene").clicked() {
                                    let idea = idea.clone();
                                    actions.push(Action::Change(Box::new(move |root| {
                                        scene_from_idea(root, &idea)
                                    })));
                                }
                                if ui.small_button("Remove").clicked() {
                                    let idea = idea.clone();
                                    actions.push(Action::Change(Box::new(move |root| {
                                        remove_idea(root, &idea)
                                            .map(|()| String::new())
                                            .map_err(|e| e.to_string())
                                    })));
                                }
                            });
                        });
                    }
                });
        });
    egui::CentralPanel::default().show(ui, |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                // As many cards across as fit.
                let across = ((ui.available_width() / (CARD + 24.0)) as usize).max(1);
                for (row, scenes) in project.scenes.chunks(across).enumerate() {
                    ui.horizontal_top(|ui| {
                        for (n, scene) in scenes.iter().enumerate() {
                            card(ui, story, row * across + n, scene, actions);
                        }
                    });
                }
            });
    });
}

const CARD: f32 = 170.0;

fn scene_from_idea(root: &std::path::Path, idea: &str) -> Result<String, String> {
    let title: String = idea.chars().take(60).collect();
    let fail = |e: &dyn std::fmt::Display| format!("Couldn't make the scene: {e}");
    let id = chekhov_core::add_scene(root, &title).map_err(|e| fail(&e))?;
    let (mut file, text) = chekhov_core::TextFile::scene(root, &id).map_err(|e| fail(&e))?;
    let text = chekhov_core::set_value(&text, "summary", idea).map_err(|e| fail(&e))?;
    file.save(&text).map_err(|e| fail(&e))?;
    remove_idea(root, idea).map_err(|e| fail(&e))?;
    Ok("Added it as the last scene.".to_string())
}

fn card(ui: &mut egui::Ui, story: &Story, i: usize, scene: &Scene, actions: &mut Vec<Action>) {
    let (project, _) = &**story;
    let pov = scene.pov.as_deref().unwrap_or("");
    let fill = if pov.is_empty() {
        ui.visuals().faint_bg_color
    } else {
        color_of(pov, ui.visuals().dark_mode)
    };
    egui::Frame::group(ui.style()).fill(fill).show(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_width(CARD);
            ui.set_min_height(100.0);
            if ui
                .link(RichText::new(format!("{}. {}", i + 1, scene.title)).strong())
                .clicked()
            {
                actions.push(Action::OpenScene(i));
            }
            if !pov.is_empty() {
                ui.small(format!("POV: {pov}"));
            }
            if let Some(place) = &scene.place {
                ui.small(format!("At {}", place_name(project, place)));
            }
            let summary = scene.field("summary");
            if !summary.is_empty() {
                ui.label(summary);
            }
            if !scene.threads.is_empty() {
                ui.small(format!("Threads: {}", scene.threads.join(", ")));
            }
        });
    });
}

pub fn timeline(ui: &mut egui::Ui, story: &Story, state: &mut State, actions: &mut Vec<Action>) {
    let (project, _) = &**story;
    egui::CentralPanel::default().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut state.lanes, false, "One line");
            ui.selectable_value(&mut state.lanes, true, "A lane per character");
            ui.separator();
            ui.selectable_value(&mut state.reading_order, false, "Order things happen");
            ui.selectable_value(&mut state.reading_order, true, "Order they're read");
            ui.separator();
            egui::ComboBox::from_id_salt("timeline-pov")
                .selected_text(state.pov.as_deref().unwrap_or("Every point of view"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut state.pov, None, "Every point of view");
                    for (name, ..) in
                        analysis::balance(project, |s| s.pov.as_deref().unwrap_or_default())
                    {
                        ui.selectable_value(&mut state.pov, Some(name.clone()), name);
                    }
                });
        });
        ui.separator();

        let mut order: Vec<usize> = (0..project.scenes.len())
            .filter(|&i| state.pov.is_none() || project.scenes[i].pov == state.pov)
            .collect();
        if !state.reading_order {
            order.sort_by_key(|&i| {
                let s = &project.scenes[i];
                (s.day, s.minute, i)
            });
        }
        let when = |s: &Scene| {
            let when = s.field("when");
            if when.is_empty() {
                "no time given".to_string()
            } else {
                when.to_string()
            }
        };

        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            if !state.lanes {
                egui::Grid::new("line").striped(true).show(ui, |ui| {
                    for &i in &order {
                        let scene = &project.scenes[i];
                        ui.label(when(scene));
                        if ui.link(format!("{}. {}", i + 1, scene.title)).clicked() {
                            actions.push(Action::OpenScene(i));
                        }
                        ui.label(
                            scene
                                .place
                                .as_deref()
                                .map_or("", |p| place_name(project, p)),
                        );
                        ui.weak(scene.present.join(", "));
                        ui.end_row();
                    }
                });
                return;
            }
            let mut people: Vec<String> = Vec::new();
            for &i in &order {
                for who in &project.scenes[i].present {
                    if !people.iter().any(|p| p.eq_ignore_ascii_case(who)) {
                        people.push(who.clone());
                    }
                }
            }
            if people.is_empty() {
                ui.label("List who's in each scene, and their lanes appear here.");
                return;
            }
            egui::Grid::new("lanes").striped(true).show(ui, |ui| {
                ui.strong("");
                for &i in &order {
                    ui.vertical(|ui| {
                        ui.strong(format!("Scene {}", i + 1));
                        ui.small(when(&project.scenes[i]));
                    });
                }
                ui.end_row();
                for who in &people {
                    ui.strong(who);
                    for &i in &order {
                        let scene = &project.scenes[i];
                        if scene.present.iter().any(|p| p.eq_ignore_ascii_case(who)) {
                            let place = scene
                                .place
                                .as_deref()
                                .map_or("here", |p| place_name(project, p));
                            if ui.button(place).on_hover_text(&scene.title).clicked() {
                                actions.push(Action::OpenScene(i));
                            }
                        } else {
                            ui.weak("·");
                        }
                    }
                    ui.end_row();
                }
            });
        });
    });
}
