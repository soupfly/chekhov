//! New stories: empty, a branching story, a tabletop campaign, or the sample.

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

macro_rules! demo {
    ($($path:literal),* $(,)?) => {
        &[$(($path, include_str!(concat!("../../../examples/demo-novel/", $path)))),*]
    };
}

/// The sample story that comes with Chekhov, built into the program.
const DEMO: &[(&str, &str)] = demo![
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

/// Writes the sample story into an empty folder.
pub fn write_demo(root: &Path) -> io::Result<()> {
    claim(root)?;
    write_files(root, DEMO)
}
