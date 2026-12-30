//! The writing view: the list of pages, and the open page with its helpers.

use chekhov_core::analysis::{self, facts, setups};
use chekhov_core::{list, value, Direction, Folder, Page, Project, Verb};
use eframe::egui::{self, Key, Modifiers};

use crate::editor::{Editor, Story};
use crate::widgets::{add_box, field, place_name, scene_links};
use crate::Action;

pub struct State {
    pub tab: Folder,
    new_scene: String,
    new_name: String,
    filter: String,
    filter_name: String,
    who: String,
    verb: Verb,
    target: String,
    travel_to: Option<String>,
    travel_days: u32,
    /// The scene a character page looks back from. `None` is the last.
    as_of: Option<usize>,
    /// Where the half-typed word starts, where it ends, and what could finish it.
    suggest: Option<Suggest>,
    show_versions: bool,
    /// The character being renamed, and the new name so far.
    rename: (String, String),
}

impl Default for State {
    fn default() -> Self {
        State {
            tab: Folder::Scenes,
            new_scene: String::new(),
            new_name: String::new(),
            filter: String::new(),
            filter_name: String::new(),
            who: String::new(),
            verb: Verb::Learns,
            target: String::new(),
            travel_to: None,
            travel_days: 1,
            as_of: None,
            suggest: None,
            show_versions: false,
            rename: Default::default(),
        }
    }
}

impl State {
    pub fn clear_new(&mut self) {
        self.new_scene.clear();
        self.new_name.clear();
    }
}

fn singular(folder: Folder) -> &'static str {
    match folder {
        Folder::Scenes => "scene",
        Folder::Characters => "character",
        Folder::Places => "place",
        Folder::Items => "item",
    }
}

pub fn show(
    ui: &mut egui::Ui,
    story: &Story,
    editor: &mut Editor,
    state: &mut State,
    wants_new: bool,
    actions: &mut Vec<Action>,
) {
    egui::Panel::left("pages")
        .default_size(210.0)
        .show(ui, |ui| pages(ui, story, editor, state, wants_new, actions));
    egui::CentralPanel::default().show(ui, |ui| page(ui, story, editor, state, actions));
}

/// Just the text, with nothing around it.
pub fn focused(ui: &mut egui::Ui, story: &Story, editor: &mut Editor, actions: &mut Vec<Action>) {
    let (project, _) = &**story;
    egui::CentralPanel::default().show(ui, |ui| {
        let width = ui.available_width().min(680.0);
        let side = (ui.available_width() - width) / 2.0;
        ui.horizontal(|ui| {
            ui.add_space(side);
            if ui.button("Leave focus (Ctrl+D)").clicked() {
                actions.push(Action::Focus);
            }
            if let Some(scene) = project.scenes.get(editor.selected) {
                let words = chekhov_core::word_count(chekhov_core::body(&editor.text));
                ui.weak(format!("{}: {words} words", scene.title));
            }
        });
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.add_space(side);
                    if editor.has_file() {
                        let response = ui.add(
                            egui::TextEdit::multiline(&mut editor.text)
                                .desired_width(width)
                                .desired_rows(30)
                                .margin(egui::Margin::same(16)),
                        );
                        if response.changed() {
                            crate::fonts::notice(&editor.text);
                            editor.typed();
                        }
                    }
                });
            });
    });
}

fn pages(
    ui: &mut egui::Ui,
    story: &Story,
    editor: &Editor,
    state: &mut State,
    wants_new: bool,
    actions: &mut Vec<Action>,
) {
    let (project, findings) = &**story;
    ui.horizontal_wrapped(|ui| {
        for (folder, label) in [
            (Folder::Scenes, "Scenes"),
            (Folder::Characters, "Characters"),
            (Folder::Places, "Places"),
            (Folder::Items, "Items"),
        ] {
            if ui.selectable_label(state.tab == folder, label).clicked() {
                actions.push(Action::Tab(folder));
            }
        }
    });
    ui.separator();
    let (buffer, hint) = if state.tab == Folder::Scenes {
        (&mut state.new_scene, "New scene title".to_string())
    } else {
        (&mut state.new_name, format!("New {}", singular(state.tab)))
    };
    if let Some(name) = add_box(ui, buffer, &hint, "Add", wants_new) {
        actions.push(Action::Add(state.tab, name));
    }

    if state.tab == Folder::Scenes {
        egui::CollapsingHeader::new("Filter").show(ui, |ui| filters(ui, project, state, actions));
    }
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            if state.tab != Folder::Scenes {
                for page in project.pages().iter().filter(|p| p.folder == state.tab) {
                    let open = editor.open_sheet(state.tab) == Some(&page.id);
                    if ui.selectable_label(open, &page.name).clicked() {
                        actions.push(Action::Open(page.clone()));
                    }
                }
                return;
            }
            let mut chapter = None;
            for (i, scene) in project.scenes.iter().enumerate() {
                if !analysis::matches(scene, &state.filter) {
                    continue;
                }
                // A heading wherever the chapter changes.
                if scene.chapter != chapter {
                    chapter.clone_from(&scene.chapter);
                    if let Some(name) = &chapter {
                        ui.add_space(4.0);
                        ui.strong(name);
                    }
                }
                let count = findings
                    .iter()
                    .filter(|f| f.scene == i && !project.dismissed.contains(&f.id))
                    .count();
                let mut label = format!("{}. {}", i + 1, scene.title);
                if count > 0 {
                    label.push_str(&format!("  (! {count})"));
                }
                let open = editor.sheet.is_none() && i == editor.selected;
                if ui.selectable_label(open, label).clicked() {
                    actions.push(Action::OpenScene(i));
                }
            }
        });
}

fn filters(ui: &mut egui::Ui, project: &Project, state: &mut State, actions: &mut Vec<Action>) {
    ui.add(
        egui::TextEdit::singleline(&mut state.filter)
            .hint_text("pov:Mara status:draft")
            .desired_width(f32::INFINITY),
    );
    ui.weak("Words, or pov: who: place: status: label: thread:");
    ui.horizontal_wrapped(|ui| {
        for (name, filter) in chekhov_core::saved_filters(&project.root) {
            let chosen = state.filter == filter;
            if ui.selectable_label(chosen, &name).clicked() {
                state.filter = if chosen { String::new() } else { filter };
                state.filter_name = name;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.filter_name)
                .hint_text("Name")
                .desired_width(90.0),
        );
        let named = !state.filter_name.trim().is_empty();
        if ui
            .add_enabled(named, egui::Button::new("Save filter"))
            .on_hover_text("Saving an empty filter removes the name")
            .clicked()
        {
            let (name, filter) = (state.filter_name.clone(), state.filter.clone());
            actions.push(Action::Change(Box::new(move |root| {
                chekhov_core::save_filter(root, &name, &filter)
                    .map(|()| String::new())
                    .map_err(|e| format!("Couldn't save the filter: {e}"))
            })));
        }
    });
}

fn page(
    ui: &mut egui::Ui,
    story: &Story,
    editor: &mut Editor,
    state: &mut State,
    actions: &mut Vec<Action>,
) {
    let (project, _) = &**story;
    let current: Option<Page> = match (&editor.sheet, state.tab) {
        (Some((folder, id)), tab) if *folder == tab => project
            .pages()
            .into_iter()
            .find(|p| p.folder == tab && &p.id == id),
        (None, Folder::Scenes) => project.scenes.get(editor.selected).map(|s| Page {
            folder: Folder::Scenes,
            id: s.id.clone(),
            name: s.title.clone(),
        }),
        _ => None,
    };
    let Some(current) = current.filter(|_| editor.has_file()) else {
        ui.label(match state.tab {
            Folder::Scenes => "There's no scene to edit. Add one on the left.".to_string(),
            other => format!("Pick a {0} on the left, or add one.", singular(other)),
        });
        return;
    };
    // Each file gets its own scroll position and undo history.
    let key = (current.folder.dir(), current.id.clone());

    egui::ScrollArea::vertical()
        .id_salt(&key)
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.heading(&current.name);
            match current.folder {
                Folder::Scenes => scene_tools(ui, story, editor, state, actions),
                _ => sheet_tools(ui, project, &current, state, actions),
            }
            links(ui, project, &current, actions);
            versions(ui, editor, state, actions);
            ui.separator();
            text_box(ui, project, editor, state, &key);
        });
}

fn scene_tools(
    ui: &mut egui::Ui,
    story: &Story,
    editor: &mut Editor,
    state: &mut State,
    actions: &mut Vec<Action>,
) {
    let (project, _) = &**story;
    let index = editor.selected;
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(index > 0, egui::Button::new("Move up"))
            .clicked()
        {
            actions.push(Action::Move(Direction::Up));
        }
        let more = index + 1 < project.scenes.len();
        if ui
            .add_enabled(more, egui::Button::new("Move down"))
            .clicked()
        {
            actions.push(Action::Move(Direction::Down));
        }
        if ui.button("Delete scene").clicked() {
            actions.push(Action::Delete);
        }
        if ui.button("Focus").clicked() {
            actions.push(Action::Focus);
        }
        let words = chekhov_core::word_count(chekhov_core::body(&editor.text));
        ui.weak(format!("{words} words"));
    });
    let id = project.scenes.get(index).map(|s| s.id.clone());
    egui::CollapsingHeader::new("Scene card")
        .id_salt("card")
        .show(ui, |ui| card(ui, project, &editor.text, &id, actions));
    named_here(ui, project, &editor.text, actions);
    egui::CollapsingHeader::new("What changes here?")
        .id_salt("changes")
        .show(ui, |ui| changes(ui, story, editor, state, actions));
}

/// A form for the header at the top of the scene.
fn card(
    ui: &mut egui::Ui,
    project: &Project,
    text: &str,
    id: &Option<String>,
    actions: &mut Vec<Action>,
) {
    const TEXT: [(&str, &str, &str); 8] = [
        ("title", "Title", ""),
        ("chapter", "Chapter", ""),
        ("pov", "Point of view", "Whose eyes we see through"),
        ("place", "Place", ""),
        ("when", "When", "day 3, 1842-03-05, or 2 days after a-scene"),
        ("summary", "Summary", "One line"),
        ("goal", "Goal", "What they want here"),
        ("conflict", "Conflict", "What's in the way"),
    ];
    const MORE: [(&str, &str, &str); 5] = [
        ("outcome", "Outcome", "How it turns out"),
        ("tension", "Tension", "0 to 10"),
        ("value", "Mood", "-10 (bad) to 10 (good)"),
        ("kind", "Kind", "action, reflection, ..."),
        ("beat", "Beat", "Midpoint, Climax, ..."),
    ];
    const LISTS: [(&str, &str, &str); 3] = [
        ("present", "Who's there", "Names, separated by commas"),
        ("threads", "Plot threads", "romance, the war"),
        ("labels", "Labels", "Anything you like"),
    ];
    egui::Grid::new("card-grid")
        .num_columns(2)
        .min_col_width(90.0)
        .show(ui, |ui| {
            let row = |ui: &mut egui::Ui,
                       (key, label, hint): (&str, &str, &str),
                       current: String,
                       is_list: bool,
                       actions: &mut Vec<Action>| {
                ui.label(label);
                if let Some(typed) = field(ui, (id, key), &current, hint) {
                    let typed = match typed.trim() {
                        t if is_list && !t.is_empty() => format!("[{t}]"),
                        t => t.to_string(),
                    };
                    actions.push(Action::SetField(key.to_string(), typed));
                }
                ui.end_row();
            };
            for entry in TEXT {
                row(ui, entry, value(text, entry.0), false, actions);
            }
            for entry in LISTS {
                row(ui, entry, list(text, entry.0).join(", "), true, actions);
            }
            for entry in MORE {
                row(ui, entry, value(text, entry.0), false, actions);
            }
            if project.settings.interactive {
                let entry = ("choices", "Leads to", "Scene titles or file names");
                row(ui, entry, list(text, "choices").join(", "), true, actions);
            }
            ui.label("Status");
            let status = value(text, "status");
            egui::ComboBox::from_id_salt("status")
                .selected_text(if status.is_empty() {
                    "Not set"
                } else {
                    &status
                })
                .show_ui(ui, |ui| {
                    for choice in ["", "idea", "draft", "revised", "done"] {
                        let label = if choice.is_empty() { "Not set" } else { choice };
                        if ui.selectable_label(status == choice, label).clicked() {
                            actions.push(Action::SetField("status".into(), choice.into()));
                        }
                    }
                });
            ui.end_row();
        });
}

/// Offers to list the characters the text names, so an imported draft can be
/// filled in with a click each.
fn named_here(ui: &mut egui::Ui, project: &Project, text: &str, actions: &mut Vec<Action>) {
    let names = chekhov_core::unlisted_names(project, text);
    if names.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.weak("Named here, add to who's there:");
        for name in names {
            if ui.small_button(&name).clicked() {
                let mut present = list(text, "present");
                present.push(name);
                let value = format!("[{}]", present.join(", "));
                actions.push(Action::SetField("present".into(), value));
            }
        }
    });
}

/// A name as it has to be written in a tag.
fn tag_name(name: &str) -> String {
    if name.contains(char::is_whitespace) {
        format!("[[{name}]]")
    } else {
        name.to_string()
    }
}

fn tag_line(who: &str, verb: Verb, target: &str) -> Option<String> {
    let target = target.trim().replace(['[', ']'], "");
    let who = who.trim().replace(['[', ']'], "");
    if target.is_empty() || (verb.needs_who() && who.is_empty()) {
        return None;
    }
    Some(if verb.needs_who() {
        format!("@{} {} [[{target}]]", tag_name(&who), verb.word())
    } else {
        format!("@{} [[{target}]]", verb.word())
    })
}

fn verb_label(verb: Verb) -> &'static str {
    match verb {
        Verb::Learns => "learns",
        Verb::Suspects => "suspects",
        Verb::WronglyBelieves => "wrongly believes",
        Verb::LiesAbout => "lies about",
        Verb::ActsOn => "acts on",
        Verb::Plants => "set up",
        Verb::PaysOff => "pay off",
        Verb::Has => "has (a trait)",
        Verb::Now => "now has (a changed trait)",
        Verb::Feels => "feels (about someone)",
        Verb::Arc => "takes a step in their arc",
    }
}

/// The tags in this scene, and a row that writes a new one.
fn changes(
    ui: &mut egui::Ui,
    story: &Story,
    editor: &Editor,
    state: &mut State,
    actions: &mut Vec<Action>,
) {
    let (project, findings) = &**story;
    let tags: Vec<&str> = chekhov_core::body(&editor.text)
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with('@'))
        .collect();
    if tags.is_empty() {
        ui.weak("Nothing recorded yet.");
    }
    for (n, tag) in tags.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            ui.label(*tag);
            if ui.small_button("Remove").clicked() {
                actions.push(Action::RemoveTag(n));
            }
        });
    }
    for finding in findings
        .iter()
        .filter(|f| f.scene == editor.selected && !project.dismissed.contains(&f.id))
    {
        ui.colored_label(ui.visuals().warn_fg_color, format!("! {}", finding.message));
    }

    ui.horizontal_wrapped(|ui| {
        if state.verb.needs_who() {
            ui.add(
                egui::TextEdit::singleline(&mut state.who)
                    .hint_text("Who")
                    .desired_width(90.0),
            );
            egui::ComboBox::from_id_salt("who")
                .selected_text("Pick")
                .width(50.0)
                .show_ui(ui, |ui| {
                    let names = project.characters.iter().map(|c| c.name.as_str());
                    for name in std::iter::once("reader").chain(names) {
                        if ui.selectable_label(state.who == name, name).clicked() {
                            state.who = name.to_string();
                        }
                    }
                });
        }
        egui::ComboBox::from_id_salt("verb")
            .selected_text(verb_label(state.verb))
            .show_ui(ui, |ui| {
                for verb in Verb::ALL {
                    ui.selectable_value(&mut state.verb, verb, verb_label(verb));
                }
            });
        let (hint, known) = match state.verb {
            Verb::Plants | Verb::PaysOff => (
                "the setup",
                setups(project).into_iter().map(|s| s.name).collect(),
            ),
            Verb::Has | Verb::Now => ("eyes: green", Vec::new()),
            Verb::Feels => ("Jonah: distrust", Vec::new()),
            Verb::Arc => ("what happens to them", Vec::new()),
            _ => ("the fact", facts(project)),
        };
        ui.add(
            egui::TextEdit::singleline(&mut state.target)
                .hint_text(hint)
                .desired_width(140.0),
        );
        if !known.is_empty() {
            egui::ComboBox::from_id_salt("known")
                .selected_text("Pick")
                .width(50.0)
                .show_ui(ui, |ui| {
                    for name in &known {
                        if ui.selectable_label(&state.target == name, name).clicked() {
                            state.target.clone_from(name);
                        }
                    }
                });
        }
        let line = tag_line(&state.who, state.verb, &state.target);
        if ui
            .add_enabled(line.is_some(), egui::Button::new("Add"))
            .clicked()
        {
            if let Some(line) = line {
                actions.push(Action::AddLine(line));
                state.target.clear();
            }
        }
    });
}

/// What the writer is told after a rename.
pub(crate) fn renamed(old: &str, new: &str, done: &chekhov_core::Renamed) -> String {
    format!(
        "Renamed {old} to {new} in {}. To undo, restore \"{}\" on History.",
        crate::widgets::count(done.files, "file"),
        done.snapshot
    )
}

/// What is shown above a character, place or item.
fn sheet_tools(
    ui: &mut egui::Ui,
    project: &Project,
    page: &Page,
    state: &mut State,
    actions: &mut Vec<Action>,
) {
    match page.folder {
        Folder::Characters => {
            let scenes = project.scenes_with(&page.name);
            if scenes.is_empty() {
                ui.label("Not in any scene yet.");
            } else {
                scene_links(ui, "In scenes:", &scenes, actions);
            }
            ui.weak("In the header, \"knows:\" is what they know before the story starts.");
            if state.rename.0 != page.id {
                state.rename = (page.id.clone(), String::new());
            }
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.rename.1)
                        .hint_text("New name")
                        .desired_width(140.0),
                );
                let ready = !state.rename.1.trim().is_empty();
                if ui
                    .add_enabled(ready, egui::Button::new("Rename everywhere"))
                    .on_hover_text("Updates tags, scene cards and links, not your prose")
                    .clicked()
                {
                    let old = page.name.clone();
                    let new = state.rename.1.trim().to_string();
                    state.rename.1.clear();
                    actions.push(Action::Change(Box::new(move |root| {
                        chekhov_core::rename_character(root, &old, &new)
                            .map(|done| renamed(&old, &new, &done))
                            .map_err(|e| format!("Couldn't rename: {e}"))
                    })));
                }
            });
            egui::CollapsingHeader::new("As of a scene")
                .id_salt("as-of")
                .show(ui, |ui| as_of(ui, project, &page.name, state));
        }
        Folder::Places => {
            let scenes = project.scenes_in(&page.id);
            if scenes.is_empty() {
                ui.label("No scene is set here yet.");
            } else {
                scene_links(ui, "Scenes here:", &scenes, actions);
            }
            travel(ui, project, &page.id, state, actions);
        }
        _ => {}
    }
    if let Some(series) = &project.settings.series {
        let shared = match page.folder {
            Folder::Characters => project
                .characters
                .iter()
                .any(|c| c.id == page.id && c.shared.is_some()),
            Folder::Places => project
                .places
                .iter()
                .any(|p| p.id == page.id && p.shared.is_some()),
            _ => project
                .items
                .iter()
                .any(|i| i.id == page.id && i.shared.is_some()),
        };
        if shared {
            ui.weak("Shared with the series: changes here show in every book.");
        } else if ui.button("Share with the series").clicked() {
            let (series, page) = (series.clone(), page.clone());
            actions.push(Action::Change(Box::new(move |root| {
                let project = Project::load(root).map_err(|e| e.to_string())?;
                chekhov_core::share_with_series(&project, &page, &series)
                    .map(|()| format!("{} is now shared with the series.", page.name))
                    .map_err(|e| format!("Couldn't share it: {e}"))
            })));
        }
    }
}

/// What a character knew, was like, and felt, at one point in the story.
fn as_of(ui: &mut egui::Ui, project: &Project, name: &str, state: &mut State) {
    let count = project.scenes.len();
    if count == 0 {
        ui.weak("There are no scenes yet.");
        return;
    }
    let mut scene = state.as_of.unwrap_or(count - 1).min(count - 1) + 1;
    if ui
        .add(egui::Slider::new(&mut scene, 1..=count).text("scene"))
        .changed()
    {
        state.as_of = Some(scene - 1);
    }
    let at = scene - 1;
    ui.weak(format!("After \"{}\"", project.scenes[at].title));
    let known = analysis::knowledge_at(project, name, at);
    for (fact, mind) in &known {
        ui.label(format!("{} {fact}", mind.label()));
    }
    let traits = analysis::traits_at(project, name, at);
    for (what, value) in &traits {
        ui.label(format!("{what}: {value}"));
    }
    let feelings: Vec<_> = analysis::relationships_at(project, at)
        .into_iter()
        .filter(|r| r.from.eq_ignore_ascii_case(name))
        .collect();
    for r in &feelings {
        ui.label(format!("about {}: {}", r.to, r.feeling));
    }
    if known.is_empty() && traits.is_empty() && feelings.is_empty() {
        ui.weak("Nothing recorded by then.");
    }
}

fn travel(
    ui: &mut egui::Ui,
    project: &Project,
    here: &str,
    state: &mut State,
    actions: &mut Vec<Action>,
) {
    let Some(place) = project.places.iter().find(|p| p.id == here) else {
        return;
    };
    let days = |n: i64| crate::widgets::count(n.max(0) as usize, "day");

    ui.strong("Travel times");
    for (to, n) in &place.travel {
        ui.horizontal(|ui| {
            ui.label(format!("To {}: {}", place_name(project, to), days(*n)));
            if ui.small_button("Remove").clicked() {
                actions.push(Action::SetTravel(to.clone(), None));
            }
        });
    }
    // A time works both ways, so show those written on other places' pages.
    for other in project.places.iter().filter(|p| p.id != here) {
        if place.travel.iter().any(|(to, _)| to == &other.id) {
            continue;
        }
        for (_, n) in other.travel.iter().filter(|(to, _)| to == here) {
            ui.horizontal(|ui| {
                ui.label(format!("To {}: {}", other.name, days(*n)));
                ui.weak(format!("(set on {}'s page)", other.name));
            });
        }
    }

    let others: Vec<_> = project.places.iter().filter(|p| p.id != here).collect();
    if others.is_empty() {
        ui.weak("Add another place to set the travel time between them.");
        return;
    }
    if !others
        .iter()
        .any(|p| Some(&p.id) == state.travel_to.as_ref())
    {
        state.travel_to = None;
    }
    ui.horizontal(|ui| {
        ui.label("To");
        let chosen = state.travel_to.as_deref();
        egui::ComboBox::from_id_salt("travel-to")
            .selected_text(chosen.map_or("Choose a place", |id| place_name(project, id)))
            .show_ui(ui, |ui| {
                for other in &others {
                    ui.selectable_value(&mut state.travel_to, Some(other.id.clone()), &other.name);
                }
            });
        ui.add(egui::DragValue::new(&mut state.travel_days).range(1..=3650));
        ui.label(if state.travel_days == 1 {
            "day"
        } else {
            "days"
        });
        let set = egui::Button::new("Set");
        if ui.add_enabled(state.travel_to.is_some(), set).clicked() {
            if let Some(to) = state.travel_to.clone() {
                actions.push(Action::SetTravel(to, Some(state.travel_days)));
            }
        }
    });
}

fn links(ui: &mut egui::Ui, project: &Project, page: &Page, actions: &mut Vec<Action>) {
    let out = project.links_from(page);
    let back = project.backlinks(page);
    for (label, pages) in [("Links to:", out), ("Linked from:", back)] {
        if pages.is_empty() {
            continue;
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(label);
            for page in pages {
                if ui.link(&page.name).clicked() {
                    actions.push(Action::Open(page));
                }
            }
        });
    }
}

fn versions(ui: &mut egui::Ui, editor: &Editor, state: &mut State, actions: &mut Vec<Action>) {
    ui.checkbox(&mut state.show_versions, "Earlier versions");
    if !state.show_versions {
        return;
    }
    let copies = editor.backups();
    if copies.is_empty() {
        ui.weak("None yet. One is kept as you work.");
    }
    for copy in copies {
        let minutes = copy
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .map_or(0, |d| d.as_secs() / 60);
        let age = match minutes {
            0..=119 => format!("{minutes} minutes ago"),
            120..=2879 => format!("{} hours ago", minutes / 60),
            _ => format!("{} days ago", minutes / 1440),
        };
        ui.horizontal(|ui| {
            ui.label(age);
            let preview = std::fs::read_to_string(&copy).unwrap_or_default();
            ui.weak(format!(
                "{} words",
                chekhov_core::word_count(chekhov_core::body(&preview))
            ))
            .on_hover_text(preview.chars().take(600).collect::<String>());
            if ui.small_button("Put this back").clicked() {
                actions.push(Action::RestoreBackup(copy.clone()));
            }
        });
    }
}

/// Ways to finish what is being typed.
#[derive(Clone)]
pub struct Suggest {
    /// The characters to replace, counted from the start of the text.
    start: usize,
    end: usize,
    /// What to show, and what to put in.
    choices: Vec<(String, String)>,
}

/// Looks at the line up to the cursor for a half-typed `@name` or `[[link`.
fn suggest(project: &Project, text: &str, cursor: usize) -> Option<Suggest> {
    let byte = text
        .char_indices()
        .nth(cursor)
        .map_or(text.len(), |(i, _)| i);
    let line = text[..byte].rsplit('\n').next()?;
    let characters = || project.characters.iter().map(|c| c.name.clone());

    let (partial, options): (&str, Vec<(String, String)>) =
        if let Some((before, partial)) = line.rsplit_once("[[") {
            if partial.contains("]]") {
                return None;
            }
            let names: Vec<(String, String)> = if before.trim() == "@" {
                characters()
                    .map(|n| (n.clone(), format!("{n}]] ")))
                    .collect()
            } else {
                let mut names: Vec<String> = if !before.trim_start().starts_with('@') {
                    project.pages().into_iter().map(|p| p.name).collect()
                } else if before.contains("plants") || before.contains("pays-off") {
                    setups(project).into_iter().map(|s| s.name).collect()
                } else {
                    facts(project)
                };
                names.dedup();
                names
                    .into_iter()
                    .map(|n| (n.clone(), format!("{n}]]")))
                    .collect()
            };
            (partial, names)
        } else {
            let partial = line.trim_start().strip_prefix('@')?;
            match partial.split_once(' ') {
                // Still typing who.
                None => {
                    let mut options: Vec<(String, String)> = characters()
                        .map(|n| (n.clone(), format!("{} ", tag_name(&n))))
                        .collect();
                    for word in ["reader", "plants", "pays-off"] {
                        options.push((word.to_string(), format!("{word} ")));
                    }
                    (partial, options)
                }
                // Then the verb.
                Some((first, rest)) => {
                    if rest.contains(' ') || first == "plants" || first == "pays-off" {
                        return None;
                    }
                    let options = Verb::ALL
                        .into_iter()
                        .filter(|v| v.needs_who())
                        .map(|v| (v.word().to_string(), format!("{} [[", v.word())))
                        .collect();
                    (rest, options)
                }
            }
        };

    let lower = partial.to_lowercase();
    let choices: Vec<(String, String)> = options
        .into_iter()
        .filter(|(name, _)| name.to_lowercase().starts_with(&lower) && name != partial)
        .take(6)
        .collect();
    (!choices.is_empty()).then(|| Suggest {
        start: cursor - partial.chars().count(),
        end: cursor,
        choices,
    })
}

/// Replaces the half-typed part and returns where the cursor should go.
fn accept(text: &mut String, suggest: &Suggest, insert: &str) -> usize {
    let byte = |n: usize| text.char_indices().nth(n).map_or(text.len(), |(i, _)| i);
    let (start, end) = (byte(suggest.start), byte(suggest.end));
    text.replace_range(start..end, insert);
    suggest.start + insert.chars().count()
}

fn text_box(
    ui: &mut egui::Ui,
    project: &Project,
    editor: &mut Editor,
    state: &mut State,
    key: &(&str, String),
) {
    let id = ui.make_persistent_id(key);
    let mut chosen = None;
    // Taken before the text box sees the key.
    if let Some(suggest) = &state.suggest {
        if ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Space)) {
            chosen = suggest.choices.first().map(|c| c.1.clone());
        }
        ui.horizontal_wrapped(|ui| {
            ui.weak("Suggestions:");
            for (name, insert) in &suggest.choices {
                if ui.button(name).clicked() {
                    chosen = Some(insert.clone());
                }
            }
        });
    }
    if let (Some(insert), Some(suggest)) = (chosen, state.suggest.take()) {
        let cursor = accept(&mut editor.text, &suggest, &insert);
        editor.typed();
        if let Some(mut edit) = egui::TextEdit::load_state(ui.ctx(), id) {
            let at = egui::text::CCursor::new(cursor);
            edit.cursor
                .set_char_range(Some(egui::text::CCursorRange::one(at)));
            edit.store(ui.ctx(), id);
        }
        ui.memory_mut(|m| m.request_focus(id));
    }

    let output = egui::TextEdit::multiline(&mut editor.text)
        .id(id)
        .desired_width(f32::INFINITY)
        .desired_rows(22)
        .show(ui);
    let response = &output.response.response;
    if response.changed() {
        crate::fonts::notice(&editor.text);
        editor.typed();
    }
    if response.has_focus() {
        state.suggest = output
            .cursor_range
            .and_then(|c| suggest(project, &editor.text, c.primary.index.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_names_verbs_and_facts_while_typing() {
        let root = std::env::temp_dir().join(format!("chekhov-suggest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        chekhov_core::write_demo(&root).unwrap();
        let project = Project::load(&root).unwrap();
        let finish = |typed: &str| {
            let mut text = typed.to_string();
            let found = suggest(&project, &text, text.chars().count())?;
            let insert = found.choices[0].1.clone();
            accept(&mut text, &found, &insert);
            Some(text)
        };
        assert_eq!(finish("@Jo").unwrap(), "@Jonah ");
        assert_eq!(finish("é\n@Old").unwrap(), "é\n@[[Old Tom]] ");
        assert_eq!(finish("@Jonah le").unwrap(), "@Jonah learns [[");
        assert_eq!(
            finish("@Jonah learns [[we").unwrap(),
            "@Jonah learns [[well-key]]"
        );
        assert_eq!(finish("She saw [[Old").unwrap(), "She saw [[Old Tom]]");
        assert_eq!(finish("Plain words"), None);
        assert_eq!(finish("@Jonah learns [[well-key]]"), None);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn writes_tags_the_core_can_read() {
        assert_eq!(
            tag_line("Old Tom", Verb::Learns, " key ").unwrap(),
            "@[[Old Tom]] learns [[key]]"
        );
        assert_eq!(
            tag_line("", Verb::Plants, "gun").unwrap(),
            "@plants [[gun]]"
        );
        assert_eq!(tag_line("", Verb::Learns, "x"), None);
    }
}
