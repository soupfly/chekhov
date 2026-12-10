//! The story model and continuity checks behind Chekhov. No user interface.

mod character;
mod check;
mod dismiss;
mod import;
mod load;
mod order;
mod save;
mod scene;
mod time;

pub use character::add_character;
pub use check::{check, Finding, Kind};
pub use dismiss::set_dismissed;
pub use import::{slug, split, write_project, ImportedScene, Manuscript};
pub use load::{LoadError, Project};
pub use save::{SaveError, TextFile};
pub use scene::{add_scene, delete_scene, move_scene, restore_scene, Direction};

/// One scene, as read from `scenes/<id>.md`. The prose itself is not kept.
#[derive(Debug, Clone)]
pub struct Scene {
    /// File name without `.md`.
    pub id: String,
    pub title: String,
    pub chapter: Option<String>,
    pub place: Option<String>,
    /// Everyone in the scene: the `present` list plus the POV character.
    pub present: Vec<String>,
    /// Story time in days, and whether the writer actually gave it.
    pub day: i64,
    pub dated: bool,
    pub tags: Vec<Tag>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    /// `None` for `@plants` and `@pays-off`.
    pub who: Option<String>,
    pub verb: Verb,
    /// The fact or setup named in `[[...]]`.
    pub target: String,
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
}

#[derive(Debug, Clone)]
pub struct Character {
    /// File name without `.md`.
    pub id: String,
    pub name: String,
    /// Facts known before the story starts.
    pub knows: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Place {
    /// File name without `.md`.
    pub id: String,
    /// Other place id and the days it takes to get there.
    pub travel: Vec<(String, i64)>,
}

/// Something in the files that could not be understood.
#[derive(Debug, Clone)]
pub struct Problem {
    pub file: String,
    pub message: String,
}
