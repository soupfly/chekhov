//! The story model and continuity checks behind Chekhov. No user interface.

pub mod analysis;
mod bring;
mod capture;
mod character;
mod check;
mod dismiss;
mod export;
mod header;
mod history;
mod import;
mod load;
mod names;
mod notebook;
mod order;
mod place;
mod rename;
mod save;
mod scene;
mod templates;
mod text;
mod time;
mod zip;

use std::collections::BTreeMap;
use std::path::PathBuf;

pub use bring::{import_csv, import_notes, import_scrivener};
pub use capture::Capture;
pub use character::add_character;
pub use check::{check, unlisted_names, Finding, Kind};
pub use dismiss::{set_dismissed, set_reason};
pub use export::{export, Format};
pub use header::{body, list, set_value, value};
pub use history::{
    branches, changes, create_branch, discard_branch, line_diff, merge_branch, restore_snapshot,
    snapshots, take_snapshot, Branch, Change, ChangeKind, Merge, Snapshot,
};
pub use import::{slug, split, write_project, ImportedScene, Manuscript};
pub use load::{LoadError, Project, Settings};
pub use notebook::{
    add_idea, add_item, ideas, import_comments, remove_idea, revision_list, save_filter,
    saved_filters, search, set_setting, share_with_series, Folder, Hit, Page, Task,
};
pub use place::{add_place, set_travel};
pub use rename::{rename_character, rename_fact, Renamed};
pub use save::{SaveError, TextFile};
pub use scene::{add_scene, delete_scene, move_scene, restore_scene, Direction};
pub use templates::{new_story, write_demo, write_sample, Sample, Template};
pub use text::word_count;
pub use time::Calendar;

/// Header values as written, for fields that are only shown or lightly used.
pub type Fields = BTreeMap<String, String>;

/// One scene, as read from `scenes/<id>.md`. The prose itself is not kept.
#[derive(Debug, Clone, Default)]
pub struct Scene {
    /// File name without `.md`.
    pub id: String,
    pub title: String,
    pub chapter: Option<String>,
    pub place: Option<String>,
    pub pov: Option<String>,
    /// Everyone in the scene: the `present` list plus the POV character.
    pub present: Vec<String>,
    /// Those of `present` whom the scene only calls by an alias.
    pub(crate) by_alias: Vec<String>,
    /// Story time in days, and whether the writer actually gave it.
    pub day: i64,
    pub dated: bool,
    /// Minutes after midnight, if a time of day was given.
    pub minute: Option<u16>,
    pub tags: Vec<Tag>,
    pub fields: Fields,
    /// Plot threads this scene belongs to.
    pub threads: Vec<String>,
    /// The writer's own labels, for filtering.
    pub labels: Vec<String>,
    /// In an interactive story, the scenes this one can lead to.
    pub choices: Vec<String>,
    /// Words of prose, not counting the header or tags.
    pub words: usize,
    /// Targets of `[[links]]` in the prose.
    pub links: Vec<String>,
    /// Notes to self: lines starting `TODO` or `%%`.
    pub notes: Vec<String>,
    /// Capitalised words in the prose; only kept when pattern checks are on.
    pub(crate) proper_words: Vec<String>,
}

impl Scene {
    /// A header value, or "" if it isn't there.
    pub fn field(&self, key: &str) -> &str {
        self.fields.get(key).map_or("", String::as_str)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    /// `None` for `@plants` and `@pays-off`.
    pub who: Option<String>,
    pub verb: Verb,
    /// What is named in `[[...]]`.
    pub target: String,
    /// The writer called `who` by an alias here.
    pub(crate) alias: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Learns,
    Suspects,
    WronglyBelieves,
    LiesAbout,
    ActsOn,
    Plants,
    PaysOff,
    /// Describes a trait: `@Mara has [[eyes: green]]`.
    Has,
    /// Changes a trait on purpose: `@Mara now [[eyes: blind]]`.
    Now,
    /// How they feel about someone: `@Mara feels [[Jonah: distrust]]`.
    Feels,
    /// A step in their arc: `@Mara arc [[admits she was wrong]]`.
    Arc,
}

impl Verb {
    pub const ALL: [Verb; 11] = [
        Verb::Learns,
        Verb::Suspects,
        Verb::WronglyBelieves,
        Verb::LiesAbout,
        Verb::ActsOn,
        Verb::Plants,
        Verb::PaysOff,
        Verb::Has,
        Verb::Now,
        Verb::Feels,
        Verb::Arc,
    ];

    /// The word used in a tag.
    pub fn word(self) -> &'static str {
        match self {
            Verb::Learns => "learns",
            Verb::Suspects => "suspects",
            Verb::WronglyBelieves => "wrongly-believes",
            Verb::LiesAbout => "lies-about",
            Verb::ActsOn => "acts-on",
            Verb::Plants => "plants",
            Verb::PaysOff => "pays-off",
            Verb::Has => "has",
            Verb::Now => "now",
            Verb::Feels => "feels",
            Verb::Arc => "arc",
        }
    }

    /// False for `@plants` and `@pays-off`, which aren't about a person.
    pub fn needs_who(self) -> bool {
        !matches!(self, Verb::Plants | Verb::PaysOff)
    }

    /// True for the verbs whose target is a fact.
    pub fn is_about_a_fact(self) -> bool {
        matches!(
            self,
            Verb::Learns | Verb::Suspects | Verb::WronglyBelieves | Verb::LiesAbout | Verb::ActsOn
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct Character {
    /// File name without `.md`.
    pub id: String,
    pub name: String,
    /// Facts known before the story starts.
    pub knows: Vec<String>,
    /// Day numbers, if the writer gave them.
    pub born: Option<i64>,
    pub died: Option<i64>,
    /// Starting traits, such as eye colour.
    pub traits: Vec<(String, String)>,
    /// Who they know at the start, and how they feel about them.
    pub relationships: Vec<(String, String)>,
    pub aliases: Vec<String>,
    pub labels: Vec<String>,
    pub fields: Fields,
    pub links: Vec<String>,
    /// The series folder this came from, if it isn't part of this story.
    pub shared: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct Place {
    /// File name without `.md`.
    pub id: String,
    pub name: String,
    /// Other place id and the days it takes to get there.
    pub travel: Vec<(String, i64)>,
    pub aliases: Vec<String>,
    pub labels: Vec<String>,
    pub fields: Fields,
    pub links: Vec<String>,
    pub shared: Option<PathBuf>,
}

/// Anything else worth a page: an object, a group, a rule of the world.
#[derive(Debug, Clone, Default)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub labels: Vec<String>,
    pub fields: Fields,
    pub links: Vec<String>,
    pub shared: Option<PathBuf>,
}

/// Something in the files that could not be understood.
#[derive(Debug, Clone)]
pub struct Problem {
    pub file: String,
    pub message: String,
}
