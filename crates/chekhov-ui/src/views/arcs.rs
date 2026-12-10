//! The shape of the story: tension, structure, character arcs, relationships
//! and pacing. These are for looking at, never errors.

use chekhov_core::analysis::{self, Structure};
use chekhov_core::{Folder, Page, Project};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Stroke, Vec2};

use crate::editor::Story;
use crate::widgets::scene_links;
use crate::Action;

#[derive(Clone, Copy, Default, PartialEq)]
enum Part {
    #[default]
    Tension,
    Structure,
    Characters,
    Relationships,
    Pacing,
}

#[derive(Default)]
pub struct State {
    part: Part,
    shape: usize,
    /// A second shape to compare with.
    other: Option<usize>,
    scene: Option<usize>,
}

pub fn show(ui: &mut egui::Ui, story: &Story, state: &mut State, actions: &mut Vec<Action>) {
    let (project, _) = &**story;
    egui::CentralPanel::default().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for (part, label) in [
                (Part::Tension, "Tension"),
                (Part::Structure, "Structure"),
                (Part::Characters, "Character arcs"),
                (Part::Relationships, "Relationships"),
                (Part::Pacing, "Pacing"),
            ] {
                ui.selectable_value(&mut state.part, part, label);
            }
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| match state.part {
                Part::Tension => tension(ui, project, actions),
                Part::Structure => structure(ui, project, state, actions),
                Part::Characters => characters(ui, project, actions),
                Part::Relationships => relationships(ui, project, state),
                Part::Pacing => pacing(ui, project, actions),
            });
    });
}

const ORANGE: Color32 = Color32::from_rgb(230, 140, 30);
const BLUE: Color32 = Color32::from_rgb(70, 140, 220);

fn tension(ui: &mut egui::Ui, project: &Project, actions: &mut Vec<Action>) {
    let any = project
        .scenes
        .iter()
        .any(|s| analysis::level(s, "tension").is_some() || analysis::level(s, "value").is_some());
    if !any {
        ui.label(
            "Give scenes a Tension (0 to 10) or Mood (-10 to 10) on their card to see the curve.",
        );
        return;
    }
    ui.horizontal(|ui| {
        ui.colored_label(ORANGE, "Orange, with circles: tension.");
        ui.colored_label(BLUE, "Blue, with squares: mood.");
    });
    let size = Vec2::new(ui.available_width().max(200.0), 260.0);
    let (response, painter) = ui.allocate_painter(size, egui::Sense::click());
    let rect = response.rect.shrink(14.0);
    let faint = ui.visuals().weak_text_color();
    let n = project.scenes.len();
    let x = |i: usize| rect.left() + rect.width() * (i as f32 + 0.5) / n as f32;
    // Both scales share the middle: -10 at the bottom, 10 at the top.
    let y = |v: f32| rect.center().y - v / 10.0 * rect.height() / 2.0;
    for level in [-10.0, 0.0, 10.0] {
        painter.line_segment(
            [
                Pos2::new(rect.left(), y(level)),
                Pos2::new(rect.right(), y(level)),
            ],
            Stroke::new(0.5, faint),
        );
        painter.text(
            Pos2::new(rect.left() - 2.0, y(level)),
            Align2::RIGHT_CENTER,
            level.to_string(),
            FontId::proportional(10.0),
            faint,
        );
    }
    for (key, color, square) in [("tension", ORANGE, false), ("value", BLUE, true)] {
        let points: Vec<Pos2> = project
            .scenes
            .iter()
            .enumerate()
            .filter_map(|(i, s)| analysis::level(s, key).map(|v| Pos2::new(x(i), y(v))))
            .collect();
        for pair in points.windows(2) {
            painter.line_segment([pair[0], pair[1]], Stroke::new(2.0, color));
        }
        for point in points {
            if square {
                let mark = egui::Rect::from_center_size(point, Vec2::splat(7.0));
                painter.rect_filled(mark, 0.0, color);
            } else {
                painter.circle_filled(point, 4.0, color);
            }
        }
    }
    let nearest = |p: Pos2| {
        let at = ((p.x - rect.left()) / rect.width() * n as f32).floor();
        (at.max(0.0) as usize).min(n - 1)
    };
    if response.clicked() {
        if let Some(p) = response.interact_pointer_pos() {
            actions.push(Action::OpenScene(nearest(p)));
        }
    }
    if let Some(p) = response.hover_pos() {
        let i = nearest(p);
        response.on_hover_text(format!("{}. {}", i + 1, project.scenes[i].title));
    }
}

fn all_shapes(project: &Project) -> Vec<Structure> {
    let mut shapes = analysis::structures();
    let own = std::fs::read_to_string(project.root.join("structure.txt")).ok();
    shapes.extend(own.as_deref().and_then(analysis::custom_structure));
    shapes
}

fn structure(ui: &mut egui::Ui, project: &Project, state: &mut State, actions: &mut Vec<Action>) {
    let shapes = all_shapes(project);
    state.shape = state.shape.min(shapes.len() - 1);
    ui.horizontal_wrapped(|ui| {
        ui.label("Shape");
        egui::ComboBox::from_id_salt("shape")
            .selected_text(&shapes[state.shape].name)
            .show_ui(ui, |ui| {
                for (i, shape) in shapes.iter().enumerate() {
                    ui.selectable_value(&mut state.shape, i, &shape.name);
                }
            });
        ui.label("compare with");
        let other = state.other.and_then(|i| shapes.get(i));
        egui::ComboBox::from_id_salt("shape-other")
            .selected_text(other.map_or("nothing", |s| &s.name))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.other, None, "nothing");
                for (i, shape) in shapes.iter().enumerate() {
                    ui.selectable_value(&mut state.other, Some(i), &shape.name);
                }
            });
    });
    ui.weak("To place a beat, type its name in the Beat box on a scene's card.");
    let chosen = std::iter::once(state.shape).chain(state.other);
    for shape in chosen.filter_map(|i| shapes.get(i)) {
        ui.add_space(8.0);
        ui.strong(&shape.name);
        egui::Grid::new(("beats", &shape.name))
            .striped(true)
            .show(ui, |ui| {
                for heading in ["Beat", "Usually", "In your story"] {
                    ui.strong(heading);
                }
                ui.end_row();
                for beat in analysis::beats(project, shape) {
                    ui.label(&beat.name);
                    ui.label(format!("{}%", beat.usual));
                    match (beat.scene, beat.actual) {
                        (Some(i), Some(at)) => {
                            let text = format!("{at}%, scene {}", i + 1);
                            if ui.link(text).clicked() {
                                actions.push(Action::OpenScene(i));
                            }
                        }
                        _ => {
                            ui.weak("not marked");
                        }
                    }
                    ui.end_row();
                }
            });
    }
    ui.add_space(8.0);
    if !project.root.join("structure.txt").exists()
        && ui
            .button("Make my own shape, starting from this one")
            .clicked()
    {
        let mut text = String::from("# One beat per line: name = how far through the story\n");
        for (name, at) in &shapes[state.shape].beats {
            text.push_str(&format!("{name} = {at}%\n"));
        }
        actions.push(Action::Change(Box::new(move |root| {
            std::fs::write(root.join("structure.txt"), text)
                .map(|()| "Made structure.txt in your story. Edit it in any text editor.".into())
                .map_err(|e| e.to_string())
        })));
    }
}

fn characters(ui: &mut egui::Ui, project: &Project, actions: &mut Vec<Action>) {
    if project.characters.is_empty() {
        ui.label("Add characters to follow their arcs.");
        return;
    }
    ui.weak("Add want:, need:, lie: and change: to a character's header. Mark steps in scenes with \"takes a step in their arc\".");
    for person in &project.characters {
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            if ui
                .link(egui::RichText::new(&person.name).strong())
                .clicked()
            {
                actions.push(Action::Open(Page {
                    folder: Folder::Characters,
                    id: person.id.clone(),
                    name: person.name.clone(),
                }));
            }
            for (key, label) in [
                ("want", "Wants"),
                ("need", "Needs"),
                ("lie", "Believes (wrongly)"),
                ("change", "Changes"),
            ] {
                if let Some(value) = person.fields.get(key) {
                    ui.label(format!("{label}: {value}"));
                }
            }
            for (i, step) in analysis::arc_steps(project, &person.name) {
                ui.horizontal_wrapped(|ui| {
                    if ui.link(format!("Scene {}", i + 1)).clicked() {
                        actions.push(Action::OpenScene(i));
                    }
                    ui.label(step);
                });
            }
        });
    }
}

fn relationships(ui: &mut egui::Ui, project: &Project, state: &mut State) {
    let count = project.scenes.len();
    if count == 0 {
        ui.label("There are no scenes yet.");
        return;
    }
    let mut scene = state.scene.unwrap_or(count - 1).min(count - 1) + 1;
    if ui
        .add(egui::Slider::new(&mut scene, 1..=count).text("scene"))
        .changed()
    {
        state.scene = Some(scene - 1);
    }
    ui.weak(format!("As of \"{}\"", project.scenes[scene - 1].title));
    let all = analysis::relationships_at(project, scene - 1);
    if all.is_empty() {
        ui.label("Nothing yet. Record one in a scene: @Mara feels [[Jonah: trust]]");
        return;
    }
    let mut people: Vec<&str> = Vec::new();
    for r in &all {
        for name in [r.from.as_str(), r.to.as_str()] {
            if !people.iter().any(|p| p.eq_ignore_ascii_case(name)) {
                people.push(name);
            }
        }
    }
    let width = ui.available_width().clamp(260.0, 640.0);
    let (response, painter) = ui.allocate_painter(Vec2::new(width, 340.0), egui::Sense::hover());
    let rect = response.rect;
    let at = |name: &str| {
        let i = people
            .iter()
            .position(|p| p.eq_ignore_ascii_case(name))
            .unwrap_or(0);
        let angle = i as f32 / people.len() as f32 * std::f32::consts::TAU;
        rect.center() + Vec2::new(angle.cos() * width * 0.36, angle.sin() * 130.0)
    };
    let text = ui.visuals().text_color();
    let line = ui.visuals().weak_text_color();
    for r in &all {
        let (from, to) = (at(&r.from), at(&r.to));
        painter.line_segment([from, to], Stroke::new(1.0, line));
        // A dot near the far end shows which way it points.
        painter.circle_filled(from + (to - from) * 0.82, 3.5, ORANGE);
        painter.text(
            from + (to - from) * 0.38,
            Align2::CENTER_CENTER,
            &r.feeling,
            FontId::proportional(12.0),
            ORANGE,
        );
    }
    for name in &people {
        let p = at(name);
        let label = painter.layout_no_wrap(name.to_string(), FontId::proportional(14.0), text);
        let box_ = egui::Rect::from_center_size(p, label.size() + Vec2::new(10.0, 6.0));
        painter.rect_filled(box_, 4.0, ui.visuals().extreme_bg_color);
        painter.galley(box_.min + Vec2::new(5.0, 3.0), label, text);
    }
    // The same in words.
    for r in &all {
        ui.label(format!("{} about {}: {}", r.from, r.to, r.feeling));
    }
}

fn bar(ui: &mut egui::Ui, share: f32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 10.0), egui::Sense::hover());
    let mut filled = rect;
    filled.set_width((width * share).max(1.0));
    ui.painter().rect_filled(filled, 2.0, BLUE);
}

fn pacing(ui: &mut egui::Ui, project: &Project, actions: &mut Vec<Action>) {
    let longest = project
        .scenes
        .iter()
        .map(|s| s.words)
        .max()
        .unwrap_or(0)
        .max(1);
    ui.strong("Scene length");
    egui::Grid::new("lengths").show(ui, |ui| {
        for (i, scene) in project.scenes.iter().enumerate() {
            if ui.link(format!("{}. {}", i + 1, scene.title)).clicked() {
                actions.push(Action::OpenScene(i));
            }
            bar(ui, scene.words as f32 / longest as f32, 220.0);
            ui.label(format!("{} words", scene.words));
            ui.weak(scene.field("kind"));
            ui.end_row();
        }
    });
    for (heading, rows) in [
        (
            "Point of view",
            analysis::balance(project, |s| s.pov.as_deref().unwrap_or_default()),
        ),
        (
            "Kind of scene",
            analysis::balance(project, |s| s.field("kind")),
        ),
    ] {
        ui.add_space(10.0);
        ui.strong(heading);
        if rows.is_empty() {
            ui.weak("Not recorded yet.");
            continue;
        }
        let total: usize = rows.iter().map(|r| r.1).sum();
        egui::Grid::new(heading).show(ui, |ui| {
            for (name, scenes, words) in rows {
                ui.label(name);
                bar(ui, scenes as f32 / total as f32, 220.0);
                ui.label(format!("{scenes} scenes, {words} words"));
                ui.end_row();
            }
        });
    }
    let quiet: Vec<usize> = (0..project.scenes.len())
        .filter(|&i| project.scenes[i].words == 0)
        .collect();
    if !quiet.is_empty() {
        scene_links(ui, "Nothing written yet in scenes:", &quiet, actions);
    }
}
