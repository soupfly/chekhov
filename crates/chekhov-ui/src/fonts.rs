//! The built-in font is missing many letters, so fonts already on the computer
//! are added behind it. The big Chinese, Japanese and Korean font is only loaded
//! for a story that needs it.

use std::sync::{Arc, OnceLock};

use chekhov_core::Project;
use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

/// Small fonts with wide coverage, tried in order.
const GENERAL: [&str; 4] = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
];

/// Noto comes first because the smaller Droid font has no Korean.
const CJK: [&str; 4] = [
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
];

static CONTEXT: OnceLock<egui::Context> = OnceLock::new();
static CJK_LOADED: OnceLock<()> = OnceLock::new();

fn install(context: &egui::Context, with_cjk: bool) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, paths: &[&str]| {
        let Some(bytes) = paths.iter().find_map(|p| std::fs::read(p).ok()) else {
            return;
        };
        fonts
            .font_data
            .insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .push(name.to_string());
        }
    };
    add("system", &GENERAL);
    if with_cjk {
        add("cjk", &CJK);
    }
    context.set_fonts(fonts);
}

pub fn add_fallbacks(context: &egui::Context) {
    let _ = CONTEXT.set(context.clone());
    install(context, false);
}

fn needs_cjk(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(c, '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7AF}' | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FFEF}')
    })
}

/// Loads the large font if the story's names or titles need it.
pub fn add_for_story(project: &Project) {
    let needed = needs_cjk(&project.title)
        || project.pages().iter().any(|p| needs_cjk(&p.name))
        || project.scenes.iter().any(|s| {
            let path = project.root.join("scenes").join(format!("{}.md", s.id));
            std::fs::read_to_string(path).is_ok_and(|t| needs_cjk(&t))
        });
    if needed {
        ask_for_cjk();
    }
}

fn ask_for_cjk() {
    if let Some(context) = CONTEXT.get() {
        CJK_LOADED.get_or_init(|| install(context, true));
    }
}

/// Called with text as it is typed.
pub fn notice(text: &str) {
    if CJK_LOADED.get().is_none() && needs_cjk(text) {
        ask_for_cjk();
    }
}
