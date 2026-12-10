//! A read-only first window: scenes on the left, the selected scene in the
//! middle, findings on the right.

use std::fs;
use std::path::PathBuf;

use chekhov_core::{check, Finding, Project};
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
        Box::new(|_| Ok(Box::new(App::open(folder)))),
    )
}

struct App {
    folder: PathBuf,
    story: Result<(Project, Vec<Finding>), String>,
    selected: usize,
    /// Only the scene on screen is held in memory.
    text: String,
}

impl App {
    fn open(folder: PathBuf) -> App {
        let mut app = App {
            folder,
            story: Err(String::new()),
            selected: 0,
            text: String::new(),
        };
        app.reload();
        app
    }

    fn reload(&mut self) {
        self.story = Project::load(&self.folder)
            .map(|project| {
                let findings = check(&project);
                (project, findings)
            })
            .map_err(|e| e.to_string());
        self.select(self.selected);
    }

    fn select(&mut self, scene: usize) {
        let Ok((project, _)) = &self.story else {
            return;
        };
        self.selected = scene.min(project.scenes.len().saturating_sub(1));
        self.text = match project.scenes.get(self.selected) {
            Some(scene) => {
                let path = self.folder.join("scenes").join(format!("{}.md", scene.id));
                match fs::read_to_string(path) {
                    Ok(text) => without_header(&text).to_string(),
                    Err(e) => format!("Couldn't read this scene: {e}"),
                }
            }
            None => "This story has no scenes yet.".to_string(),
        };
    }
}

fn without_header(text: &str) -> &str {
    text.strip_prefix("---")
        .and_then(|rest| rest.split_once("\n---"))
        .map_or(text, |(_, body)| body)
        .trim()
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Clicks are acted on after drawing, once the story is no longer borrowed.
        let mut clicked = None;
        let mut reload = false;

        match &self.story {
            Err(message) => {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.heading("Couldn't open this story");
                    ui.label(message);
                    reload = ui.button("Try again").clicked();
                });
            }
            Ok((project, findings)) => {
                egui::Panel::top("title").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading(&project.title);
                        reload = ui.button("Reload").clicked();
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
                    });
                });

                egui::Panel::left("scenes")
                    .default_size(220.0)
                    .show(ui, |ui| {
                        ui.strong("Scenes");
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for (i, scene) in project.scenes.iter().enumerate() {
                                let count = findings.iter().filter(|f| f.scene == i).count();
                                let mut label = format!("{}. {}", i + 1, scene.title);
                                if count > 0 {
                                    label.push_str(&format!("  (! {count})"));
                                }
                                if ui.selectable_label(i == self.selected, label).clicked() {
                                    clicked = Some(i);
                                }
                            }
                        });
                    });

                egui::Panel::right("findings")
                    .default_size(280.0)
                    .show(ui, |ui| {
                        ui.strong(format!("Findings ({})", findings.len()));
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            if findings.is_empty() {
                                ui.label("No continuity problems found.");
                            }
                            for finding in findings {
                                ui.group(|ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(finding.kind.label())
                                            .color(ui.visuals().warn_fg_color),
                                    );
                                    ui.label(&finding.message);
                                    if ui
                                        .link(format!("Go to scene {}", finding.scene + 1))
                                        .clicked()
                                    {
                                        clicked = Some(finding.scene);
                                    }
                                });
                            }
                            for problem in &project.problems {
                                ui.label(format!("{}: {}", problem.file, problem.message));
                            }
                        });
                    });

                egui::CentralPanel::default().show(ui, |ui| {
                    if let Some(scene) = project.scenes.get(self.selected) {
                        ui.heading(&scene.title);
                        ui.separator();
                    }
                    egui::ScrollArea::vertical()
                        .id_salt(self.selected)
                        .show(ui, |ui| ui.label(&self.text));
                });
            }
        }

        if reload {
            self.reload();
        }
        if let Some(scene) = clicked {
            self.select(scene);
        }
    }
}
