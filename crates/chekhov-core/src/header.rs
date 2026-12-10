//! The `---` header at the top of a story file: the small part of YAML that
//! Chekhov uses, read and edited without disturbing anything else.

use std::collections::{BTreeMap, HashMap};

/// `key: value`, `key: [a, b]`, and indented `- item` or `name: value` lines.
#[derive(Default)]
pub(crate) struct Header {
    values: HashMap<String, String>,
    nested: HashMap<String, Vec<String>>,
}

impl Header {
    pub(crate) fn text(&self, key: &str) -> Option<String> {
        self.values
            .get(key)
            .map(|v| unquote(v))
            .filter(|v| !v.is_empty())
    }

    pub(crate) fn list(&self, key: &str) -> Vec<String> {
        if let Some(value) = self.text(key) {
            value
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .map(unquote)
                .filter(|v| !v.is_empty())
                .collect()
        } else {
            self.nested
                .get(key)
                .into_iter()
                .flatten()
                .filter_map(|line| line.strip_prefix("- "))
                .map(unquote)
                .collect()
        }
    }

    pub(crate) fn map(&self, key: &str) -> Vec<(String, String)> {
        self.nested
            .get(key)
            .into_iter()
            .flatten()
            .filter_map(|line| line.split_once(':'))
            .map(|(k, v)| (unquote(k), unquote(v)))
            .collect()
    }

    /// Every `key: value` that has a value, for fields shown as they are.
    pub(crate) fn fields(&self) -> BTreeMap<String, String> {
        self.values
            .iter()
            .map(|(k, v)| (k.clone(), unquote(v)))
            .filter(|(_, v)| !v.is_empty())
            .collect()
    }
}

pub(crate) fn unquote(value: &str) -> String {
    let v = value.trim();
    for quote in ['"', '\''] {
        if v.len() >= 2 {
            if let Some(inner) = v.strip_prefix(quote).and_then(|v| v.strip_suffix(quote)) {
                return inner.to_string();
            }
        }
    }
    v.to_string()
}

/// Splits a file into its header and the text after it.
pub(crate) fn split(text: &str) -> Result<(Header, &str), String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut header = Header::default();
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return Ok((header, text));
    };
    if first.trim_end() != "---" {
        return Ok((header, text));
    }

    let mut used = first.len();
    let mut key = String::new();
    for line in lines {
        used += line.len();
        let line = line.trim_end();
        if line == "---" {
            return Ok((header, &text[used..]));
        }
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if line.starts_with([' ', '\t']) || line.starts_with("- ") {
            header
                .nested
                .entry(key.clone())
                .or_default()
                .push(line.trim().to_string());
        } else if let Some((k, v)) = line.split_once(':') {
            key = k.trim().to_string();
            header.values.insert(key.clone(), v.trim().to_string());
        } else {
            return Err(format!("can't read the header line \"{line}\""));
        }
    }
    Err("the header starts with --- but never ends".into())
}

/// The text after the header, or all of it if there is no readable header.
pub fn body(text: &str) -> &str {
    split(text).map_or(text, |(_, body)| body)
}

/// A header value as the form fields show it.
pub fn value(text: &str, key: &str) -> String {
    split(text)
        .ok()
        .and_then(|(header, _)| header.text(key))
        .unwrap_or_default()
}

/// A header list such as `present: [Ann, Bo]`, however it was written.
pub fn list(text: &str, key: &str) -> Vec<String> {
    split(text).map_or_else(|_| Vec::new(), |(header, _)| header.list(key))
}

/// Returns `text` with the header's `key` set to `value`; an empty value leaves
/// the key with nothing after it. Every other line is left exactly as it was.
pub fn set_value(text: &str, key: &str, value: &str) -> Result<String, &'static str> {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    let fence = |line: &str| line.trim_start_matches('\u{feff}').trim_end() == "---";

    if !lines.first().is_some_and(|l| fence(l)) {
        if value.is_empty() {
            return Ok(text.to_string());
        }
        lines.splice(0..0, [format!("---{newline}"), format!("---{newline}")]);
    }
    let end = 1 + lines
        .iter()
        .skip(1)
        .position(|l| fence(l))
        .ok_or("the header starts with --- but never ends")?;

    let value = value.replace(['\r', '\n'], " ");
    let value = value.trim();
    // Quote anything the reader could mistake for something else.
    let is_list = value.starts_with('[') && value.ends_with(']');
    let quoted = !is_list && (value.contains(": ") || value.starts_with(['"', '\'', '#', '{']));
    let line = match value {
        "" => format!("{key}:{newline}"),
        v if quoted => format!("{key}: \"{v}\"{newline}"),
        v => format!("{key}: {v}{newline}"),
    };

    let is_key = |l: &str| {
        !l.starts_with([' ', '\t']) && l.split_once(':').is_some_and(|(k, _)| k.trim().eq(key))
    };
    match lines[1..end].iter().position(|l| is_key(l)) {
        Some(found) => {
            let at = found + 1;
            let mut after = at + 1;
            while after < end && (lines[after].starts_with([' ', '\t', '-'])) {
                after += 1;
            }
            lines.splice(at..after, [line]);
        }
        None if value.is_empty() => {}
        None => lines.insert(end, line),
    }
    Ok(lines.concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_headers() {
        let text = "---\ntitle: \"A: b\"\nknows:\n  - one\n  - two\ntravel:\n  harbor: 2 days\n---\nBody\n";
        let (header, body) = split(text).unwrap();
        assert_eq!(header.text("title").as_deref(), Some("A: b"));
        assert_eq!(header.list("knows"), ["one", "two"]);
        assert_eq!(header.map("travel"), [("harbor".into(), "2 days".into())]);
        assert_eq!(body, "Body\n");
    }

    #[test]
    fn unfinished_header_is_an_error() {
        assert!(split("---\ntitle: x\n").is_err());
        assert!(set_value("---\ntitle: x\n", "pov", "Ann").is_err());
    }

    /// Editing a field must not disturb anything the writer typed by hand.
    #[test]
    fn changing_one_value_leaves_the_rest_alone() {
        let text =
            "---\n# my comment\ntitle:   Spaced\nknows:\n  - one\nodd-key: kept\n---\n\n  Body  \n";
        let changed = set_value(text, "pov", "Ann").unwrap();
        assert_eq!(changed, text.replace("kept\n", "kept\npov: Ann\n"));
        let changed = set_value(text, "title", "A: b").unwrap();
        assert_eq!(changed, text.replace("title:   Spaced", "title: \"A: b\""));
        assert_eq!(value(&changed, "title"), "A: b");
        // A list written over several lines is replaced as a whole.
        let changed = set_value(text, "knows", "[two]").unwrap();
        assert_eq!(changed, text.replace("knows:\n  - one\n", "knows: [two]\n"));
    }

    #[test]
    fn setting_a_value_to_what_it_was_changes_nothing() {
        for text in [
            "---\ntitle: x\n---\nBody",
            "---\r\ntitle: x\r\n---\r\nBody\r\n",
        ] {
            assert_eq!(set_value(text, "title", "x").unwrap(), text);
            assert_eq!(set_value(text, "missing", "").unwrap(), text);
        }
        assert_eq!(set_value("Body", "pov", "").unwrap(), "Body");
        assert_eq!(
            set_value("Body", "pov", "A").unwrap(),
            "---\npov: A\n---\nBody"
        );
    }
}
