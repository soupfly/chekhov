//! Small pieces used by several views.

use chekhov_core::Project;
use eframe::egui::{self, Color32};

use crate::Action;

/// A one-line box that keeps what is being typed until the writer leaves it.
/// Returns the new value each time it changes.
pub fn field(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    current: &str,
    hint: &str,
) -> Option<String> {
    let id = ui.make_persistent_id(id);
    // While the box has the keyboard, show exactly what was typed: the saved
    // value is trimmed, which would eat the space between two words.
    let typing = ui.memory(|m| m.has_focus(id));
    let mut text = ui
        .data(|d| d.get_temp::<String>(id))
        .filter(|_| typing)
        .unwrap_or_else(|| current.to_string());
    let response = ui.add(
        egui::TextEdit::singleline(&mut text)
            .id(id)
            .hint_text(hint)
            .desired_width(f32::INFINITY),
    );
    let changed = response.changed();
    ui.data_mut(|d| d.insert_temp(id, text.clone()));
    changed.then_some(text)
}

/// A text box with a button. Returns what was typed when the writer presses the
/// button or Enter. The box is cleared by whoever acts on it.
pub fn add_box(
    ui: &mut egui::Ui,
    text: &mut String,
    hint: &str,
    button: &str,
    focus: bool,
) -> Option<String> {
    ui.horizontal(|ui| {
        let field = ui.add(
            egui::TextEdit::singleline(text)
                .hint_text(hint)
                .desired_width(150.0),
        );
        if focus {
            field.request_focus();
        }
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let clicked = ui.button(button).clicked();
        ((clicked || enter) && !text.trim().is_empty()).then(|| text.clone())
    })
    .inner
}

/// "Scenes: 1 4 9", each a link.
pub fn scene_links(ui: &mut egui::Ui, label: &str, scenes: &[usize], actions: &mut Vec<Action>) {
    ui.horizontal_wrapped(|ui| {
        if !label.is_empty() {
            ui.label(label);
        }
        for &i in scenes {
            if ui.link((i + 1).to_string()).clicked() {
                actions.push(Action::OpenScene(i));
            }
        }
    });
}

pub fn place_name<'a>(project: &'a Project, id: &'a str) -> &'a str {
    project
        .places
        .iter()
        .find(|p| p.id == id)
        .map_or(id, |p| &p.name)
}

/// A colour for a name, the same every time. Colour is never the only sign:
/// the name is always written next to it.
pub fn color_of(name: &str, dark: bool) -> Color32 {
    const DARK: [(u8, u8, u8); 6] = [
        (40, 70, 100),
        (95, 60, 30),
        (45, 85, 50),
        (85, 50, 90),
        (95, 45, 45),
        (40, 85, 85),
    ];
    const LIGHT: [(u8, u8, u8); 6] = [
        (205, 225, 245),
        (250, 225, 195),
        (210, 240, 210),
        (235, 215, 240),
        (250, 215, 215),
        (200, 238, 238),
    ];
    let n = name
        .bytes()
        .fold(0usize, |a, b| a.wrapping_mul(31) + usize::from(b));
    let (r, g, b) = if dark { DARK[n % 6] } else { LIGHT[n % 6] };
    Color32::from_rgb(r, g, b)
}

pub fn count(n: usize, one: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {one}s")
    }
}
