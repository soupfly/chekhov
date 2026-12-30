//! The continuity checks. Each is a pure function of the project.

use std::collections::{HashMap, HashSet};

use crate::load::same_name;
use crate::{Project, Scene, Verb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    KnowledgeLeak,
    ImpossibleJourney,
    TwoPlaces,
    UnpaidSetup,
    MissingSetup,
    BeforeBirth,
    AfterDeath,
    TraitClash,
    BrokenChoice,
    Unreachable,
    NameSpelling,
    NotListed,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::KnowledgeLeak => "Knowledge leak",
            Kind::ImpossibleJourney => "Impossible journey",
            Kind::TwoPlaces => "In two places at once",
            Kind::UnpaidSetup => "Setup never paid off",
            Kind::MissingSetup => "Payoff with no setup",
            Kind::BeforeBirth => "Not born yet",
            Kind::AfterDeath => "Already dead",
            Kind::TraitClash => "Descriptions clash",
            Kind::BrokenChoice => "Choice leads nowhere",
            Kind::Unreachable => "Scene can't be reached",
            Kind::NameSpelling => "Possible misspelled name",
            Kind::NotListed => "Mentioned but not listed",
        }
    }

    /// A guess from the wording, rather than something that follows from what
    /// the writer recorded.
    pub fn is_hint(self) -> bool {
        matches!(self, Kind::NameSpelling | Kind::NotListed)
    }
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub kind: Kind,
    /// Index into `Project::scenes`.
    pub scene: usize,
    pub message: String,
    /// Stays the same between runs, so a finding can be dismissed.
    pub id: String,
}

/// Runs every check. Findings come back in reading order.
pub fn check(project: &Project) -> Vec<Finding> {
    let mut findings = knowledge_leaks(project);
    findings.extend(journeys(project));
    findings.extend(two_places(project));
    findings.extend(setups(project));
    findings.extend(lifetimes(project));
    findings.extend(traits(project));
    findings.extend(tag_slips(project));
    if project.settings.interactive {
        findings.extend(choices(project));
    }
    if project.settings.pattern_checks {
        findings.extend(spelling(project));
        findings.extend(unlisted(project));
    }
    findings.sort_by(|a, b| (a.scene, &a.id).cmp(&(b.scene, &b.id)));
    findings
}

/// Scene indexes in the order things happen; ties keep reading order.
pub(crate) fn story_order(scenes: &[Scene]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..scenes.len()).collect();
    order.sort_by_key(|&i| (scenes[i].day, scenes[i].minute.unwrap_or(0), i));
    order
}

fn knowledge_leaks(project: &Project) -> Vec<Finding> {
    let mut known: HashSet<(String, &str)> = HashSet::new();
    for character in &project.characters {
        for fact in &character.knows {
            known.insert((character.name.to_lowercase(), fact));
        }
    }

    let order = story_order(&project.scenes);
    let mut reported = HashSet::new();
    let mut findings = Vec::new();

    for (position, &i) in order.iter().enumerate() {
        let scene = &project.scenes[i];

        // Everything learned in a scene counts for the whole scene.
        for tag in &scene.tags {
            if let (Some(who), Verb::Learns) = (&tag.who, tag.verb) {
                known.insert((who.to_lowercase(), &tag.target));
            }
        }

        for tag in &scene.tags {
            let Some(who) = &tag.who else { continue };
            let does = match tag.verb {
                Verb::ActsOn => "acts on",
                Verb::LiesAbout => "lies about",
                _ => continue,
            };
            let key = (who.to_lowercase(), tag.target.as_str());
            if same_name(who, "reader") || known.contains(&key) || !reported.insert(key) {
                continue;
            }

            let learned_later = order[position + 1..].iter().copied().find(|&j| {
                project.scenes[j].tags.iter().any(|t| {
                    t.verb == Verb::Learns
                        && t.target == tag.target
                        && t.who.as_deref().is_some_and(|w| same_name(w, who))
                })
            });
            let rest = match learned_later {
                Some(j) => format!("doesn't learn it until scene {}", j + 1),
                None => "never learns it".to_string(),
            };

            findings.push(Finding {
                kind: Kind::KnowledgeLeak,
                scene: i,
                message: format!("{who} {does} {}, but {rest}.", tag.target),
                id: format!("leak:{}:{}:{}", scene.id, who.to_lowercase(), tag.target),
            });
        }
    }
    findings
}

/// Days between places. Travel times work in both directions.
fn travel_times(project: &Project) -> HashMap<(&str, &str), i64> {
    let mut travel: HashMap<(&str, &str), i64> = HashMap::new();
    for place in &project.places {
        for (to, days) in &place.travel {
            travel.insert((&place.id, to), *days);
            travel.entry((to, &place.id)).or_insert(*days);
        }
    }
    travel
}

fn place_name<'a>(project: &'a Project, id: &'a str) -> &'a str {
    project
        .places
        .iter()
        .find(|p| p.id == id)
        .map_or(id, |p| &p.name)
}

fn journeys(project: &Project) -> Vec<Finding> {
    let travel = travel_times(project);

    // Where each character was last seen.
    let mut last: HashMap<String, usize> = HashMap::new();
    let mut findings = Vec::new();

    for i in story_order(&project.scenes) {
        let scene = &project.scenes[i];
        let Some(place) = scene.place.as_deref() else {
            continue;
        };
        if !scene.dated {
            continue;
        }
        for who in &scene.present {
            let Some(j) = last.insert(who.to_lowercase(), i) else {
                continue;
            };
            let before = &project.scenes[j];
            let from = before.place.as_deref().unwrap_or_default();
            let Some(&needed) = travel.get(&(from, place)) else {
                continue;
            };
            let taken = scene.day - before.day;
            if from != place && taken < needed {
                findings.push(Finding {
                    kind: Kind::ImpossibleJourney,
                    scene: i,
                    message: format!(
                        "{who} gets from {} (scene {}) to {} in {}, but the trip takes {}.",
                        place_name(project, from),
                        j + 1,
                        place_name(project, place),
                        days(taken),
                        days(needed),
                    ),
                    id: format!("journey:{}:{}:{}", before.id, scene.id, who.to_lowercase()),
                });
            }
        }
    }
    findings
}

fn days(n: i64) -> String {
    if n == 1 {
        "1 day".into()
    } else {
        format!("{n} days")
    }
}

fn setups(project: &Project) -> Vec<Finding> {
    let mut planted = HashMap::new();
    let mut paid = HashMap::new();
    for (i, scene) in project.scenes.iter().enumerate() {
        for tag in &scene.tags {
            let map = match tag.verb {
                Verb::Plants => &mut planted,
                Verb::PaysOff => &mut paid,
                _ => continue,
            };
            map.entry(tag.target.as_str()).or_insert(i);
        }
    }

    let unpaid = planted
        .iter()
        .filter(|(name, _)| !paid.contains_key(*name))
        .map(|(name, &i)| Finding {
            kind: Kind::UnpaidSetup,
            scene: i,
            message: format!("{name} is set up here and never pays off."),
            id: format!("unpaid:{name}"),
        });
    let missing = paid
        .iter()
        .filter(|(name, _)| !planted.contains_key(*name))
        .map(|(name, &i)| Finding {
            kind: Kind::MissingSetup,
            scene: i,
            message: format!("{name} pays off here, but was never set up."),
            id: format!("missing:{name}"),
        });
    unpaid.chain(missing).collect()
}

/// The same person, the same day and time, two places. Without a time of day
/// there is nothing to compare: people move around in a day.
fn two_places(project: &Project) -> Vec<Finding> {
    let travel = travel_times(project);
    let mut seen: HashMap<(String, i64, u16), usize> = HashMap::new();
    let mut findings = Vec::new();
    for (i, scene) in project.scenes.iter().enumerate() {
        let (Some(place), Some(minute), true) = (&scene.place, scene.minute, scene.dated) else {
            continue;
        };
        for who in &scene.present {
            let j = *seen
                .entry((who.to_lowercase(), scene.day, minute))
                .or_insert(i);
            let other = &project.scenes[j];
            let Some(there) = &other.place else { continue };
            // Where there's a travel time, the journey check reports it.
            if there == place || travel.contains_key(&(there.as_str(), place.as_str())) {
                continue;
            }
            findings.push(Finding {
                kind: Kind::TwoPlaces,
                scene: i,
                message: format!(
                    "{who} is at {} here and at {} in scene {}, at the same time.",
                    place_name(project, place),
                    place_name(project, there),
                    j + 1
                ),
                id: format!("twice:{}:{}:{}", other.id, scene.id, who.to_lowercase()),
            });
        }
    }
    findings
}

fn lifetimes(project: &Project) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (i, scene) in project.scenes.iter().enumerate() {
        if !scene.dated {
            continue;
        }
        for who in &scene.present {
            let Some(person) = project.character(who) else {
                continue;
            };
            let (kind, message, key) = if person.born.is_some_and(|b| scene.day < b) {
                let message = format!("{who} is in this scene, but hasn't been born yet.");
                (Kind::BeforeBirth, message, "unborn")
            } else if person.died.is_some_and(|d| scene.day > d) {
                let message = format!("{who} is in this scene, but has already died.");
                (Kind::AfterDeath, message, "dead")
            } else {
                continue;
            };
            findings.push(Finding {
                kind,
                scene: i,
                message,
                id: format!("{key}:{}:{}", scene.id, who.to_lowercase()),
            });
        }
    }
    findings
}

fn traits(project: &Project) -> Vec<Finding> {
    // (who, trait) to its value and where that was said.
    let mut current: HashMap<(String, String), (String, Option<usize>)> = HashMap::new();
    for person in &project.characters {
        for (name, value) in &person.traits {
            current.insert(
                (person.name.to_lowercase(), name.to_lowercase()),
                (value.clone(), None),
            );
        }
    }
    let mut findings = Vec::new();
    for i in story_order(&project.scenes) {
        let scene = &project.scenes[i];
        for tag in &scene.tags {
            let (Some(who), Verb::Has | Verb::Now) = (&tag.who, tag.verb) else {
                continue;
            };
            let Some((name, value)) = tag.target.split_once(':') else {
                continue;
            };
            let (name, value) = (name.trim().to_lowercase(), value.trim());
            let key = (who.to_lowercase(), name.clone());
            match current.get(&key) {
                Some((before, at)) if tag.verb == Verb::Has && !same_name(before, value) => {
                    let source = match at {
                        Some(j) => format!("scene {}", j + 1),
                        None => "their page".to_string(),
                    };
                    findings.push(Finding {
                        kind: Kind::TraitClash,
                        scene: i,
                        message: format!(
                            "{who}'s {name} is \"{value}\" here, but \"{before}\" in {source}."
                        ),
                        id: format!("trait:{}:{}:{name}", scene.id, who.to_lowercase()),
                    });
                }
                _ => {
                    current.insert(key, (value.to_string(), Some(i)));
                }
            }
        }
    }
    findings
}

/// Checks for a story where each scene offers choices of where to go next.
fn choices(project: &Project) -> Vec<Finding> {
    let find = |text: &str| {
        project
            .scenes
            .iter()
            .position(|s| s.id == text || same_name(&s.title, text))
    };
    let mut findings = Vec::new();
    for (i, scene) in project.scenes.iter().enumerate() {
        for choice in &scene.choices {
            if find(choice).is_none() {
                findings.push(Finding {
                    kind: Kind::BrokenChoice,
                    scene: i,
                    message: format!("There's no scene called \"{choice}\"."),
                    id: format!("choice:{}:{choice}", scene.id),
                });
            }
        }
    }
    let mut reached = vec![false; project.scenes.len()];
    let mut waiting = vec![0];
    while let Some(i) = waiting.pop() {
        if i >= reached.len() || reached[i] {
            continue;
        }
        reached[i] = true;
        waiting.extend(project.scenes[i].choices.iter().filter_map(|c| find(c)));
    }
    for (i, scene) in project.scenes.iter().enumerate() {
        if !reached[i] {
            findings.push(Finding {
                kind: Kind::Unreachable,
                scene: i,
                message: "No choices lead here from the first scene.".to_string(),
                id: format!("unreachable:{}", scene.id),
            });
        }
    }
    findings
}

/// True if one letter added, dropped, changed or swapped turns `a` into `b`.
fn one_slip(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let start = short.iter().zip(&long).take_while(|(x, y)| x == y).count();
    match long.len() - short.len() {
        0 if start == short.len() => false,
        0 => {
            short[start + 1..] == long[start + 1..]
                || (start + 1 < short.len()
                    && short[start] == long[start + 1]
                    && short[start + 1] == long[start]
                    && short[start + 2..] == long[start + 2..])
        }
        1 => short[start..] == long[start + 1..],
        _ => false,
    }
}

/// A capitalised word that is one slip away from a name in the story.
fn spelling(project: &Project) -> Vec<Finding> {
    let names: Vec<&str> = project
        .characters
        .iter()
        .flat_map(|c| std::iter::once(&c.name).chain(&c.aliases))
        .chain(project.places.iter().map(|p| &p.name))
        .chain(project.items.iter().map(|i| &i.name))
        .flat_map(|n| n.split_whitespace())
        .collect();
    let mut reported = HashSet::new();
    let mut findings = Vec::new();
    for (i, scene) in project.scenes.iter().enumerate() {
        for word in &scene.proper_words {
            if word.chars().count() < 4 || names.iter().any(|n| same_name(n, word)) {
                continue;
            }
            let lower = word.to_lowercase();
            let near = names.iter().find(|name| {
                let name = name.to_lowercase();
                // A plural isn't a typo.
                name.chars().count() >= 4 && lower != format!("{name}s") && one_slip(&lower, &name)
            });
            if let Some(name) = near {
                if reported.insert(lower.clone()) {
                    findings.push(Finding {
                        kind: Kind::NameSpelling,
                        scene: i,
                        message: format!("\"{word}\" looks a lot like \"{name}\"."),
                        id: format!("spelling:{lower}"),
                    });
                }
            }
        }
    }
    findings
}

/// A name in a tag that is one slip away from another. Unlike `spelling`, this
/// looks only at what the writer recorded, so it is always on.
fn tag_slips(project: &Project) -> Vec<Finding> {
    let mut facts = Vec::new();
    let mut setups = Vec::new();
    let mut people = Vec::new();
    for (i, scene) in project.scenes.iter().enumerate() {
        for tag in &scene.tags {
            if tag.verb.is_about_a_fact() {
                facts.push((tag.target.as_str(), i));
            } else if matches!(tag.verb, Verb::Plants | Verb::PaysOff) {
                setups.push((tag.target.as_str(), i));
            }
            if let Some(who) = &tag.who {
                people.push((who.as_str(), i));
            }
        }
        people.extend(scene.present.iter().map(|who| (who.as_str(), i)));
    }
    for character in &project.characters {
        facts.extend(character.knows.iter().map(|f| (f.as_str(), 0)));
    }

    let known: Vec<&str> = project
        .characters
        .iter()
        .flat_map(|c| std::iter::once(&c.name).chain(&c.aliases))
        .map(String::as_str)
        .collect();
    let mut findings = Vec::new();
    let mut reported = HashSet::new();
    for &(who, scene) in &people {
        if same_name(who, "reader") || known.iter().any(|n| same_name(n, who)) {
            continue;
        }
        if let Some(name) = known.iter().find(|n| looks_like(who, n)) {
            if reported.insert(who.to_lowercase()) {
                findings.push(slip(scene, "who", who, name));
            }
        }
    }
    for (kind, used) in [("fact", facts), ("setup", setups)] {
        // How often each is used, and where first, in reading order.
        let mut names: Vec<(&str, usize, usize)> = Vec::new();
        for (name, scene) in used {
            match names.iter_mut().find(|n| n.0 == name) {
                Some(found) => found.1 += 1,
                None => names.push((name, 1, scene)),
            }
        }
        for (at, &(name, uses, scene)) in names.iter().enumerate() {
            // Only a one-off is likely to be a typo: of two, the later one.
            let meant = names
                .iter()
                .enumerate()
                .find(|(other, n)| uses == 1 && (n.1 > 1 || *other < at) && looks_like(name, n.0));
            if let Some((_, meant)) = meant {
                findings.push(slip(scene, kind, name, meant.0));
            }
        }
    }
    findings
}

/// One slip apart, and not short names, plurals or numbered ones, which are
/// often meant to differ.
fn looks_like(a: &str, b: &str) -> bool {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    a.chars().count() >= 4
        && b.chars().count() >= 4
        && a != format!("{b}s")
        && b != format!("{a}s")
        && digits(&a) == digits(&b)
        && one_slip(&a, &b)
}

fn slip(scene: usize, kind: &str, written: &str, meant: &str) -> Finding {
    Finding {
        kind: Kind::NameSpelling,
        scene,
        message: format!("\"{written}\" looks a lot like \"{meant}\". Did you mean that?"),
        id: format!("typo:{kind}:{}", written.to_lowercase()),
    }
}

/// A character named in the prose of a scene that doesn't list them.
/// Characters named in a scene's text but not listed as there. After importing
/// a finished draft, this is the quick way to fill in who's in each scene.
pub fn unlisted_names(project: &Project, scene_text: &str) -> Vec<String> {
    let words = crate::text::proper_words(crate::body(scene_text));
    let present = crate::list(scene_text, "present");
    let pov = crate::value(scene_text, "pov");
    project
        .characters
        .iter()
        .filter(|person| {
            let names = || std::iter::once(&person.name).chain(&person.aliases);
            let listed =
                names().any(|n| same_name(n, &pov) || present.iter().any(|p| same_name(p, n)));
            !listed && names().any(|n| mentions(&words, n))
        })
        .map(|person| person.name.clone())
        .collect()
}

/// Whether every part of `name` is among a scene's capitalised words.
fn mentions(words: &[String], name: &str) -> bool {
    let mut parts = name.split_whitespace().peekable();
    parts.peek().is_some() && parts.all(|part| words.iter().any(|w| same_name(w, part)))
}

fn unlisted(project: &Project) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (i, scene) in project.scenes.iter().enumerate() {
        // A scene with nobody listed hasn't been filled in yet.
        if scene.present.is_empty() {
            continue;
        }
        for person in &project.characters {
            let names = || std::iter::once(&person.name).chain(&person.aliases);
            let listed = names().any(|n| scene.present.iter().any(|p| same_name(p, n)));
            if !listed && names().any(|n| mentions(&scene.proper_words, n)) {
                findings.push(Finding {
                    kind: Kind::NotListed,
                    scene: i,
                    message: format!(
                        "{} is named here but not listed in \"present\".",
                        person.name
                    ),
                    id: format!("unlisted:{}:{}", scene.id, person.id),
                });
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::one_slip;

    #[test]
    fn spots_a_single_slip() {
        for (a, b) in [
            ("mara", "mraa"),
            ("jonah", "jonas"),
            ("ines", "innes"),
            ("mara", "mar"),
        ] {
            assert!(one_slip(a, b), "{a} {b}");
        }
        for (a, b) in [("mara", "mara"), ("jonah", "jane"), ("ines", "tom")] {
            assert!(!one_slip(a, b), "{a} {b}");
        }
    }
}
