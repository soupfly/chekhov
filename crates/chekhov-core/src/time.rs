//! Turning `when:` lines into a day number.
//!
//! A story can count days (`day 5`), use ordinary dates (`1842-03-05`), or
//! name its own months in `project.toml` (`3 Frost 412`). Any of these can
//! carry a time of day (`day 5 14:30`).

use crate::{Problem, Scene};

/// The writer's own months, if the story doesn't use the usual calendar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Calendar {
    /// Name and length in days, in order.
    pub months: Vec<(String, i64)>,
}

impl Calendar {
    /// Reads `Frost:30, Thaw:31`.
    pub(crate) fn parse(text: &str) -> Option<Calendar> {
        let months = text
            .split(',')
            .map(|part| {
                let (name, days) = part.split_once(':')?;
                let days: i64 = days
                    .trim()
                    .parse()
                    .ok()
                    .filter(|d| (1..=1000).contains(d))?;
                Some((name.trim().to_string(), days))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Calendar { months })
    }

    fn year_length(&self) -> i64 {
        self.months.iter().map(|(_, days)| days).sum()
    }

    /// `3 Frost 412` as a day number.
    fn day(&self, text: &str) -> Option<i64> {
        let mut words = text.split_whitespace();
        let day: i64 = words.next()?.parse().ok()?;
        let rest: Vec<&str> = words.collect();
        let (year, month) = rest.split_last()?;
        let month = month.join(" ");
        let year: i64 = year.parse().ok().filter(|y: &i64| y.abs() < 1_000_000)?;
        let mut before = 0;
        for (name, length) in &self.months {
            if name.eq_ignore_ascii_case(&month) {
                return (1..=*length)
                    .contains(&day)
                    .then(|| year * self.year_length() + before + day);
            }
            before += length;
        }
        None
    }
}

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

/// Days since the start of year 0 in the usual (Gregorian) calendar.
fn gregorian(year: i64, month: i64, day: i64) -> Option<i64> {
    if !(-100_000..=100_000).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let february = if leap { 29 } else { 28 };
    let lengths = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let index = (month - 1) as usize;
    if !(1..=lengths[index]).contains(&day) {
        return None;
    }
    let y = year - 1;
    let before_year = y * 365 + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400);
    Some(before_year + lengths[..index].iter().sum::<i64>() + day)
}

/// A fixed point in time: `day N`, `YYYY-MM-DD`, or a date in the story's own
/// calendar. A time of day on the end is ignored.
pub(crate) fn absolute(text: &str, calendar: &Calendar) -> Option<i64> {
    let (text, _) = time_of_day(text);
    if let Some(day) = text.strip_prefix("day ") {
        return day.trim().parse().ok().filter(|d: &i64| d.abs() < 1 << 40);
    }
    let parts: Vec<&str> = text.split('-').collect();
    if let [year, month, day] = parts.as_slice() {
        return gregorian(year.parse().ok()?, month.parse().ok()?, day.parse().ok()?);
    }
    calendar.day(text)
}

/// Splits a trailing `14:30` off, as minutes after midnight.
fn time_of_day(text: &str) -> (&str, Option<u16>) {
    let text = text.trim();
    let Some((rest, last)) = text.rsplit_once(' ') else {
        return (text, None);
    };
    let minutes = last.split_once(':').and_then(|(h, m)| {
        let h: u16 = h.parse().ok().filter(|h| *h < 24)?;
        let m: u16 = m.parse().ok().filter(|m| *m < 60)?;
        Some(h * 60 + m)
    });
    match minutes {
        Some(minutes) => (rest.trim_end_matches(',').trim(), Some(minutes)),
        None => (text, None),
    }
}

/// Fills in `day`, `minute` and `dated`. Understands a fixed point, or
/// `<duration> before|after` a fixed point or a scene id. A scene with no
/// usable `when` takes the time of the scene before it, and is left undated so
/// it can't cause travel warnings.
pub(crate) fn resolve(scenes: &mut [Scene], calendar: &Calendar, problems: &mut Vec<Problem>) {
    let ids: Vec<&str> = scenes.iter().map(|s| s.id.as_str()).collect();
    let whens: Vec<Option<(&str, Option<u16>)>> = scenes
        .iter()
        .map(|s| s.fields.get("when").map(|w| time_of_day(w)))
        .collect();
    let days: Vec<Option<i64>> = (0..scenes.len())
        .map(|i| day_of(i, &ids, &whens, calendar, 0))
        .collect();
    let minutes: Vec<Option<u16>> = whens.iter().map(|w| w.and_then(|(_, m)| m)).collect();

    let mut previous = 1;
    for (i, scene) in scenes.iter_mut().enumerate() {
        match days[i] {
            Some(day) => {
                scene.day = day;
                scene.minute = minutes[i];
                scene.dated = true;
            }
            None => {
                scene.day = previous;
                if let Some(when) = scene.fields.get("when") {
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

fn day_of(
    i: usize,
    ids: &[&str],
    whens: &[Option<(&str, Option<u16>)>],
    calendar: &Calendar,
    depth: usize,
) -> Option<i64> {
    // A chain longer than the number of scenes means two scenes point at each
    // other. The cap also keeps a very long chain from using up the stack.
    if depth > ids.len().min(2000) {
        return None;
    }
    let (when, _) = whens[i]?;
    if let Some(day) = absolute(when, calendar) {
        return Some(day);
    }
    let (sign, (length, anchor)) = match when.split_once(" before ") {
        Some(parts) => (-1, parts),
        None => (1, when.split_once(" after ")?),
    };
    let length = duration(length)?;
    let anchor = anchor.trim();
    let base = match absolute(anchor, calendar) {
        Some(day) => day,
        None => {
            let other = ids.iter().position(|id| *id == anchor)?;
            day_of(other, ids, whens, calendar, depth + 1)?
        }
    };
    base.checked_add(sign * length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_ordinary_dates() {
        let none = Calendar::default();
        let day = |t| absolute(t, &none);
        assert_eq!(day("1900-03-01").unwrap() - day("1900-02-28").unwrap(), 1);
        assert_eq!(day("2000-03-01").unwrap() - day("2000-02-28").unwrap(), 2);
        assert_eq!(day("2001-01-01").unwrap() - day("2000-01-01").unwrap(), 366);
        assert_eq!(day("2001-02-29"), None);
        assert_eq!(day("2001-13-01"), None);
        assert_eq!(day("day -4"), Some(-4));
    }

    #[test]
    fn reads_the_writers_own_calendar() {
        let calendar = Calendar::parse("Frost:30, Long Thaw:40").unwrap();
        let day = |t| absolute(t, &calendar).unwrap();
        assert_eq!(day("1 long thaw 5") - day("30 Frost 5"), 1);
        assert_eq!(day("1 Frost 6") - day("40 Long Thaw 5"), 1);
        assert_eq!(absolute("31 Frost 5", &calendar), None);
        assert_eq!(Calendar::parse("Frost"), None);
    }

    #[test]
    fn splits_off_the_time_of_day() {
        assert_eq!(time_of_day("day 3 14:30"), ("day 3", Some(870)));
        assert_eq!(time_of_day("day 3, 00:00"), ("day 3", Some(0)));
        assert_eq!(time_of_day("day 3"), ("day 3", None));
        assert_eq!(time_of_day("day 3 99:00"), ("day 3 99:00", None));
    }
}
