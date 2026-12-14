//! New stories: empty, a branching story, a tabletop campaign, or one of the samples.

use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    Novel,
    Interactive,
    Campaign,
}

impl Template {
    pub const ALL: [Template; 3] = [Template::Novel, Template::Interactive, Template::Campaign];

    pub fn label(self) -> &'static str {
        match self {
            Template::Novel => "Novel",
            Template::Interactive => "Interactive story",
            Template::Campaign => "Tabletop campaign",
        }
    }

    /// Settings for `project.toml`, and the files to start with.
    fn contents(self) -> (&'static str, &'static [(&'static str, &'static str)]) {
        match self {
            Template::Novel => ("", &[]),
            Template::Interactive => (
                "interactive = true\n",
                &[
                    (
                        "scenes/001-the-door.md",
                        "---\ntitle: The door\nchoices: [002-go-in, 003-walk-away]\n---\n\nThe door is open.\n\n%% List where each scene can lead after \"choices:\".\n",
                    ),
                    (
                        "scenes/002-go-in.md",
                        "---\ntitle: Go in\nchoices: []\n---\n\nIt is dark inside.\n",
                    ),
                    (
                        "scenes/003-walk-away.md",
                        "---\ntitle: Walk away\nchoices: []\n---\n\nSome doors are best left.\n",
                    ),
                ],
            ),
            Template::Campaign => (
                "",
                &[
                    (
                        "scenes/001-session-one.md",
                        "---\ntitle: \"Session one\"\nchapter: Act one\nplace: The village\npresent: [The miller]\nthreads: [The missing bell]\nsummary: The players arrive and hear about the bell.\ngoal: Hook the players\n---\n\n@plants [[cracked-bell]]\n\n%% Each scene is an encounter or a session. Threads are quests.\n",
                    ),
                    (
                        "characters/the-miller.md",
                        "---\nname: The miller\nknows: [who-took-the-bell]\nwant: To keep their child out of it\nlabels: [npc]\n---\n\n",
                    ),
                    (
                        "places/the-village.md",
                        "---\nname: The village\n---\n\n",
                    ),
                ],
            ),
        }
    }
}

fn write_files(root: &Path, files: &[(&str, &str)]) -> io::Result<()> {
    for (path, text) in files {
        let path = root.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)?;
    }
    Ok(())
}

/// Makes the folder for a new story. It must not exist, or must be empty.
fn claim(root: &Path) -> io::Result<()> {
    if root.exists() && fs::read_dir(root)?.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "there is already something in that folder",
        ));
    }
    fs::create_dir_all(root)
}

/// A new story with nothing in it.
pub(crate) fn empty_story(root: &Path, title: &str) -> io::Result<()> {
    new_story(root, title, Template::Novel)
}

pub fn new_story(root: &Path, title: &str, template: Template) -> io::Result<()> {
    let title: String = title
        .chars()
        .map(|c| if c == '"' { '\'' } else { c })
        .filter(|c| !c.is_control())
        .collect();
    let title = title.trim();
    if title.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "type a title first",
        ));
    }
    claim(root)?;
    let (settings, files) = template.contents();
    fs::create_dir_all(root.join("scenes"))?;
    write_files(root, files)?;
    // Backups and snapshots are local; the story itself is what's worth
    // putting under version control.
    fs::write(root.join(".gitignore"), ".chekhov/\n")?;
    fs::write(
        root.join("project.toml"),
        format!("format_version = 1\ntitle = \"{title}\"\n{settings}"),
    )
}

macro_rules! sample {
    ($dir:literal: $($path:literal),* $(,)?) => {
        &[$(($path, include_str!(concat!("../../../examples/", $dir, "/", $path)))),*]
    };
}

/// The sample stories that come with Chekhov, built into the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sample {
    /// A short story with four mistakes planted on purpose.
    SaltRoad,
    /// Science fiction, with no mistakes, to look at for reference.
    SalvageRights,
    /// A mystery, with no mistakes, to look at for reference.
    LowTide,
}

impl Sample {
    pub const ALL: [Sample; 3] = [Sample::SaltRoad, Sample::SalvageRights, Sample::LowTide];

    pub fn label(self) -> &'static str {
        match self {
            Sample::SaltRoad => "The Salt Road (find the mistakes)",
            Sample::SalvageRights => "Salvage Rights (science fiction)",
            Sample::LowTide => "Low Tide at the Larkspur (mystery)",
        }
    }

    /// The folder name a copy is given.
    pub fn folder(self) -> &'static str {
        match self {
            Sample::SaltRoad => "chekhov-sample",
            Sample::SalvageRights => "salvage-rights",
            Sample::LowTide => "low-tide",
        }
    }

    /// The folder under `examples/` it is built from.
    pub fn source(self) -> &'static str {
        match self {
            Sample::SaltRoad => "demo-novel",
            Sample::SalvageRights => "salvage-rights",
            Sample::LowTide => "low-tide",
        }
    }

    pub fn files(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Sample::SaltRoad => SALT_ROAD,
            Sample::SalvageRights => SALVAGE_RIGHTS,
            Sample::LowTide => LOW_TIDE,
        }
    }
}

const SALT_ROAD: &[(&str, &str)] = sample!["demo-novel":
    "project.toml",
    "scenes/01-the-salt-market.md",
    "scenes/02-lantern-night.md",
    "scenes/03-the-ridge-path.md",
    "scenes/04-the-ferry.md",
    "scenes/05-the-woman-at-the-shrine.md",
    "scenes/06-the-old-well.md",
    "scenes/07-under-the-altar.md",
    "scenes/08-twenty-years-earlier.md",
    "scenes/09-the-crossing.md",
    "scenes/10-salt.md",
    "characters/ines.md",
    "characters/jonah.md",
    "characters/mara.md",
    "characters/old-tom.md",
    "places/harbor.md",
    "places/ridge-shrine.md",
    "places/salt-market.md",
    "facts/lullaby.md",
    "facts/sisters.md",
    "facts/well-key.md",
];

const SALVAGE_RIGHTS: &[(&str, &str)] = sample!["salvage-rights":
    "project.toml",
    "README.md",
    "filters.txt",
    "ideas.md",
    "scenes/01-last-call-at-cadence.md",
    "scenes/02-the-drift.md",
    "scenes/03-perpetua.md",
    "scenes/04-waking-dr-arden.md",
    "scenes/05-twenty-two-years-earlier.md",
    "scenes/06-the-hull-bid.md",
    "scenes/07-the-vault.md",
    "scenes/08-pod-seven.md",
    "scenes/09-lantern.md",
    "scenes/10-cadence-again.md",
    "characters/arden.md",
    "characters/ferro.md",
    "characters/iris.md",
    "characters/juno.md",
    "characters/sabine.md",
    "characters/teo.md",
    "characters/vell.md",
    "places/cadence-station.md",
    "places/halcyon-moth.md",
    "places/perpetua.md",
    "items/docking-clamp.md",
    "items/old-beacon.md",
    "facts/combine-coming.md",
    "facts/company-ordered-scuttle.md",
    "facts/juno-mother-aboard.md",
    "facts/vault-status.md",
];

const LOW_TIDE: &[(&str, &str)] = sample!["low-tide":
    "project.toml",
    "README.md",
    "filters.txt",
    "ideas.md",
    "scenes/01-the-storm.md",
    "scenes/02-the-empty-frame.md",
    "scenes/03-inspector-daunt.md",
    "scenes/04-two-summers-ago.md",
    "scenes/05-the-causeway.md",
    "scenes/06-the-boiler-room.md",
    "scenes/07-what-mrs-marsh-does.md",
    "scenes/08-who-knew.md",
    "scenes/09-the-truro-ferry.md",
    "scenes/10-off-season.md",
    "characters/constance.md",
    "characters/daunt.md",
    "characters/gerald.md",
    "characters/kemble.md",
    "characters/lydia.md",
    "characters/nell.md",
    "characters/peter.md",
    "places/brannoc-island.md",
    "places/gullhaven-quay.md",
    "places/larkspur-hotel.md",
    "items/peters-coat.md",
    "items/the-painting.md",
    "items/tide-table.md",
    "facts/kemble-on-island.md",
    "facts/lydia-is-assessor.md",
    "facts/painting-already-a-copy.md",
    "facts/peter-sold-original.md",
    "facts/who-took-the-painting.md",
];

/// Writes a sample story into an empty folder.
pub fn write_sample(root: &Path, sample: Sample) -> io::Result<()> {
    claim(root)?;
    write_files(root, sample.files())?;
    fs::write(root.join(".gitignore"), ".chekhov/\n")
}

/// Writes the first sample story, with its planted mistakes, into an empty folder.
pub fn write_demo(root: &Path) -> io::Result<()> {
    write_sample(root, Sample::SaltRoad)
}
