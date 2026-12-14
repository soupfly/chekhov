//! The views, and the frame around them.

mod arcs;
mod findings;
mod history;
mod plan;
mod share;
mod story;
mod write;

use chekhov_core::{search, Hit};
use eframe::egui;

use crate::editor::{Editor, Story};
use crate::Action;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Write,
    Outline,
    Board,
    Timeline,
    Knowledge,
    Threads,
    Arcs,
    History,
    Share,
}

impl View {
    pub const ALL: [View; 9] = [
        View::Write,
        View::Outline,
        View::Board,
        View::Timeline,
        View::Knowledge,
        View::Threads,
        View::Arcs,
        View::History,
        View::Share,
    ];

    fn label(self) -> &'static str {
        match self {
            View::Write => "Write",
            View::Outline => "Outline",
            View::Board => "Board",
            View::Timeline => "Timeline",
            View::Knowledge => "Knowledge",
            View::Threads => "Setups & threads",
            View::Arcs => "Arcs",
            View::History => "History",
            View::Share => "Share",
        }
    }
}

pub const SHORTCUTS: [(&str, &str); 13] = [
    ("F1", "Open or close the guide"),
    ("Ctrl+1 to Ctrl+9", "Switch view"),
    ("Ctrl+N", "New scene, character, place or item"),
    ("Ctrl+F", "Search everything"),
    ("Ctrl+I", "Jot down an idea"),
    ("Ctrl+D", "Distraction-free writing, on and off"),
    ("Ctrl+PageUp / PageDown", "Previous or next scene"),
    ("Alt+Up / Down", "Move this scene earlier or later"),
    (
        "Ctrl+Space",
        "Accept the first suggestion while typing a tag",
    ),
    ("Ctrl+S", "Save now"),
    ("Ctrl+Z", "Undo typing"),
    ("Ctrl+Plus / Minus / 0", "Bigger or smaller text"),
    (
        "Tab and Shift+Tab, then Space",
        "Move between buttons and press them",
    ),
];

/// A box a shortcut can jump to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BoxId {
    Search,
    Idea,
    NewPage,
}

#[derive(Default)]
pub struct State {
    pub view: View,
    /// Distraction-free: only the text.
    pub focus: bool,
    pub help: bool,
    /// Set by a shortcut; the box takes the keyboard on the next frame.
    pub focus_box: Option<BoxId>,
    search: String,
    hits: Vec<Hit>,
    idea: String,
    pub write: write::State,
    pub plan: plan::State,
    story: story::State,
    arcs: arcs::State,
    history: history::State,
    share: share::State,
    findings: findings::State,
}

impl State {
    /// True once, for the box a shortcut asked for.
    fn wants(&mut self, id: BoxId) -> bool {
        let wanted = self.focus_box == Some(id);
        if wanted {
            self.focus_box = None;
        }
        wanted
    }
}

pub fn draw(
    ui: &mut egui::Ui,
    story: &Story,
    editor: &mut Editor,
    state: &mut State,
    actions: &mut Vec<Action>,
) {
    if state.focus && state.view == View::Write {
        write::focused(ui, story, editor, actions);
        return;
    }
    top(ui, story, editor, state, actions);
    help(ui, state);
    findings::panel(ui, story, &mut state.findings, actions);
    if !state.search.trim().is_empty() {
        results(ui, state, actions);
        return;
    }
    match state.view {
        View::Write => {
            let wants_new = state.wants(BoxId::NewPage);
            write::show(ui, story, editor, &mut state.write, wants_new, actions);
        }
        View::Outline => plan::outline(ui, story, &mut state.plan, actions),
        View::Board => plan::board(ui, story, &mut state.plan, actions),
        View::Timeline => plan::timeline(ui, story, &mut state.plan, actions),
        View::Knowledge => story::knowledge(ui, story, &mut state.story, actions),
        View::Threads => story::threads(ui, story, actions),
        View::Arcs => arcs::show(ui, story, &mut state.arcs, actions),
        View::History => history::show(ui, story, &mut state.history, actions),
        View::Share => share::show(ui, story, editor, &mut state.share, actions),
    }
}

fn top(
    ui: &mut egui::Ui,
    story: &Story,
    editor: &mut Editor,
    state: &mut State,
    actions: &mut Vec<Action>,
) {
    let (project, _) = &**story;
    let unsaved = editor.unsaved();
    let wants_search = state.wants(BoxId::Search);
    let wants_idea = state.wants(BoxId::Idea);
    egui::Panel::top("title").show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Stories").clicked() {
                actions.push(Action::Close);
            }
            ui.heading(&project.title);
            let search_box = ui.add(
                egui::TextEdit::singleline(&mut state.search)
                    .hint_text("Search")
                    .desired_width(130.0),
            );
            if wants_search {
                search_box.request_focus();
            }
            if search_box.changed() {
                state.hits = search(project, &state.search, 200);
            }
            if let Some(idea) =
                crate::widgets::add_box(ui, &mut state.idea, "Jot an idea", "Save idea", wants_idea)
            {
                state.idea.clear();
                actions.push(Action::Idea(idea));
            }
            if ui.button("Reload").clicked() {
                actions.push(Action::Refresh);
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
            if ui.button("Help").on_hover_text("The guide (F1)").clicked() {
                actions.push(Action::Guide);
            }
            if ui.button("Keys").clicked() {
                state.help = !state.help;
            }
            ui.weak(if unsaved { "Not saved yet" } else { "Saved" });
        });
        ui.horizontal_wrapped(|ui| {
            for view in View::ALL {
                if ui
                    .selectable_label(state.view == view && state.search.is_empty(), view.label())
                    .clicked()
                {
                    state.search.clear();
                    actions.push(Action::Show(view));
                }
            }
        });
        if editor.conflict {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "Another program changed this file while you were editing it.",
            );
            ui.horizontal(|ui| {
                if ui.button("Keep mine").clicked() {
                    actions.push(Action::KeepMine);
                }
                if ui.button("Use the other version").clicked() {
                    actions.push(Action::TakeTheirs);
                }
                ui.weak("Whichever you don't pick is saved in the backups.");
            });
        }
        if let Some(error) = &editor.error {
            ui.colored_label(ui.visuals().warn_fg_color, error);
        }
        if let Some(notice) = editor.notice.clone() {
            ui.horizontal_wrapped(|ui| {
                ui.label(notice);
                if ui.small_button("OK").clicked() {
                    editor.notice = None;
                }
            });
        }
        if let Some(deleted) = &editor.deleted {
            ui.horizontal(|ui| {
                ui.label(format!("Deleted \"{}\".", deleted.title));
                if ui.button("Undo").clicked() {
                    actions.push(Action::UndoDelete);
                }
            });
        }
    });
}

fn help(ui: &mut egui::Ui, state: &mut State) {
    if !state.help {
        return;
    }
    egui::Panel::top("help").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.strong("Keyboard shortcuts");
            if ui.button("Close").clicked() {
                state.help = false;
            }
        });
        egui::Grid::new("shortcuts").show(ui, |ui| {
            for (keys, what) in SHORTCUTS {
                ui.monospace(keys);
                ui.label(what);
                ui.end_row();
            }
        });
    });
}

fn results(ui: &mut egui::Ui, state: &mut State, actions: &mut Vec<Action>) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.strong(crate::widgets::count(state.hits.len(), "match"))
                .on_hover_text("In every scene and page");
            if ui.button("Close search").clicked() {
                state.search.clear();
            }
        });
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                let mut open = None;
                for hit in &state.hits {
                    ui.horizontal_wrapped(|ui| {
                        if ui.link(&hit.page.name).clicked() {
                            open = Some(hit.page.clone());
                        }
                        ui.weak(hit.page.folder.dir());
                        ui.label(&hit.line);
                    });
                }
                if let Some(page) = open {
                    state.search.clear();
                    actions.push(Action::Open(page));
                }
            });
    });
}
