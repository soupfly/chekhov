//! The continuity checks. Each is a pure function of the project.

use std::collections::{HashMap, HashSet};

use crate::load::same_name;
use crate::{Project, Scene, Verb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    KnowledgeLeak,
    ImpossibleJourney,
    UnpaidSetup,
    MissingSetup,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::KnowledgeLeak => "Knowledge leak",
            Kind::ImpossibleJourney => "Impossible journey",
            Kind::UnpaidSetup => "Setup never paid off",
            Kind::MissingSetup => "Payoff with no setup",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub kind: Kind,
    /// Index into `Project::scenes`.
    pub scene: usize,
    pub message: String,
    /// Stays the same between runs, so a finding can later be dismissed.
    pub id: String,
}

/// Runs every check. Findings come back in reading order.
pub fn check(project: &Project) -> Vec<Finding> {
    let mut findings = knowledge_leaks(project);
    findings.extend(journeys(project));
    findings.extend(setups(project));
    findings.sort_by(|a, b| (a.scene, &a.id).cmp(&(b.scene, &b.id)));
    findings
}

/// Scene indexes in the order things happen; ties keep reading order.
fn story_order(scenes: &[Scene]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..scenes.len()).collect();
    order.sort_by_key(|&i| (scenes[i].day, i));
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

fn journeys(project: &Project) -> Vec<Finding> {
    // Travel times work in both directions.
    let mut travel: HashMap<(&str, &str), i64> = HashMap::new();
    for place in &project.places {
        for (to, days) in &place.travel {
            travel.insert((&place.id, to), *days);
            travel.entry((to, &place.id)).or_insert(*days);
        }
    }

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
                        "{who} gets from {from} (scene {}) to {place} in {}, but the trip takes {}.",
                        j + 1,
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
