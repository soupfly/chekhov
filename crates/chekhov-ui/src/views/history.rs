//! Snapshots, what-if branches, what a change would touch, and the to-do list
//! for revising.

use std::path::{Path, PathBuf};

use chekhov_core::analysis::{self, Subject};
use chekhov_core::{
    branches, changes, check, create_branch, discard_branch, line_diff, merge_branch,
    restore_snapshot, revision_list, snapshots, take_snapshot, Change, ChangeKind, Project,
};
use eframe::egui::{self, RichText};

use crate::editor::Story;
use crate::widgets::add_box;
use crate::Action;

#[derive(Clone, Copy, Default, PartialEq)]
enum Part {
    #[default]
    Snapshots,
    Branches,
    Ripple,
    Revision,
}

struct Comparison {
    title: String,
    old: PathBuf,
    new: PathBuf,
    changes: Vec<Change>,
    /// Problems the newer one has and the older doesn't, and the reverse.
    new_problems: Vec<String>,
    fixed: Vec<String>,
    file: Option<(String, Vec<(char, String)>)>,
}

#[derive(Default)]
pub struct State {
    part: Part,
    name: String,
    comparing: Option<Comparison>,
    /// A snapshot waiting for a second click.
    confirm: Option<PathBuf>,
    scene: usize,
}

/// The story a branch was made from, if this is a branch.
fn main_story(root: &Path) -> Option<&Path> {
    root.ancestors()
        .find(|a| a.file_name().is_some_and(|n| n == ".chekhov"))
        .and_then(Path::parent)
}

pub fn show(ui: &mut egui::Ui, story: &Story, state: &mut State, actions: &mut Vec<Action>) {
    let (project, findings) = &**story;
    egui::CentralPanel::default().show(ui, |ui| {
        if let Some(home) = main_story(&project.root) {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(ui.visuals().warn_fg_color, "You're working in a branch.");
                if ui.button("Back to the main story").clicked() {
                    actions.push(Action::OpenStory(home.to_path_buf()));
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            for (part, label) in [
                (Part::Snapshots, "Snapshots"),
                (Part::Branches, "What-if branches"),
                (Part::Ripple, "What depends on a scene"),
                (Part::Revision, "Revision list"),
            ] {
                if ui.selectable_value(&mut state.part, part, label).clicked() {
                    state.comparing = None;
                }
            }
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| match state.part {
                Part::Snapshots => saved(ui, &project.root, state, actions),
                Part::Branches => whatifs(ui, project, state, actions),
                Part::Ripple => ripple(ui, project, state, actions),
                Part::Revision => {
                    let tasks = revision_list(project, findings);
                    if tasks.is_empty() {
                        ui.label("Nothing on the list.");
                    }
                    ui.weak("Open findings, lines starting TODO or %% in your scenes, and readers' comments.");
                    for task in tasks {
                        ui.horizontal_wrapped(|ui| {
                            match task.scene {
                                Some(i) => {
                                    if ui.link(format!("Scene {}", i + 1)).clicked() {
                                        actions.push(Action::OpenScene(i));
                                    }
                                }
                                None => {
                                    ui.weak("Story");
                                }
                            }
                            ui.weak(task.source);
                            ui.label(task.text);
                        });
                    }
                }
            });
    });
}

fn compare(title: String, old: PathBuf, new: PathBuf) -> Option<Comparison> {
    let problems = |root: &Path| -> Vec<(String, String)> {
        Project::load(root).map_or_else(
            |_| Vec::new(),
            |p| {
                check(&p)
                    .into_iter()
                    .map(|f| (f.id, format!("{}: {}", f.kind.label(), f.message)))
                    .collect()
            },
        )
    };
    let (before, after) = (problems(&old), problems(&new));
    let only = |a: &[(String, String)], b: &[(String, String)]| {
        a.iter()
            .filter(|(id, _)| !b.iter().any(|(other, _)| other == id))
            .map(|(_, text)| text.clone())
            .collect()
    };
    Some(Comparison {
        changes: changes(&old, &new).ok()?,
        new_problems: only(&after, &before),
        fixed: only(&before, &after),
        title,
        old,
        new,
        file: None,
    })
}

fn comparison(ui: &mut egui::Ui, comparing: &mut Comparison) {
    ui.separator();
    ui.strong(&comparing.title);
    if comparing.changes.is_empty() {
        ui.label("No differences.");
    }
    for change in &comparing.changes {
        let what = match change.kind {
            ChangeKind::Added => "added",
            ChangeKind::Removed => "removed",
            ChangeKind::Changed => "changed",
        };
        ui.horizontal(|ui| {
            if ui.link(&change.path).clicked() {
                let lines = line_diff(&comparing.old, &comparing.new, &change.path);
                comparing.file = Some((change.path.clone(), lines));
            }
            ui.weak(what);
        });
    }
    for problem in &comparing.new_problems {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            format!("New problem. {problem}"),
        );
    }
    for problem in &comparing.fixed {
        ui.label(format!("Fixed. {problem}"));
    }
    if let Some((path, lines)) = &comparing.file {
        ui.add_space(8.0);
        ui.strong(path);
        ui.weak("Lines starting - were removed; lines starting + were added.");
        for (mark, line) in lines {
            let text = RichText::new(format!("{mark} {line}")).monospace();
            ui.label(match mark {
                '+' => text.color(egui::Color32::from_rgb(60, 160, 80)),
                '-' => text.color(ui.visuals().error_fg_color),
                _ => text.weak(),
            });
        }
    }
}

fn age(taken: u128) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    match now.saturating_sub(taken) / 60_000 {
        m @ 0..=119 => format!("{m} minutes ago"),
        m @ 120..=2879 => format!("{} hours ago", m / 60),
        m => format!("{} days ago", m / 1440),
    }
}

fn saved(ui: &mut egui::Ui, root: &Path, state: &mut State, actions: &mut Vec<Action>) {
    ui.label("A snapshot is a copy of the whole story, so you can try things and go back.");
    if let Some(name) = add_box(
        ui,
        &mut state.name,
        "Name, e.g. First draft",
        "Take snapshot",
        false,
    ) {
        state.name.clear();
        actions.push(Action::Change(Box::new(move |root| {
            take_snapshot(root, &name)
                .map(|s| format!("Saved \"{}\".", s.name))
                .map_err(|e| format!("Couldn't take the snapshot: {e}"))
        })));
    }
    for snapshot in snapshots(root) {
        ui.horizontal_wrapped(|ui| {
            ui.strong(&snapshot.name);
            ui.weak(age(snapshot.taken));
            if ui.button("Compare with now").clicked() {
                state.comparing = compare(
                    format!("From \"{}\" to now", snapshot.name),
                    snapshot.folder.clone(),
                    root.to_path_buf(),
                );
            }
            if state.confirm.as_ref() == Some(&snapshot.folder) {
                ui.label("The story as it is now is saved first.");
                if ui.button("Yes, go back").clicked() {
                    state.confirm = None;
                    state.comparing = None;
                    let snapshot = snapshot.clone();
                    actions.push(Action::Change(Box::new(move |root| {
                        restore_snapshot(root, &snapshot)
                            .map(|()| format!("Went back to \"{}\".", snapshot.name))
                            .map_err(|e| format!("Couldn't go back: {e}"))
                    })));
                }
                if ui.button("Cancel").clicked() {
                    state.confirm = None;
                }
            } else if ui.button("Go back to this").clicked() {
                state.confirm = Some(snapshot.folder.clone());
            }
        });
    }
    if let Some(comparing) = &mut state.comparing {
        comparison(ui, comparing);
    }
}

fn whatifs(ui: &mut egui::Ui, project: &Project, state: &mut State, actions: &mut Vec<Action>) {
    if main_story(&project.root).is_some() {
        ui.label("Go back to the main story to merge or discard this branch.");
        return;
    }
    ui.label("A branch is a copy to try something in, such as \"what if the mentor lives\". Your story isn't touched until you merge.");
    if let Some(name) = add_box(ui, &mut state.name, "What if...", "Make branch", false) {
        state.name.clear();
        actions.push(Action::Change(Box::new(move |root| {
            create_branch(root, &name)
                .map(|b| format!("Made \"{}\". Press Open to work in it.", b.name))
                .map_err(|e| format!("Couldn't make the branch: {e}"))
        })));
    }
    for branch in branches(&project.root) {
        ui.horizontal_wrapped(|ui| {
            ui.strong(&branch.name);
            if ui.button("Open").clicked() {
                actions.push(Action::OpenStory(branch.story.clone()));
            }
            if ui.button("Compare").clicked() {
                state.comparing = compare(
                    format!("What \"{}\" changes", branch.name),
                    branch.base.clone(),
                    branch.story.clone(),
                );
            }
            if ui.button("Merge into story").clicked() {
                let branch = branch.clone();
                state.comparing = None;
                actions.push(Action::Change(Box::new(move |root| {
                    let merge = merge_branch(root, &branch)
                        .map_err(|e| format!("Couldn't merge: {e}"))?;
                    Ok(if merge.conflicts.is_empty() {
                        format!("Merged {} files.", merge.applied.len())
                    } else {
                        format!(
                            "Merged {} files. These changed in both places, so yours were kept and the branch is still here: {}",
                            merge.applied.len(),
                            merge.conflicts.join(", ")
                        )
                    })
                })));
            }
            if ui.button("Discard").on_hover_text("Moves it to the trash").clicked() {
                let branch = branch.clone();
                state.comparing = None;
                actions.push(Action::Change(Box::new(move |root| {
                    discard_branch(root, &branch)
                        .map(|()| format!("Moved \"{}\" to the trash.", branch.name))
                        .map_err(|e| format!("Couldn't discard it: {e}"))
                })));
            }
        });
    }
    if let Some(comparing) = &mut state.comparing {
        comparison(ui, comparing);
    }
}

fn ripple(ui: &mut egui::Ui, project: &Project, state: &mut State, actions: &mut Vec<Action>) {
    let count = project.scenes.len();
    if count == 0 {
        ui.label("There are no scenes yet.");
        return;
    }
    state.scene = state.scene.min(count - 1);
    let title = |i: usize| format!("{}. {}", i + 1, project.scenes[i].title);
    ui.label("Before you change or cut a scene, see what leans on it.");
    egui::ComboBox::from_id_salt("ripple")
        .selected_text(title(state.scene))
        .width(260.0)
        .show_ui(ui, |ui| {
            for i in 0..count {
                ui.selectable_value(&mut state.scene, i, title(i));
            }
        });
    let found = analysis::ripple(project, Subject::Scene(state.scene));
    if found.is_empty() {
        ui.label("Nothing else depends on it, as far as your tags say.");
    }
    for (i, why) in found {
        ui.horizontal_wrapped(|ui| {
            if ui.link(title(i)).clicked() {
                actions.push(Action::OpenScene(i));
            }
            ui.label(why);
        });
    }
}
