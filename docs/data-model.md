# Data model

How Chekhov understands a story, and where each part is written down. Plain files are the
source of truth: everything below is read from the story folder, and nothing else is kept.
For the writer's view of the same things, see the [guide](GUIDE.md).

## Files

A header is the block between two `---` lines at the top of a Markdown file. It's a small
subset of YAML: `key: value`, lists as `[a, b]`, and one level of indented `key: value`.
A file's name without `.md` is its **id**.

| Thing | Where | Header keys |
|---|---|---|
| Project | `project.toml` | `format_version`, `title`, `months`, `pattern_checks`, `interactive`, `series` |
| Scene | `scenes/<id>.md` | `title`, `chapter`, `pov`, `place`, `when`, `present`, `threads`, `labels`, `choices`, `summary`, `status`, `goal`, `conflict`, `outcome`, `tension`, `value`, `kind`, `beat` |
| Character | `characters/<id>.md` | `name`, `aliases`, `knows`, `born`, `died`, `traits`, `relationships`, `labels`, `want`, `need`, `lie`, `change` |
| Place | `places/<id>.md` | `name`, `aliases`, `travel` (place → days), `labels` |
| Item | `items/<id>.md` | `name`, `aliases`, `labels` |
| Fact | `facts/<name>.md` | optional description; a fact exists as soon as a tag names it |
| Idea | `ideas.md` | one per line, starting `- ` |

Other files: `order.txt` (scene ids in reading order), `dismissed.txt` (a finding id per
line, then optionally a tab and the reason), `filters.txt` (`name = query`),
`structure.txt` (`Beat name = 50%`), `feedback.md` (`- [scene-id] comment`).

`.chekhov/` holds `backups/`, `trash/`, `snapshots/` and `branches/`. It's listed in the
story's `.gitignore`.

## Concepts

- **Chapter** is the `chapter:` value on a scene. It isn't a file.
- **Thread** is a name in a scene's `threads:`.
- **Moment** is a scene's time: a day number, and optionally a time of day. It comes from
  `when:` (`day 3`, `1842-03-05`, `5 Thaw 102`, any of these with `14:30`, or
  `2 days after <day or scene id>`). A scene without one takes the time of the scene
  before it and is marked undated, so checks that need a real date skip it.
- **Reading order** is the order of the pages. **Story order** is scenes sorted by moment.
  The reader's knowledge follows the first; characters' knowledge follows the second.

## Tags

A line in a scene starting `@`. Names with spaces are written `[[like this]]`.

| Form | Records |
|---|---|
| `@Who learns\|suspects\|wrongly-believes\|lies-about\|acts-on [[fact]]` | A knowledge change, or a use of knowledge |
| `@plants [[x]]`, `@pays-off [[x]]` | A setup and its payoff |
| `@Who has\|now [[trait: value]]` | A trait, stated or changed |
| `@Who feels [[Other: feeling]]` | A relationship, from this scene on |
| `@Who arc [[step]]` | A step in a character arc |

## Findings

A finding has a kind, a scene, a message and an id built from what it's about, so a
dismissal survives edits elsewhere. Checks are pure functions of the loaded project.

## Promises

- Reading never writes.
- Changing one header value leaves the rest of the file byte for byte as it was.
- Saves go to a temporary file and are then renamed into place.
- A newer `format_version` than this program knows is refused, not guessed at.
