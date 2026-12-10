//! Getting things in and out: exports, imports, settings, and ideas from a
//! phone.

use std::path::{Path, PathBuf};

use chekhov_core::{
    export, import_comments, import_csv, import_notes, set_setting, slug, Capture, Folder, Format,
    Project,
};
use eframe::egui;

use crate::editor::{Editor, Story};
use crate::Action;

#[derive(Default)]
pub struct State {
    format: Option<Format>,
    upto: Option<usize>,
    to: String,
    from: String,
    series: Option<String>,
    months: Option<String>,
    /// Running only while the writer has it switched on, for one story.
    capture: Option<(PathBuf, Capture)>,
}

/// Where exports go unless the writer says otherwise.
fn exports_folder(root: &Path) -> PathBuf {
    std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Documents"))
        .filter(|d| d.is_dir())
        .unwrap_or_else(|| root.parent().unwrap_or(root).to_path_buf())
}

/// `name`, or `name (2)` and so on if it's taken.
fn free_name(folder: &Path, name: &str) -> PathBuf {
    let (stem, extension) = match name.rsplit_once('.') {
        Some((s, e)) => (s, format!(".{e}")),
        None => (name, String::new()),
    };
    let mut path = folder.join(name);
    let mut n = 2;
    while path.exists() {
        path = folder.join(format!("{stem} ({n}){extension}"));
        n += 1;
    }
    path
}

pub fn show(
    ui: &mut egui::Ui,
    story: &Story,
    editor: &Editor,
    state: &mut State,
    actions: &mut Vec<Action>,
) {
    let (project, _) = &**story;
    egui::CentralPanel::default().show(ui, |ui| {
        // A file dropped on the window fills in the "from" box.
        let dropped = ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(path) = dropped {
            state.from = path.display().to_string();
        }
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                send(ui, project, state, actions);
                ui.add_space(16.0);
                bring(ui, state, actions);
                ui.add_space(16.0);
                phone(ui, &editor.folder, state);
                ui.add_space(16.0);
                settings(ui, project, state, actions);
            });
    });
}

fn send(ui: &mut egui::Ui, project: &Project, state: &mut State, actions: &mut Vec<Action>) {
    ui.heading("Export");
    let format = state.format.unwrap_or(Format::Word);
    egui::ComboBox::from_id_salt("format")
        .selected_text(format.label())
        .width(260.0)
        .show_ui(ui, |ui| {
            for f in Format::ALL {
                if ui.selectable_label(format == f, f.label()).clicked() {
                    state.format = Some(f);
                }
            }
        });
    let count = project.scenes.len().max(1);
    let mut upto = state.upto.unwrap_or(count).min(count);
    if format == Format::Wiki {
        ui.label("Give away nothing after:");
        if ui
            .add(egui::Slider::new(&mut upto, 1..=count).text("scene"))
            .changed()
        {
            state.upto = Some(upto);
        }
    }
    if state.to.is_empty() {
        state.to = exports_folder(&project.root).display().to_string();
    }
    ui.horizontal(|ui| {
        ui.label("Save into");
        ui.add(egui::TextEdit::singleline(&mut state.to).desired_width(320.0));
    });
    if ui.button("Export").clicked() {
        let to = PathBuf::from(state.to.trim());
        actions.push(Action::Change(Box::new(move |root| {
            let project = Project::load(root).map_err(|e| e.to_string())?;
            let name = format.file_name(&slug(&project.title));
            let path = free_name(&to, &name);
            export(&project, format, &path, upto - 1)
                .map(|()| format!("Made {}", path.display()))
                .map_err(|e| format!("Couldn't export: {e}"))
        })));
    }
    ui.weak("Tags and notes to self are left out of everything you export.");
}

fn bring(ui: &mut egui::Ui, state: &mut State, actions: &mut Vec<Action>) {
    ui.heading("Import into this story");
    ui.label("A spreadsheet saved as .csv, a folder of notes, or a reader's comments file. Type its path, or drag it onto this window.");
    ui.add(
        egui::TextEdit::singleline(&mut state.from)
            .hint_text("/home/you/Documents/characters.csv")
            .desired_width(420.0),
    );
    let from = PathBuf::from(state.from.trim());
    let ready = from.exists();
    ui.horizontal_wrapped(|ui| {
        for (folder, label) in [
            (Folder::Characters, "Add as characters"),
            (Folder::Places, "Add as places"),
            (Folder::Items, "Add as items"),
            (Folder::Scenes, "Add as scenes"),
        ] {
            if ui.add_enabled(ready, egui::Button::new(label)).clicked() {
                let from = from.clone();
                actions.push(Action::Change(Box::new(move |root| {
                    let added = if from.is_dir() {
                        import_notes(root, &from, folder)
                    } else {
                        std::fs::read_to_string(&from)
                            .and_then(|text| import_csv(root, &text, folder))
                    };
                    added
                        .map(|n| format!("Added {n} {}.", folder.dir()))
                        .map_err(|e| format!("Couldn't import: {e}"))
                })));
            }
        }
        let comments = egui::Button::new("Add reader comments");
        if ui.add_enabled(from.is_file(), comments).clicked() {
            let from = from.clone();
            actions.push(Action::Change(Box::new(move |root| {
                std::fs::read_to_string(&from)
                    .and_then(|text| import_comments(root, &text))
                    .map(|n| format!("Added {n} comments to the revision list."))
                    .map_err(|e| format!("Couldn't import: {e}"))
            })));
        }
    });
    ui.weak("To import a whole manuscript or Scrivener project, use the first screen (Stories).");
}

fn phone(ui: &mut egui::Ui, story: &Path, state: &mut State) {
    ui.heading("Ideas from your phone");
    if state.capture.as_ref().is_some_and(|(s, _)| s != story) {
        state.capture = None;
    }
    match &state.capture {
        Some((_, capture)) => {
            ui.label("On your phone, on the same Wi-Fi, open:");
            ui.monospace(&capture.address);
            ui.weak("Anyone with this exact address can add ideas. It can't read your story.");
            if ui.button("Stop").clicked() {
                state.capture = None;
            }
        }
        None => {
            ui.label("Turn on a small page on your home network for jotting ideas.");
            if ui.button("Turn on").clicked() {
                match Capture::start(story, 8787).or_else(|_| Capture::start(story, 0)) {
                    Ok(capture) => state.capture = Some((story.to_path_buf(), capture)),
                    Err(e) => {
                        ui.label(format!("Couldn't turn it on: {e}"));
                    }
                }
            }
        }
    }
}

fn change(key: &'static str, value: String, actions: &mut Vec<Action>) {
    actions.push(Action::Change(Box::new(move |root| {
        set_setting(root, key, &value)
            .map(|()| "Saved.".to_string())
            .map_err(|e| format!("Couldn't save that: {e}"))
    })));
}

fn settings(ui: &mut egui::Ui, project: &Project, state: &mut State, actions: &mut Vec<Action>) {
    ui.heading("Story settings");
    let mut interactive = project.settings.interactive;
    if ui
        .checkbox(
            &mut interactive,
            "Interactive story (scenes lead to one another by choices)",
        )
        .changed()
    {
        change(
            "interactive",
            if interactive { "true" } else { "" }.to_string(),
            actions,
        );
    }

    let months = state.months.get_or_insert_with(|| {
        let months = &project.settings.calendar.months;
        months
            .iter()
            .map(|(n, d)| format!("{n}:{d}"))
            .collect::<Vec<_>>()
            .join(", ")
    });
    ui.label("Your own calendar: months and their lengths (leave empty for the usual one)");
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(months)
                .hint_text("Frost:30, Thaw:31")
                .desired_width(320.0),
        );
        if ui.button("Save calendar").clicked() {
            change("months", months.clone(), actions);
        }
    });

    let series = state.series.get_or_insert_with(|| {
        project
            .settings
            .series
            .as_ref()
            .map_or_else(String::new, |p| p.display().to_string())
    });
    ui.label("Series folder: characters, places and items shared between books");
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(series)
                .hint_text("../my-series")
                .desired_width(320.0),
        );
        if ui.button("Save series").clicked() {
            let value = series.trim().to_string();
            actions.push(Action::Change(Box::new(move |root| {
                if !value.is_empty() {
                    std::fs::create_dir_all(root.join(&value))
                        .map_err(|e| format!("Couldn't make that folder: {e}"))?;
                }
                set_setting(root, "series", &value)
                    .map(|()| "Saved.".to_string())
                    .map_err(|e| format!("Couldn't save that: {e}"))
            })));
        }
    });
}
