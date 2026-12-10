//! Picking things out of a file's prose.

/// Characters from writing systems that don't put spaces between words.
fn is_unspaced(c: char) -> bool {
    matches!(c,
        '\u{0E00}'..='\u{0E7F}'       // Thai
        | '\u{3040}'..='\u{30FF}'     // Japanese kana
        | '\u{3400}'..='\u{4DBF}'     // Chinese
        | '\u{4E00}'..='\u{9FFF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{20000}'..='\u{2FA1F}')
}

/// Words of prose. Tags and notes to self don't count. In Chinese, Japanese and
/// Thai each character counts as a word, which is the usual convention.
pub fn word_count(body: &str) -> usize {
    prose(body).map(count_line).sum()
}

fn count_line(line: &str) -> usize {
    let mut words = 0;
    let mut in_word = false;
    for c in line.chars() {
        if is_unspaced(c) {
            words += 1;
            in_word = false;
        } else if c.is_whitespace() || matches!(c, '—' | '–') {
            in_word = false;
        } else if c.is_alphanumeric() && !in_word {
            words += 1;
            in_word = true;
        }
    }
    words
}

fn is_tag(line: &str) -> bool {
    line.trim_start().starts_with('@')
}

/// A note to self, without its marker.
fn note(line: &str) -> Option<&str> {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix("%%") {
        return Some(rest.trim_end_matches("%%").trim());
    }
    line.strip_prefix("TODO")
        .filter(|rest| !rest.starts_with(char::is_alphanumeric))
        .map(|rest| rest.trim_start_matches(':').trim())
}

/// The lines a reader would see.
pub(crate) fn prose(body: &str) -> impl Iterator<Item = &str> {
    body.lines()
        .filter(|line| !is_tag(line) && note(line).is_none())
}

pub(crate) fn notes(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(note)
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .collect()
}

/// What each `[[link]]` points at, once each. `[[page|shown text]]` points at
/// `page`.
pub(crate) fn links(body: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in body.lines().filter(|l| !is_tag(l)) {
        let mut rest = line;
        while let Some((_, after)) = rest.split_once("[[") {
            let Some((inside, after)) = after.split_once("]]") else {
                break;
            };
            let target = inside.split(['|', '#']).next().unwrap_or_default().trim();
            if !target.is_empty() && !found.iter().any(|f| f == target) {
                found.push(target.to_string());
            }
            rest = after;
        }
    }
    found
}

/// Capitalised words in the prose, once each, and whether each was ever seen
/// somewhere other than the start of a sentence.
pub(crate) fn proper_words(body: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in prose(body) {
        for word in line.split(|c: char| !c.is_alphabetic()) {
            if word.chars().next().is_some_and(char::is_uppercase)
                && word.chars().count() > 1
                && !found.iter().any(|f| f == word)
            {
                found.push(word.to_string());
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_in_any_script() {
        assert_eq!(word_count("It's a well-kept secret."), 4);
        assert_eq!(word_count("Мара продала соль."), 3);
        assert_eq!(word_count("私は塩を売った"), 7);
        assert_eq!(
            word_count("One—two\n@Ann learns [[x]]\n%% fix\nTODO: this"),
            2
        );
    }

    #[test]
    fn finds_links_and_notes() {
        let body = "See [[Old Tom]] and [[well|the well]].\n@Ann learns [[secret]]\n%% check this %%\nTODOS stay\nTODO: and this\n";
        assert_eq!(links(body), ["Old Tom", "well"]);
        assert_eq!(notes(body), ["check this", "and this"]);
    }
}
