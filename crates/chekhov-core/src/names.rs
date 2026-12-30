//! One spelling for each person, fact and setup.
//!
//! Writers call people by nicknames and don't always capitalise the same way.
//! Once a story is read, every such spelling is swapped for a single one, so
//! the checks and views can compare names directly. The files are not touched.

use std::collections::HashMap;

use crate::analysis::READER;
use crate::load::same_name;
use crate::{Character, Scene, Verb};

/// The character's own name, and whether `written` was one of their aliases.
/// An alias that two characters share could be either, so it is left alone.
fn person(characters: &[Character], written: &str) -> Option<(String, bool)> {
    if same_name(written, READER) {
        return Some((READER.to_string(), false));
    }
    if let Some(c) = characters.iter().find(|c| same_name(&c.name, written)) {
        return Some((c.name.clone(), false));
    }
    let mut called = characters
        .iter()
        .filter(|c| c.aliases.iter().any(|a| same_name(a, written)));
    match (called.next(), called.next()) {
        (Some(c), None) => Some((c.name.clone(), true)),
        _ => None,
    }
}

/// The first spelling seen of each name, ignoring capitals.
#[derive(Default)]
struct Spellings(HashMap<String, String>);

impl Spellings {
    fn settle(&mut self, name: &mut String) {
        let first = self.0.entry(name.to_lowercase()).or_insert(name.clone());
        name.clone_from(first);
    }
}

pub(crate) fn settle(characters: &mut [Character], scenes: &mut [Scene]) {
    let mut facts = Spellings::default();
    let mut setups = Spellings::default();
    // People with no page still need their capitals to agree.
    let mut others = Spellings::default();

    // Where a setup is planted decides how it is spelled.
    for tag in scenes.iter().flat_map(|s| &s.tags) {
        if tag.verb == Verb::Plants {
            setups.settle(&mut tag.target.clone());
        }
    }

    for scene in scenes.iter_mut() {
        for tag in &mut scene.tags {
            if let Some(who) = &mut tag.who {
                match person(characters, who) {
                    Some((name, alias)) => (*who, tag.alias) = (name, alias),
                    None => others.settle(who),
                }
            }
            if tag.verb.is_about_a_fact() {
                facts.settle(&mut tag.target);
            } else if matches!(tag.verb, Verb::Plants | Verb::PaysOff) {
                setups.settle(&mut tag.target);
            } else if tag.verb == Verb::Feels {
                if let Some((to, feeling)) = tag.target.split_once(':') {
                    if let Some((name, _)) = person(characters, to.trim()) {
                        tag.target = format!("{name}: {}", feeling.trim());
                    }
                }
            }
        }

        // Each person once, noting who is only there under an alias.
        let mut present: Vec<(String, bool)> = Vec::new();
        for written in std::mem::take(&mut scene.present) {
            let (name, alias) = person(characters, &written).unwrap_or_else(|| {
                let mut name = written;
                others.settle(&mut name);
                (name, false)
            });
            match present.iter_mut().find(|(n, _)| *n == name) {
                Some(found) => found.1 &= alias,
                None => present.push((name, alias)),
            }
        }
        scene.by_alias = present
            .iter()
            .filter(|(_, alias)| *alias)
            .map(|(name, _)| name.clone())
            .collect();
        scene.present = present.into_iter().map(|(name, _)| name).collect();
        if let Some(pov) = &mut scene.pov {
            if let Some((name, _)) = person(characters, pov) {
                *pov = name;
            }
        }
    }

    let known: Vec<Character> = characters.to_vec();
    for character in characters {
        for fact in &mut character.knows {
            facts.settle(fact);
        }
        for (to, _) in &mut character.relationships {
            if let Some((name, _)) = person(&known, to) {
                *to = name;
            }
        }
    }
}
