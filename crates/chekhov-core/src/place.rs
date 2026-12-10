//! Adding places and setting the travel time between them.

use std::io;
use std::path::Path;

use crate::character::{checked_name, create, invalid};
use crate::load::same_name;
use crate::{slug, Place, Project};

/// Creates `places/<id>.md` and returns the id. Never replaces a file.
pub fn add_place(project: &Path, name: &str) -> io::Result<String> {
    let name = checked_name(name)?;
    let existing = Project::load(project).map_err(io::Error::other)?;
    if find(&existing.places, name).is_some() {
        return Err(invalid("there's already a place with that name"));
    }
    create(
        &project.join("places"),
        name,
        "place",
        &format!("---\nname: \"{name}\"\n---\n\n"),
    )
}

/// The place a writer means by `text`: its name or its file name.
pub(crate) fn find<'a>(places: &'a [Place], text: &str) -> Option<&'a Place> {
    places
        .iter()
        .find(|p| same_name(&p.id, text))
        .or_else(|| places.iter().find(|p| same_name(&p.name, text)))
        .or_else(|| {
            places
                .iter()
                .find(|p| p.aliases.iter().any(|a| same_name(a, text)))
        })
}

/// Returns a place file's text with the travel time to `to` set, or removed
/// when `days` is `None`. Everything else in the file is left as it was.
pub fn set_travel(text: &str, to: &Place, days: Option<u32>) -> Result<String, &'static str> {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    let fence = |line: &str| line.trim_start_matches('\u{feff}').trim_end() == "---";

    if !lines.first().is_some_and(|l| fence(l)) {
        lines.splice(0..0, [format!("---{newline}"), format!("---{newline}")]);
    }
    let mut end = 1 + lines
        .iter()
        .skip(1)
        .position(|l| fence(l))
        .ok_or("the header starts with --- but never ends")?;

    let start = match lines[..end].iter().position(|l| l.starts_with("travel:")) {
        Some(start) => start,
        None if days.is_none() => return Ok(text.to_string()),
        None => {
            lines.insert(end, format!("travel:{newline}"));
            end += 1;
            end - 1
        }
    };
    lines[start] = format!("travel:{newline}");

    // The entries are the indented lines under `travel:`.
    let mut last = start + 1;
    while last < end && (lines[last].starts_with([' ', '\t']) || lines[last].trim().is_empty()) {
        last += 1;
    }
    let is_target = |line: &str| {
        line.split_once(':').is_some_and(|(key, _)| {
            let key = key.trim().trim_matches(['"', '\'']);
            same_name(key, &to.id) || same_name(key, &to.name) || slug(key) == to.id
        })
    };
    let mut entries: Vec<String> = lines
        .drain(start + 1..last)
        .filter(|l| !is_target(l))
        .collect();
    if let Some(days) = days {
        let unit = if days == 1 { "day" } else { "days" };
        let after = entries
            .iter()
            .rposition(|l| !l.trim().is_empty())
            .map_or(0, |i| i + 1);
        entries.insert(after, format!("  {}: {days} {unit}{newline}", to.id));
    }
    if entries.iter().all(|l| l.trim().is_empty()) {
        lines.remove(start);
    } else {
        lines.splice(start + 1..start + 1, entries);
    }
    Ok(lines.concat())
}

impl Project {
    /// Indexes of the scenes set in a place.
    pub fn scenes_in(&self, id: &str) -> Vec<usize> {
        self.scenes
            .iter()
            .enumerate()
            .filter(|(_, scene)| scene.place.as_deref() == Some(id))
            .map(|(i, _)| i)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(id: &str, name: &str) -> Place {
        Place {
            id: id.into(),
            name: name.into(),
            ..Place::default()
        }
    }

    #[test]
    fn sets_changes_and_removes_a_travel_time() {
        let harbor = place("harbor", "Harbor");
        let shrine = place("ridge-shrine", "Ridge shrine");
        let text = "---\nname: Market\n---\n\nSalt everywhere.\n";

        let one = set_travel(text, &harbor, Some(2)).unwrap();
        assert_eq!(
            one,
            "---\nname: Market\ntravel:\n  harbor: 2 days\n---\n\nSalt everywhere.\n"
        );
        let two = set_travel(&one, &shrine, Some(1)).unwrap();
        let changed = set_travel(&two, &harbor, Some(3)).unwrap();
        assert!(changed.contains("travel:\n  ridge-shrine: 1 day\n  harbor: 3 days\n---"));

        let removed = set_travel(&changed, &shrine, None).unwrap();
        assert_eq!(set_travel(&removed, &harbor, None).unwrap(), text);
        assert_eq!(set_travel(text, &harbor, None).unwrap(), text);
    }

    #[test]
    fn keeps_the_rest_of_the_header() {
        let harbor = place("harbor", "Harbor");
        let text = "---\r\ntravel:\r\n  Harbor: 2 days\r\nname: Market\r\n---\r\n";
        assert_eq!(
            set_travel(text, &harbor, Some(5)).unwrap(),
            "---\r\ntravel:\r\n  harbor: 5 days\r\nname: Market\r\n---\r\n"
        );
    }

    #[test]
    fn adds_a_header_if_there_is_none_and_refuses_a_broken_one() {
        let harbor = place("harbor", "Harbor");
        assert_eq!(
            set_travel("Notes.\n", &harbor, Some(1)).unwrap(),
            "---\ntravel:\n  harbor: 1 day\n---\nNotes.\n"
        );
        assert!(set_travel("---\nname: x\n", &harbor, Some(1)).is_err());
    }
}
