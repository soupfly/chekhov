//! Everything the planning views show. Each is worked out from the project;
//! nothing here reads or writes files. Scenes are given by their index in
//! reading order.

use std::collections::HashMap;

use crate::check::story_order;
use crate::load::same_name;
use crate::{Project, Scene, Verb};

/// The name tags use for whoever is reading the book.
pub const READER: &str = "reader";

/// Where someone stands on one fact.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mind {
    #[default]
    Unaware,
    Suspects,
    WronglyBelieves,
    Knows,
}

impl Mind {
    pub fn label(self) -> &'static str {
        match self {
            Mind::Unaware => "doesn't know",
            Mind::Suspects => "suspects",
            Mind::WronglyBelieves => "has it wrong",
            Mind::Knows => "knows",
        }
    }
}

/// One person's relation to one fact in one scene.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cell {
    /// After anything that happens in the scene.
    pub mind: Mind,
    /// Their mind changes here.
    pub changes: bool,
    pub acts: bool,
    pub lies: bool,
    /// They act or lie on something they don't know.
    pub leak: bool,
}

#[derive(Debug, Clone)]
pub struct KnowledgeRow {
    pub who: String,
    /// One for each scene, in reading order.
    pub cells: Vec<Cell>,
}

/// Every fact mentioned in a tag or a character's `knows`, sorted.
pub fn facts(project: &Project) -> Vec<String> {
    let tagged = project
        .scenes
        .iter()
        .flat_map(|s| &s.tags)
        .filter(|t| t.verb.is_about_a_fact())
        .map(|t| t.target.clone());
    let mut facts: Vec<String> = project
        .characters
        .iter()
        .flat_map(|c| c.knows.iter().cloned())
        .chain(tagged)
        .collect();
    facts.sort();
    facts.dedup();
    facts
}

/// Everyone who has a fact tag, plus anyone who knows the fact from the start.
fn involved(project: &Project, fact: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut add = |name: &str| {
        if !same_name(name, READER) && !names.iter().any(|n| same_name(n, name)) {
            names.push(name.to_string());
        }
    };
    for c in &project.characters {
        if c.knows.iter().any(|k| k == fact) {
            add(&c.name);
        }
    }
    for tag in project.scenes.iter().flat_map(|s| &s.tags) {
        if tag.verb.is_about_a_fact() && tag.target == fact {
            if let Some(who) = &tag.who {
                add(who);
            }
        }
    }
    names
}

/// How one fact spreads. The reader comes first and learns in reading order;
/// characters learn in story order, so flashbacks work.
pub fn knowledge(project: &Project, fact: &str) -> Vec<KnowledgeRow> {
    let reading: Vec<usize> = (0..project.scenes.len()).collect();
    let story = story_order(&project.scenes);
    let row = |who: String, order: &[usize]| {
        let mut mind = Mind::Unaware;
        if project
            .character(&who)
            .is_some_and(|c| c.knows.iter().any(|k| k == fact))
        {
            mind = Mind::Knows;
        }
        let mut cells = vec![Cell::default(); project.scenes.len()];
        for &i in order {
            let before = mind;
            let mut cell = Cell::default();
            let mine = project.scenes[i].tags.iter().filter(|t| {
                t.target == fact && t.who.as_deref().is_some_and(|w| same_name(w, &who))
            });
            for tag in mine {
                match tag.verb {
                    Verb::Learns => mind = Mind::Knows,
                    // A hunch doesn't undo knowing.
                    Verb::Suspects if mind != Mind::Knows => mind = Mind::Suspects,
                    Verb::WronglyBelieves => mind = Mind::WronglyBelieves,
                    Verb::ActsOn => cell.acts = true,
                    Verb::LiesAbout => cell.lies = true,
                    _ => {}
                }
            }
            cell.mind = mind;
            cell.changes = mind != before;
            cell.leak = (cell.acts || cell.lies) && mind != Mind::Knows && who != READER;
            cells[i] = cell;
        }
        KnowledgeRow { who, cells }
    };
    let mut rows = vec![row(READER.to_string(), &reading)];
    rows.extend(involved(project, fact).into_iter().map(|w| row(w, &story)));
    rows
}

/// What someone knows or believes by the end of a scene.
pub fn knowledge_at(project: &Project, who: &str, scene: usize) -> Vec<(String, Mind)> {
    facts(project)
        .into_iter()
        .filter_map(|fact| {
            let rows = knowledge(project, &fact);
            let row = rows.into_iter().find(|r| same_name(&r.who, who))?;
            let mind = row.cells.get(scene)?.mind;
            (mind != Mind::Unaware).then_some((fact, mind))
        })
        .collect()
}

/// The scenes up to and including `scene`, in the order they happen.
fn happened_by(project: &Project, scene: usize) -> impl Iterator<Item = usize> {
    let order = story_order(&project.scenes);
    let end = order.iter().position(|&i| i == scene).map_or(0, |p| p + 1);
    order.into_iter().take(end)
}

/// A character's traits as of a scene.
pub fn traits_at(project: &Project, who: &str, scene: usize) -> Vec<(String, String)> {
    let mut traits: Vec<(String, String)> = project
        .character(who)
        .map(|c| c.traits.clone())
        .unwrap_or_default();
    for i in happened_by(project, scene) {
        for tag in &project.scenes[i].tags {
            let about = tag.who.as_deref().is_some_and(|w| same_name(w, who));
            if !about || !matches!(tag.verb, Verb::Has | Verb::Now) {
                continue;
            }
            if let Some((name, value)) = tag.target.split_once(':') {
                let (name, value) = (name.trim(), value.trim().to_string());
                match traits.iter_mut().find(|(n, _)| same_name(n, name)) {
                    Some(found) => found.1 = value,
                    None => traits.push((name.to_string(), value)),
                }
            }
        }
    }
    traits
}

/// How one person feels about another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relationship {
    pub from: String,
    pub to: String,
    pub feeling: String,
}

/// Everyone's relationships as of a scene.
pub fn relationships_at(project: &Project, scene: usize) -> Vec<Relationship> {
    let mut all: Vec<Relationship> = Vec::new();
    let mut set = |from: &str, to: &str, feeling: &str| {
        let (to, feeling) = (to.trim(), feeling.trim());
        match all
            .iter_mut()
            .find(|r| same_name(&r.from, from) && same_name(&r.to, to))
        {
            Some(r) => r.feeling = feeling.to_string(),
            None => all.push(Relationship {
                from: from.to_string(),
                to: to.to_string(),
                feeling: feeling.to_string(),
            }),
        }
    };
    for c in &project.characters {
        for (to, feeling) in &c.relationships {
            set(&c.name, to, feeling);
        }
    }
    for i in happened_by(project, scene) {
        for tag in &project.scenes[i].tags {
            if let (Some(who), Verb::Feels) = (&tag.who, tag.verb) {
                if let Some((to, feeling)) = tag.target.split_once(':') {
                    set(who, to, feeling);
                }
            }
        }
    }
    all
}

/// A setup or promise, with the scenes that plant it and pay it off.
#[derive(Debug, Clone)]
pub struct Setup {
    pub name: String,
    pub planted: Vec<usize>,
    pub paid: Vec<usize>,
}

pub fn setups(project: &Project) -> Vec<Setup> {
    let mut all: Vec<Setup> = Vec::new();
    for (i, scene) in project.scenes.iter().enumerate() {
        for tag in &scene.tags {
            if !matches!(tag.verb, Verb::Plants | Verb::PaysOff) {
                continue;
            }
            let at = match all.iter().position(|s| s.name == tag.target) {
                Some(at) => at,
                None => {
                    all.push(Setup {
                        name: tag.target.clone(),
                        planted: Vec::new(),
                        paid: Vec::new(),
                    });
                    all.len() - 1
                }
            };
            if tag.verb == Verb::Plants {
                all[at].planted.push(i);
            } else {
                all[at].paid.push(i);
            }
        }
    }
    all
}

/// A plot thread: the scenes whose header lists it in `threads:`.
#[derive(Debug, Clone)]
pub struct Thread {
    pub name: String,
    pub scenes: Vec<usize>,
    /// Things worth a look. Information, not mistakes.
    pub notes: Vec<String>,
}

pub fn threads(project: &Project) -> Vec<Thread> {
    let mut all: Vec<Thread> = Vec::new();
    for (i, scene) in project.scenes.iter().enumerate() {
        for name in &scene.threads {
            match all.iter_mut().find(|t| same_name(&t.name, name)) {
                Some(thread) => thread.scenes.push(i),
                None => all.push(Thread {
                    name: name.clone(),
                    scenes: vec![i],
                    notes: Vec::new(),
                }),
            }
        }
    }
    let count = project.scenes.len();
    // A quarter of the book without a mention is a long silence.
    let long = (count / 4).max(4);
    for thread in &mut all {
        let gap = thread
            .scenes
            .windows(2)
            .map(|w| (w[1] - w[0] - 1, w[0], w[1]))
            .max();
        if let Some((length, from, to)) = gap.filter(|g| g.0 >= long) {
            thread.notes.push(format!(
                "Not seen for {length} scenes, between scene {} and scene {}.",
                from + 1,
                to + 1
            ));
        }
        let last = *thread.scenes.last().unwrap_or(&0);
        if count - 1 - last >= long {
            thread
                .notes
                .push(format!("Last seen in scene {}. Is it dropped?", last + 1));
        }
        if thread.scenes.len() == 1 {
            thread.notes.push("Only in one scene.".to_string());
        }
    }
    all
}

/// Where each scene starts, from 0 to 1, measured in words if there are any.
pub fn positions(project: &Project) -> Vec<f32> {
    let total: usize = project.scenes.iter().map(|s| s.words).sum();
    let mut before = 0;
    project
        .scenes
        .iter()
        .enumerate()
        .map(|(i, scene)| {
            let at = if total == 0 {
                i as f32 / project.scenes.len() as f32
            } else {
                before as f32 / total as f32
            };
            before += scene.words;
            at
        })
        .collect()
}

/// A story shape: named beats and how far through they usually fall.
#[derive(Debug, Clone)]
pub struct Structure {
    pub name: String,
    pub beats: Vec<(String, u8)>,
}

/// The built-in shapes. The positions are common rules of thumb.
pub fn structures() -> Vec<Structure> {
    let make = |name: &str, beats: &[(&str, u8)]| Structure {
        name: name.to_string(),
        beats: beats.iter().map(|(b, p)| (b.to_string(), *p)).collect(),
    };
    vec![
        make(
            "Three acts",
            &[
                ("Inciting incident", 12),
                ("First turning point", 25),
                ("Midpoint", 50),
                ("Second turning point", 75),
                ("Climax", 90),
            ],
        ),
        make(
            "Save the Cat",
            &[
                ("Opening image", 0),
                ("Catalyst", 10),
                ("Break into two", 20),
                ("Midpoint", 50),
                ("All is lost", 68),
                ("Break into three", 77),
                ("Finale", 85),
                ("Final image", 99),
            ],
        ),
        make(
            "Hero's Journey",
            &[
                ("Ordinary world", 0),
                ("Call to adventure", 10),
                ("Crossing the threshold", 25),
                ("Ordeal", 50),
                ("Reward", 60),
                ("The road back", 75),
                ("Resurrection", 90),
                ("Return", 98),
            ],
        ),
        make(
            "Story Grid",
            &[
                ("Inciting incident", 5),
                ("Progressive complications", 25),
                ("Crisis", 75),
                ("Climax", 85),
                ("Resolution", 95),
            ],
        ),
        make(
            "Kishōtenketsu",
            &[
                ("Introduction (ki)", 0),
                ("Development (shō)", 25),
                ("Twist (ten)", 50),
                ("Conclusion (ketsu)", 75),
            ],
        ),
    ]
}

/// The writer's own shape, from lines like `Midpoint = 50%`.
pub fn custom_structure(text: &str) -> Option<Structure> {
    let beats: Vec<(String, u8)> = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| {
            let (name, at) = l.rsplit_once('=')?;
            let at: u8 = at.trim().trim_end_matches('%').trim().parse().ok()?;
            (at <= 100 && !name.trim().is_empty()).then(|| (name.trim().to_string(), at))
        })
        .collect();
    (!beats.is_empty()).then(|| Structure {
        name: "My own".to_string(),
        beats,
    })
}

/// One beat, where it usually falls, and the scene marked as it, if any.
#[derive(Debug, Clone)]
pub struct Beat {
    pub name: String,
    pub usual: u8,
    pub scene: Option<usize>,
    /// How far through the story that scene starts.
    pub actual: Option<u8>,
}

/// A scene is marked with `beat: Midpoint` in its header.
pub fn beats(project: &Project, structure: &Structure) -> Vec<Beat> {
    let positions = positions(project);
    structure
        .beats
        .iter()
        .map(|(name, usual)| {
            let scene = project
                .scenes
                .iter()
                .position(|s| same_name(s.field("beat"), name));
            Beat {
                name: name.clone(),
                usual: *usual,
                scene,
                actual: scene.map(|i| (positions[i] * 100.0).round() as u8),
            }
        })
        .collect()
}

/// A number from a scene's header, such as `tension: 7`.
pub fn level(scene: &Scene, key: &str) -> Option<f32> {
    scene
        .field(key)
        .trim_start_matches('+')
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(-10.0, 10.0))
}

/// The steps of one character's arc, tagged `@Name arc [[...]]`.
pub fn arc_steps(project: &Project, who: &str) -> Vec<(usize, String)> {
    project
        .scenes
        .iter()
        .enumerate()
        .flat_map(|(i, s)| s.tags.iter().map(move |t| (i, t)))
        .filter(|(_, t)| t.verb == Verb::Arc && t.who.as_deref().is_some_and(|w| same_name(w, who)))
        .map(|(i, t)| (i, t.target.clone()))
        .collect()
}

/// Scenes and words for each distinct value, biggest first.
pub fn balance<'a>(
    project: &'a Project,
    value: impl Fn(&'a Scene) -> &'a str,
) -> Vec<(String, usize, usize)> {
    let mut totals: HashMap<&str, (usize, usize)> = HashMap::new();
    for scene in &project.scenes {
        let key = value(scene);
        if !key.is_empty() {
            let entry = totals.entry(key).or_default();
            entry.0 += 1;
            entry.1 += scene.words;
        }
    }
    let mut all: Vec<(String, usize, usize)> = totals
        .into_iter()
        .map(|(k, (scenes, words))| (k.to_string(), scenes, words))
        .collect();
    all.sort_by(|a, b| (b.1, b.2, &a.0).cmp(&(a.1, a.2, &b.0)));
    all
}

/// What a ripple view starts from.
#[derive(Debug, Clone, Copy)]
pub enum Subject<'a> {
    Scene(usize),
    Fact(&'a str),
}

/// Every scene that depends on a scene or a fact, and why.
pub fn ripple(project: &Project, subject: Subject) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    match subject {
        Subject::Fact(fact) => {
            for (i, scene) in project.scenes.iter().enumerate() {
                for tag in scene.tags.iter().filter(|t| t.target == fact) {
                    if let Some(who) = &tag.who {
                        let does = tag.verb.word().replace('-', " ");
                        found.push((i, format!("{who} {does} it")));
                    }
                }
            }
        }
        Subject::Scene(at) => {
            let Some(source) = project.scenes.get(at) else {
                return found;
            };
            let order = story_order(&project.scenes);
            let here = order.iter().position(|&i| i == at).unwrap_or(0);
            for (i, scene) in project.scenes.iter().enumerate() {
                if i == at {
                    continue;
                }
                let anchored = scene.field("when").ends_with(&format!(" {}", source.id));
                if anchored {
                    found.push((i, "its time is counted from this scene".to_string()));
                }
                if scene.choices.iter().any(|c| c == &source.id) {
                    found.push((i, "offers a choice that leads here".to_string()));
                }
                let later = order.iter().position(|&j| j == i).unwrap_or(0) > here;
                for tag in &source.tags {
                    if tag.verb == Verb::Learns && later {
                        let uses = scene.tags.iter().any(|t| {
                            matches!(t.verb, Verb::ActsOn | Verb::LiesAbout)
                                && t.target == tag.target
                                && t.who == tag.who
                        });
                        if uses {
                            let who = tag.who.as_deref().unwrap_or_default();
                            found.push((i, format!("{who} uses \"{}\", learned here", tag.target)));
                        }
                    }
                    let partner = match tag.verb {
                        Verb::Plants => Verb::PaysOff,
                        Verb::PaysOff => Verb::Plants,
                        _ => continue,
                    };
                    if scene
                        .tags
                        .iter()
                        .any(|t| t.verb == partner && t.target == tag.target)
                    {
                        let what = if partner == Verb::PaysOff {
                            "pays off"
                        } else {
                            "sets up"
                        };
                        found.push((i, format!("{what} \"{}\"", tag.target)));
                    }
                }
                let shared: Vec<&str> = scene
                    .threads
                    .iter()
                    .filter(|t| source.threads.contains(t))
                    .map(String::as_str)
                    .collect();
                if !shared.is_empty() {
                    found.push((i, format!("same thread: {}", shared.join(", "))));
                }
            }
        }
    }
    found.dedup();
    found
}

/// Whether a scene matches a filter such as `pov:Mara status:draft ferry`.
/// Every term has to match.
pub fn matches(scene: &Scene, filter: &str) -> bool {
    let has = |list: &[String], wanted: &str| list.iter().any(|v| v.to_lowercase() == wanted);
    filter
        .to_lowercase()
        .split_whitespace()
        .all(|term| match term.split_once(':') {
            Some(("label", v)) => has(&scene.labels, v),
            Some(("thread", v)) => has(&scene.threads, v),
            Some(("who", v)) => scene.present.iter().any(|p| p.to_lowercase().contains(v)),
            Some(("pov", v)) => scene
                .pov
                .as_ref()
                .is_some_and(|p| p.to_lowercase().contains(v)),
            Some(("place", v)) => scene.place.as_ref().is_some_and(|p| p.contains(v)),
            Some((key, v)) => scene.field(key).to_lowercase().contains(v),
            None => {
                scene.title.to_lowercase().contains(term)
                    || scene.field("summary").to_lowercase().contains(term)
            }
        })
}
