//! The findings panel, always on the right.

use std::collections::HashMap;

use eframe::egui::{self, RichText};

use crate::editor::Story;
use crate::Action;

#[derive(Default)]
pub struct State {
    /// Reasons being typed, by finding id.
    reasons: HashMap<String, String>,
}

pub fn panel(ui: &mut egui::Ui, story: &Story, state: &mut State, actions: &mut Vec<Action>) {
    let (project, findings) = &**story;
    let (dismissed, active): (Vec<_>, Vec<_>) = findings
        .iter()
        .partition(|f| project.dismissed.contains(&f.id));

    egui::Panel::right("findings")
        .default_size(260.0)
        .show(ui, |ui| {
            ui.strong(format!("Findings ({})", active.len()));
            let mut patterns = project.settings.pattern_checks;
            if ui
                .checkbox(&mut patterns, "Also look for name slips")
                .on_hover_text(
                    "Misspelled names, and characters named in a scene but not listed in it",
                )
                .changed()
            {
                let value = if patterns { "true" } else { "" };
                actions.push(Action::Change(Box::new(move |root| {
                    chekhov_core::set_setting(root, "pattern_checks", value)
                        .map(|()| String::new())
                        .map_err(|e| format!("Couldn't change that: {e}"))
                })));
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                if active.is_empty() {
                    ui.label("No continuity problems found.");
                }
                for finding in &active {
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        let mut label = finding.kind.label().to_string();
                        if finding.kind.is_hint() {
                            label.push_str(" (a guess)");
                        }
                        ui.label(RichText::new(label).color(ui.visuals().warn_fg_color));
                        ui.label(&finding.message);
                        ui.horizontal(|ui| {
                            let link = format!("Go to scene {}", finding.scene + 1);
                            if ui.link(link).clicked() {
                                actions.push(Action::OpenScene(finding.scene));
                            }
                            if ui.button("Dismiss").clicked() {
                                actions.push(Action::Dismiss(finding.id.clone(), true));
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
                                let saved = project.reasons.get(&finding.id);
                                let reason = state
                                    .reasons
                                    .entry(finding.id.clone())
                                    .or_insert_with(|| saved.cloned().unwrap_or_default());
                                let field = ui.add(
                                    egui::TextEdit::singleline(reason)
                                        .hint_text("Why it's fine (optional)"),
                                );
                                if field.lost_focus()
                                    && saved.map_or("", String::as_str) != reason.trim()
                                {
                                    actions.push(Action::Reason(
                                        finding.id.clone(),
                                        reason.trim().to_string(),
                                    ));
                                }
                                if ui.button("Restore").clicked() {
                                    actions.push(Action::Dismiss(finding.id.clone(), false));
                                }
                                ui.add_space(6.0);
                            }
                        });
                }
            });
        });
}
