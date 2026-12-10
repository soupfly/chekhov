//! Turning `when:` lines into a day number.

use crate::{Problem, Scene};

/// "3 days", "1 week", "20 years" as a number of days.
pub(crate) fn duration(text: &str) -> Option<i64> {
    let mut words = text.split_whitespace();
    let count: i64 = words.next()?.parse().ok()?;
    let unit = match words.next()?.trim_end_matches('s') {
        "day" => 1,
        "week" => 7,
        "month" => 30,
        "year" => 365,
        _ => return None,
    };
    if words.next().is_some() || count < 0 {
        return None;
    }
    count.checked_mul(unit)
}

/// Fills in `day` and `dated`. Understands `day N`, and `<duration> before|after`
/// either `day N` or a scene id. A scene with no usable `when` takes the time of
/// the scene before it, and is left undated so it can't cause travel warnings.
pub(crate) fn resolve(scenes: &mut [Scene], whens: &[Option<String>], problems: &mut Vec<Problem>) {
    let ids: Vec<String> = scenes.iter().map(|s| s.id.clone()).collect();
    let days: Vec<Option<i64>> = (0..scenes.len())
        .map(|i| day_of(i, &ids, whens, 0))
        .collect();

    let mut previous = 1;
    for (i, scene) in scenes.iter_mut().enumerate() {
        match days[i] {
            Some(day) => {
                scene.day = day;
                scene.dated = true;
            }
            None => {
                scene.day = previous;
                if let Some(when) = &whens[i] {
                    problems.push(Problem {
                        file: format!("scenes/{}.md", scene.id),
                        message: format!("can't work out the time \"{when}\""),
                    });
                }
            }
        }
        previous = scene.day;
    }
}

fn day_of(i: usize, ids: &[String], whens: &[Option<String>], depth: usize) -> Option<i64> {
    // A chain longer than the number of scenes means two scenes point at each other.
    if depth > ids.len() {
        return None;
    }
    let when = whens[i].as_deref()?.trim();
    if let Some(day) = absolute(when) {
        return Some(day);
    }
    let (sign, (length, anchor)) = match when.split_once(" before ") {
        Some(parts) => (-1, parts),
        None => (1, when.split_once(" after ")?),
    };
    let length = duration(length)?;
    let anchor = anchor.trim();
    let base = match absolute(anchor) {
        Some(day) => day,
        None => {
            let other = ids.iter().position(|id| id == anchor)?;
            day_of(other, ids, whens, depth + 1)?
        }
    };
    base.checked_add(sign * length)
}

fn absolute(text: &str) -> Option<i64> {
    text.strip_prefix("day ")?.trim().parse().ok()
}
