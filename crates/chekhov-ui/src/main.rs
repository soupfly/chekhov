//! The window: a bar of views across the top, the current view in the middle,
//! and the findings on the right.

mod editor;
mod fonts;
mod guide;
mod start;
mod views;
mod widgets;

use std::path::{Path, PathBuf};

use chekhov_core::{add_idea, Direction, Folder, Page};
use editor::{Editor, AUTOSAVE_AFTER};
use eframe::egui::{self, Key, Modifiers};
use start::Start;
use views::View;

fn main() -> eframe::Result {
    // With a folder, open it straight away; without, show the start screen.
    let folder = std::env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1100.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Chekhov",
        options,
        Box::new(|context| {
            fonts::add_fallbacks(&context.egui_ctx);
            let mut app = App {
                editor: None,
                start: Start::new(),
                state: views::State::default(),
                guide: guide::Guide::default(),
            };
            match folder {
                Some(folder) => app.open(folder),
                // The very first time, show the sample story straight away.
                None => {
                    if let Some(sample) = app.start.first_run() {
                        app.open(sample);
                    }
                }
            }
            Ok(Box::new(app))
        }),
    )
}

struct App {
    /// The open story, or `None` on the start screen.
    editor: Option<Editor>,
    start: Start,
    state: views::State,
    guide: guide::Guide,
}

/// Work to run against the story's folder; what it returns is shown.
pub type Change = Box<dyn FnOnce(&Path) -> Result<String, String>>;

/// Buttons and links are acted on after drawing, once nothing is borrowed.
pub enum Action {
    /// Back to the start screen.
    Close,
    Show(View),
    OpenScene(usize),
    Open(Page),
    /// Which list is on the left of the writing view.
    Tab(Folder),
    Add(Folder, String),
    Move(Direction),
    Delete,
    UndoDelete,
    Save,
    Refresh,
    KeepMine,
    TakeTheirs,
    /// A finding id, and whether to hide it.
    Dismiss(String, bool),
    /// A finding id, and why it was dismissed.
    Reason(String, String),
    /// A place id, and the days to get there (`None` removes it).
    SetTravel(String, Option<u32>),
    /// A header key and its new value, on the open page.
    SetField(String, String),
    AddLine(String),
    RemoveTag(usize),
    RestoreBackup(PathBuf),
    Change(Change),
    /// Open another story folder, such as a branch.
    OpenStory(PathBuf),
    Idea(String),
    Focus,
    /// Open or close the guide.
    Guide,
}

impl App {
    fn open(&mut self, folder: PathBuf) {
        self.start.remember(&folder);
        let editor = Editor::open(folder);
        if let Some(story) = &editor.story {
            fonts::add_for_story(&story.0);
        }
        self.editor = Some(editor);
        self.state = views::State::default();
    }

    fn apply(&mut self, action: Action) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        let state = &mut self.state;
        match action {
            // Only leave once everything is saved.
            Action::Close => {
                if editor.save() {
                    self.editor = None;
                }
            }
            Action::Show(view) => {
                if editor.save() {
                    state.view = view;
                }
            }
            Action::OpenScene(scene) => {
                editor.select(scene);
                // Stay put if the open file couldn't be saved.
                if editor.sheet.is_none() {
                    state.view = View::Write;
                    state.write.tab = Folder::Scenes;
                }
            }
            Action::Open(page) => {
                editor.open_page(&page);
                state.view = View::Write;
                state.write.tab = page.folder;
            }
            Action::Tab(folder) => {
                state.write.tab = folder;
                if folder == Folder::Scenes {
                    editor.select(editor.selected);
                } else if editor.open_sheet(folder).is_none() {
                    let first = editor.story.as_ref().and_then(|s| {
                        let mut pages = s.0.pages().into_iter();
                        pages.find(|p| p.folder == folder)
                    });
                    if let Some(page) = first {
                        editor.open_page(&page);
                    }
                }
            }
            Action::Add(folder, name) => {
                if editor.add_sheet(folder, &name) {
                    state.write.clear_new();
                    state.plan.new_title.clear();
                }
            }
            Action::Move(direction) => editor.move_scene(direction),
            Action::Delete => editor.delete_scene(),
            Action::UndoDelete => {
                editor.undo_delete();
                if editor.sheet.is_none() {
                    state.write.tab = Folder::Scenes;
                }
            }
            Action::Save => {
                editor.save();
            }
            Action::Refresh => editor.refresh(),
            Action::KeepMine => editor.keep_mine(),
            Action::TakeTheirs => editor.take_theirs(),
            Action::Dismiss(id, hide) => editor.set_dismissed(&id, hide),
            Action::Reason(id, reason) => editor.set_reason(&id, &reason),
            Action::SetTravel(to, days) => editor.set_travel(&to, days),
            Action::SetField(key, value) => editor.set_field(&key, &value),
            Action::AddLine(line) => editor.add_line(&line),
            Action::RemoveTag(n) => editor.remove_tag(n),
            Action::RestoreBackup(copy) => editor.restore_backup(&copy),
            Action::Change(change) => editor.change(change),
            Action::OpenStory(folder) => {
                if editor.save() {
                    self.open(folder);
                }
            }
            Action::Idea(idea) => editor.change(move |root| {
                add_idea(root, &idea)
                    .map(|()| "Idea saved. It's on the Board.".to_string())
                    .map_err(|e| format!("Couldn't save the idea: {e}"))
            }),
            // Handled by the window before this is called.
            Action::Guide => {}
            Action::Focus => {
                state.focus = !state.focus;
                state.view = View::Write;
            }
        }
    }
}

/// Keyboard shortcuts, listed for the writer in `views::SHORTCUTS`.
fn shortcuts(
    ui: &mut egui::Ui,
    editor: &Editor,
    state: &mut views::State,
    actions: &mut Vec<Action>,
) {
    let pressed = |modifiers, key| ui.input_mut(|i| i.consume_key(modifiers, key));
    let command = Modifiers::COMMAND;
    if pressed(command, Key::S) {
        actions.push(Action::Save);
    }
    const NUMBERS: [Key; 9] = [
        Key::Num1,
        Key::Num2,
        Key::Num3,
        Key::Num4,
        Key::Num5,
        Key::Num6,
        Key::Num7,
        Key::Num8,
        Key::Num9,
    ];
    for (key, view) in NUMBERS.into_iter().zip(View::ALL) {
        if pressed(command, key) {
            actions.push(Action::Show(view));
        }
    }
    if pressed(command, Key::F) {
        state.focus_box = Some(views::BoxId::Search);
    }
    if pressed(command, Key::I) {
        state.focus_box = Some(views::BoxId::Idea);
    }
    if pressed(command, Key::N) {
        state.focus_box = Some(views::BoxId::NewPage);
        actions.push(Action::Show(View::Write));
    }
    if pressed(command, Key::D) {
        actions.push(Action::Focus);
    }
    if pressed(command, Key::PageDown) {
        actions.push(Action::OpenScene(editor.selected + 1));
    }
    if pressed(command, Key::PageUp) {
        actions.push(Action::OpenScene(editor.selected.saturating_sub(1)));
    }
    if pressed(Modifiers::ALT, Key::ArrowUp) {
        actions.push(Action::Move(Direction::Up));
    }
    if pressed(Modifiers::ALT, Key::ArrowDown) {
        actions.push(Action::Move(Direction::Down));
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) {
            self.guide.toggle();
        }
        self.guide.show(ui.ctx());
        let Some(editor) = &mut self.editor else {
            if let Some(folder) = self.start.show(ui) {
                self.open(folder);
                // Show the story now, not at the next mouse movement.
                ui.ctx().request_repaint();
            }
            if std::mem::take(&mut self.start.wants_guide) {
                self.guide.toggle();
            }
            return;
        };
        // Coming back to the window: another editor may have changed things.
        let refocused = ui.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::WindowFocused(true)))
        });
        if refocused {
            editor.refresh();
        }

        let mut actions = Vec::new();
        let Some(story) = editor.story.clone() else {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.heading("Couldn't open this story");
                ui.label(editor.error.as_deref().unwrap_or_default());
                if ui.button("Try again").clicked() {
                    actions.push(Action::Refresh);
                }
                if ui.button("Back to stories").clicked() {
                    actions.push(Action::Close);
                }
            });
            if !actions.is_empty() {
                ui.ctx().request_repaint();
            }
            for action in actions {
                match action {
                    Action::Close => self.editor = None,
                    action => self.apply(action),
                }
                if self.editor.is_none() {
                    break;
                }
            }
            return;
        };

        shortcuts(ui, editor, &mut self.state, &mut actions);
        views::draw(ui, &story, editor, &mut self.state, &mut actions);

        // Changes to the open page go first, so switching away keeps them.
        actions.sort_by_key(|a| !matches!(a, Action::SetField(..)));
        // Buttons act after this frame was drawn, so draw their result next.
        if !actions.is_empty() {
            ui.ctx().request_repaint();
        }
        for action in actions {
            if matches!(action, Action::Guide) {
                self.guide.toggle();
                continue;
            }
            self.apply(action);
            if self.editor.is_none() {
                return;
            }
        }

        let Some(editor) = &mut self.editor else {
            return;
        };
        if editor.autosave() {
            // This frame was drawn before the save: draw "Saved" and the new
            // findings now, not at the next mouse movement.
            ui.ctx().request_repaint();
        }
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
