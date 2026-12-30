# Changelog

## Unreleased

- Rename a character or a fact everywhere at once: on the character's page, on the
  **Knowledge** view, or with `chekhov rename`. A snapshot is saved first.
- An alias in a tag or "who's there" now counts as that character, so it no longer
  causes false warnings. (A finding you dismissed under an alias may show up once more.)
- Facts and setups that differ only in capitals are now the same one.
- A name in a tag that is one letter off another is pointed out.
- A **Help** button (and F1) opens the guide inside Chekhov, on the start screen and in
  a story. It works offline.
- The README has a step-by-step "How to use it".

## 0.4.0 (2026-12-13)

- Two new sample stories to look at for reference, built into the program: *Salvage Rights*
  (science fiction) and *Low Tide at the Larkspur* (mystery). **Try a sample story** on the
  start screen now offers all three.
- Chekhov is now licensed under the GNU GPL, version 3 or later (it was MIT OR Apache-2.0).

## 0.3.0 (2026-12-10)

A [guide](docs/GUIDE.md), and nearly everything on the roadmap.

- Views for outline, corkboard, timeline, who knows what, setups and plot threads, arcs,
  history, and sharing
- Places and items; links between pages; search; saved filters
- A form for each scene's details, a "What changes here?" row, and suggestions as you
  type tags
- New checks: two places at once, scenes before a birth or after a death, clashing
  descriptions, interactive-story choices, and (optional) misspelled or unlisted names
- Calendar dates, custom calendars and times of day
- Snapshots, what-if branches, and a revision list
- Structure overlays, tension graphs, character arcs, relationships and pacing
- Export to Word, Markdown, Fountain, outline, printable cards, a page readers can
  comment on, a spoiler-safe wiki, Scrivener and Obsidian
- Import from Scrivener, spreadsheets and folders of notes
- A shared series folder, and collecting ideas from your phone
- Opens a sample story on first run, with templates for new ones
- Better support for non-English text, and screen-reader support switched on

## 0.2.0 (2026-12-09)

- Move scenes up and down
- Delete scenes, with undo
- Chapter headings in the scene list

## 0.1.0 (2026-12-09)

First version.

- Checks for knowledge leaks, impossible journeys, setups that never pay off, and
  payoffs with no setup
- A window for writing scenes and managing characters, with autosave and backups
- Manuscript import from Markdown and plain text
- Dismissing findings
- A `chekhov` command for checking and importing
