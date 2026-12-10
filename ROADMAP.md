# Chekhov — Roadmap

*A story planner for writers. Named for Chekhov's gun: every setup should pay off.*

A planning tool for writers that understands **what happens, to whom, when, and who knows it** — not just a corkboard of index cards.

## Where we are now

Version 0.1.0 is [available to download](https://github.com/soupfly/chekhov/releases/latest) for Linux.

**Works today**
- Import a Markdown or plain-text manuscript, or start a new story
- Write and add scenes, and manage characters, with autosave and backups
- Warnings for knowledge leaks, impossible journeys, setups that never pay off, and payoffs with no setup, including through flashbacks
- Dismiss a warning, or bring it back

**Next**
- Reordering and deleting scenes, chapters, and places in the window
- Feedback from a few writers (see [Before inviting writers](#before-inviting-writers) and section 8)

---

> Landscape notes below come from general knowledge of the tools (as of mid-2026). Re-check pricing and features before making product claims.

---

## 1. The landscape

| Tool | What it does well | Where writers say it falls short |
|---|---|---|
| **Scrivener** | Manuscript assembly, binder, corkboard, compile | Planning is manual; no real timeline or continuity; steep learning curve; sync is awkward |
| **Plottr** | Visual timeline, plot lines, beat templates | Timeline is a grid, not real time; little knowledge/reveal tracking; subscription-ish pricing history |
| **Novelcrafter** | Codex + AI that "knows" your story | AI-first and cloud-first; continuity depends on what you manually add; subscription |
| **Campfire** | Modular (characters, world, timeline, maps) | Modules are siloed; each is a database, few cross-checks |
| **World Anvil / Notebook.ai / Kanka** | Deep worldbuilding wikis | Wiki, not story: no scene order, no pacing, no arcs; easy to over-build and never write |
| **Aeon Timeline** | Real date math, multiple timelines | Standalone, dated UI, not tied to scenes' prose or POV knowledge |
| **Obsidian / Notion** | Flexible, link-based | You build the system yourself; no story-aware views; templates rot |
| **Dabble / Atticus / Reedsy Studio** | Gentle drafting + formatting | Light on planning depth |
| **yWriter / Manuskript / bibisco / Storyist** | Scene-level tracking, free/cheap | Dated, single-platform, limited visualization |
| **Dramatica / StoryMind / Fictionary** | Theory-driven structure | Rigid, jargon-heavy, one "correct" theory |
| **Sudowrite / NovelAI** | Prose generation | Writes *for* you; weak on structure; privacy concerns about training |
| **Final Draft / Highland / WriterDuet / Arc Studio** | Screenplay format | Format tools, not planning tools |

**Newer tools that track knowledge** (from search summaries, mostly their own marketing; not yet tried)

| Tool | Approach | How Chekhov differs |
|---|---|---|
| **Scriptri** | Records what each character knows, believes, or suspects, tied to story position | One typed line while writing; plain files; open source |
| **StoryLedger** | Windows story bible with a continuity log that includes knowledge leaks | Cross-platform; leaks found by rules from your tags |
| **Narrative Chronicle** | AI reads the manuscript and tracks locations, injuries, and knowledge | Offline, no LLM, same story gives same warnings |
| **Novelcrafter** (Codex progressions) | Timed updates to character entries, used to inform its AI | Built for checking, not for prompting an AI |

## 2. What writers keep asking for (the gaps)

Ranked by how often they come up and how badly existing tools handle them.

1. **Who knows what, and when.** Character knowledge state vs. reader knowledge state. Nearly every continuity error ("she couldn't know that yet") comes from this, and the big planners leave it to free-form notes. A few smaller tools are starting to track it (see section 1).
2. **Real time, not just order.** Ages, travel time, seasons, injuries healing, "three days later". Custom fantasy calendars. Impossible-schedule detection (character in two places, journey too fast).
3. **Setups and payoffs.** A ledger of planted guns, promises, mysteries, and foreshadowing, with a warning for anything planted and never paid off (or paid off with no plant).
4. **Revision as a first-class activity.** "I'm changing this scene — what else breaks?" Dependency ripple, plus what-if **branches** of the outline (like git for story) instead of `Draft_v7_FINAL_final`.
5. **Non-linear and multi-thread structure.** Several POVs, braided plotlines, flashbacks, dual timelines. Many tools assume one linear line of chapters.
6. **Structure without dogma.** Save the Cat, Hero's Journey, Story Grid, three-act, Kishōtenketsu, as *optional overlays* you can compare, not a template you're locked into.
7. **Arcs you can see.** Per-character emotional/want-vs-need arcs, tension and pacing curves, value shifts per scene (Story Grid style) — derived from scene data, not hand-drawn.
8. **Relationships that change.** A relationship graph you can scrub through scene by scene ("what did A and B's relationship look like at chapter 12?").
9. **Series bible with spoiler awareness.** Canon shared across books; wiki entries that show only what's been revealed *as of* a chosen point.
10. **Plotter ↔ pantser bridge.** Capture-as-you-go for discovery writers, and **reverse outlining** (build the outline from a finished draft) so planning isn't only for people who plan first.
11. **Own your data.** Local-first, plain-text/Markdown files, no subscription lock-in, works offline, exports cleanly, runs on modest hardware.
12. **Humble AI.** Anything "smart" runs locally, **flags things for the writer to judge** rather than generating prose, and never trains on the writer's work.
13. **Low-friction capture.** Quick-add for a stray idea at 2 a.m. without picking a folder, type, and template; an idea parking lot that resurfaces relevant notes later. Friendly to ADHD / overwhelm (progressive disclosure, no 40-field forms).
14. **Planning-to-drafting handoff.** Scene cards that stay linked to the prose, with word counts and status, rather than a plan that rots separately from the manuscript.
15. **Lightweight collaboration.** Co-authors, editors, and beta readers can comment without everyone needing a paid account.

### The wedge (what to build first and be best at)

Gaps **1, 2, 3** — a **knowledge-and-time-aware continuity engine**, wrapped in a plain, local-first outline tool. Everything else, including revision branches (gap 4, Phase 6), only needs to be "good enough" at first or can come later.

## 3. Principles

- **Plain files are the source of truth.** One project = one folder of Markdown files (with YAML headers) plus `project.toml`. Readable in any editor, diffable in git, no proprietary database.
- **Local-first, offline, no account.** Sync is the user's choice (Syncthing, git, cloud folder).
- **Lightweight.** Written in Rust. Must run well, and *build* well, on a 3.5 GB-RAM laptop: few dependencies, lazy reads, no giant in-memory indexes, no Electron or webview.
- **Core before UI.** The engine lives in a UI-free crate with a CLI, so every check is testable on its own.
- **Derive, don't duplicate.** Timelines, arcs, and checks are computed from scene data the writer already entered.
- **Warn, never nag.** Continuity findings are suggestions the writer can dismiss and silence per item.
- **Every feature has a fast path.** Power is opt-in; the default screen is simple.
- **Simple AI only, no LLMs.** Small, explainable techniques that are optional, run offline, and never write or tag for the writer.

## 4. Non-goals (for now)

- Typesetting / ebook formatting (export to tools that do it well).
- A full prose editor competing with Scrivener. Basic drafting only.
- Cloud accounts, real-time multiplayer editing.
- Mobile app (a quick-capture web page may come later).
- Generating story content.

## 5. Open decisions

| Decision | Leaning | Notes |
|---|---|---|
| Language | **Rust** (decided) | Small, fast, no GC, one static binary; the checker logic (time/knowledge graph) benefits from strong types. See section 5a. |
| UI | **`egui`/`eframe`** (decided) | A native window: about 90 MB of RAM. Tauri/webview and Electron-style stacks avoided (RAM and compile cost). |
| Storage | Folder of `.md` (scenes/notes, YAML front matter) + `project.toml` | Must round-trip by hand-editing. TOML/YAML via `serde`; keep comments and key order where possible. |
| Time model | Story-time as ordered "moments" with optional absolute dates and custom calendars | Needs to work when the writer has *no* dates yet. |
| Knowledge model | Facts as first-class objects; scenes mark who *learns/reveals/believes* each fact | The core data model — design carefully in Phase 0. Entry method proposed in 5e. |
| Name | **Chekhov** (decided) | Binary `chekhov`; crates `chekhov-core`, `chekhov-cli`, `chekhov-ui`. crates.io names were free on checking; domain, trademark and other-software checks still open (Phase 0). |

### 5a. Rust architecture

**Core idea: the brain is a UI-free library, so the wedge can be built and tested before any window exists.**

```
chekhov/                # repo name and local folder
  Cargo.toml            # workspace
  crates/
    chekhov-core/         # model, parsing, graph, time + knowledge engine, checks. No UI, no I/O beyond files.
    chekhov-cli/          # `chekhov check`, `chekhov new`, `chekhov export`, `chekhov import`: the first "app"
    chekhov-ui/           # front end (egui or local web), added once the core is solid
  examples/demo-novel/  # sample project with deliberately planted continuity errors
  tests/                # round-trip + golden findings tests
```

- **Core types:** typed IDs (`SceneId`, `CharacterId`, `FactId`) so you cannot mix them up; story time as an ordered `Moment` with optional absolute date.
- **Checks are pure functions:** `fn check(&Project) -> Vec<Finding>`, easy to unit-test with tiny fixture projects. Each check is a separate module that can be toggled.
- **Incremental loading:** scenes are read lazily and prose is never held in memory unless open; keep an index (titles, links, facts) only. Target: well under 100 MB for a 100k-word novel.
- **Watcher:** reload on external file changes (so editing in another editor or Obsidian works).
- **Dependencies are a budget.** Allowed by default: `serde`, a TOML/YAML parser, `walkdir`, `clap` (or hand-rolled args), `thiserror`, a small Markdown parser. Each new crate needs a reason, because the laptop has 3.5 GB RAM and slow compiles.
- **Build settings for the laptop:** `lld`/`mold` linker, `codegen-units`/`jobs` limits, dev profile with `debug = "line-tables-only"`, `cargo check` as the default loop; `opt-level = "s"` for release.
- **Stability:** a `format_version` in `project.toml` and migration functions from day one, since users' stories outlive app versions.
- **Testing:** property test that load → save is a no-op diff; golden tests that the demo novel yields exactly the expected findings.

### 5b. Open-source tooling

Crate names and licences are from memory; verify versions and licences when the workspace is created. Every dependency must be MIT/Apache-2.0 compatible.

**Core (Rust crates)**

| Need | Use | Notes |
|---|---|---|
| Serialization | `serde` | Standard |
| `project.toml` | `toml_edit` | Preserves comments and key order on save |
| Scene front matter | A maintained YAML crate, chosen at setup (candidates: `serde_norway`, `serde_yaml_ng`) | YAML header on each Markdown scene. Avoid `serde_yml` and the archived `serde_yaml`; check RustSec advisories |
| Markdown | `pulldown-cmark` | Small and fast; supports `[[wiki links]]` |
| File scanning | `walkdir` or `ignore` | Lazy project scan |
| File watching | `notify` | Reload on external edits (Obsidian, other editors) |
| Graphs (knowledge, ripple, dependencies) | `petgraph` | Reachability and cycle checks |
| Real dates | `jiff` | Custom fantasy calendars are our own small type |
| Search | Plain scan first; `fst` or `tantivy` only if needed | `tantivy` is heavy for the laptop |
| Errors / CLI | `thiserror`, `clap` | Standard |
| Text diffs (snapshots, branches) | `similar` | Pure Rust |
| Versioning | Users run git themselves; maybe `gix` (gitoxide) later | Avoid `git2` (C build) |
| Tests | `proptest`, `insta` | Round-trip properties and golden findings snapshots |

**Phase 0 dependency set:** `serde`, `toml_edit`, `pulldown-cmark`, `walkdir`, `petgraph`, `thiserror`, `clap`, plus `insta` and `proptest` in dev-dependencies. Nothing else until a phase needs it.

*So far:* the first `chekhov check` uses only the standard library, reading a small subset of YAML and TOML by hand. Add `serde` and `toml_edit` when Chekhov starts writing files.

**Front end (decided after the Phase 0 spike)**

*egui spike (December 2026, eframe 0.38, on the 3.5 GB laptop):* a read-only window uses about 90 MB of RAM (release). First build about 2 min (debug) or 3 min (release), peaking near 850 MB in the compiler. Release binary 13 MB. Still to check: non-English text (the default fonts have limited coverage) and screen-reader support (eframe's `accesskit` feature is off in the spike). The local web and TUI options have not been measured.

- `egui`/`eframe`: current lean. Light, immediate-mode, MIT/Apache. Weak on rich text editing and accessibility.
- `ratatui`: terminal UI. Lowest RAM and fastest build; poor for corkboards and graphs.
- Local web UI: `tiny_http` + static HTML/JS (Cytoscape.js for graphs, vis-timeline for timelines). Best for visuals, but two languages.
- Avoid: Tauri, Electron, Bevy.

**Export / import**
- Pandoc, **run as an external program only** (GPL), for DOCX/EPUB. Optional.
- Typst (Apache-2.0, Rust library) for printable PDFs of boards and outlines.
- Fountain: open spec; write our own small parser/writer.
- Scrivener `.scriv`: folder of RTF + XML; `quick-xml` plus an RTF-to-text step. Read-only.

**Simple AI (no LLMs, optional)**
- Plain techniques written in Rust: pattern matching, fuzzy string matching (edit distance, e.g. the `strsim` crate), word counts and basic statistics.
- Good for: spotting name spelling drift ("Jonah" / "Jonas"), noticing a character mentioned in a scene but not listed, flagging clashing descriptions that match simple patterns ("green eyes" vs. "brown eyes"), and pacing outliers.
- Not attempted: understanding the story, writing text, or adding tags. The writer decides what gets tagged.
- Every finding shows why it was raised and can be dismissed.

**Projects to study for ideas, not to copy code from (GPL)**
- Manuskript (outline/characters/plots), bibisco (character interviews), Trelby and Fountain tools (screenplay format), Foam and Obsidian-style vaults (links/backlinks), Kanka and Notebook.ai (worldbuilding data models).

### 5c. Open-source project

This is an open-source project from the first commit.

- **Licence:** MIT OR Apache-2.0 (the usual Rust dual licence), with both licence files in the repo. Contributions are accepted under the same terms.
- **GPL rule:** never link or copy GPL code. External GPL programs (Pandoc) are called as separate processes only. A `cargo deny` check in CI enforces the licence allowlist.
- **Public from the start:** source on a public Git host, issues and discussions enabled, a plain-language roadmap (this file) kept up to date.
- **Repo essentials:** `README.md` (what it is, screenshot/GIF, quick start), `LICENSE-MIT`, `LICENSE-APACHE`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `CHANGELOG.md`, issue and PR templates.
- **Contributor-friendly:** `good first issue` labels, one-command build and test (`cargo test`), docs for the file format so others can write importers, exporters, and checks.
- **Extension points:** checks are separate modules with a simple trait; importers and exporters are separate crates, so contributors can add one without touching the core.
- **Community of writers, not only programmers:** a "writer feedback" issue template; an `examples/` gallery of sample projects (public-domain stories) that are also test fixtures.
- **CI (free tier):** `cargo fmt`, `clippy`, `test`, `cargo deny`, and a RAM/time budget check on the demo novel.
- **Releases:** tagged versions with prebuilt Linux/macOS/Windows binaries and SemVer. The project format has its own `format_version` and a promise not to break old projects without a migration.
- **Governance (lightweight):** one maintainer to start; decisions recorded in short `docs/decisions/` notes; a stated policy for reviewing and merging contributions.
- **Privacy promise in writing:** no telemetry, no accounts, no network calls unless the user turns on a feature that needs one.
- **Sustainability (later, optional):** donations or sponsorship links; never paywalling core features.

### 5d. Front end

The toolkit is still open (Phase 0 spike). The layout below should hold for any of them.

**Window layout**
- **Left:** the list of views.
- **Middle:** the current view. Selecting a scene opens its card (POV, place, goal, conflict, outcome).
- **Right:** the Findings panel, always visible. Each finding links to its scene and can be dismissed.
- **Top:** project name, plus one box for search and quick idea capture.

**Views, and what each needs from `chekhov-core`**

| View | Shows | Needs from the core | Phase |
|---|---|---|---|
| Outline | Chapters and scenes with status, POV, word count, summary; add scene or idea inline | Ordered scene tree; edit/reorder; word counts; findings count per scene; search | 1 |
| Corkboard | Scene cards colored by POV with thread tags; idea parking lot | Same scene tree; tags and threads; reorder; idea list | 1 (threads: 4) |
| Story bible | Character, place, and item pages; "as of scene N" slider hides later knowledge and relationships | Entries and backlinks; "appears in"; `knowledge_at(character, scene)`; `relationships_at(character, scene)` | 2 (slider: 3, 5, 9) |
| Timeline | A lane per character, scenes placed in story time | Resolved story-time order; presence by character; schedule findings | 1 linear, 3 lanes |
| Knowledge | One fact at a time: reader and characters × scenes (learns, knows, believes wrong, acts), leaks highlighted | `fact_states(fact)` grid; knowledge-leak check | 3 |
| Setups | Ledger of setups and payoffs across scenes: open, paid off, no setup | Setup/payoff links; orphan check | 4 |
| Arcs | Tension curve, structure overlay with beat positions, want/need/belief cards | Per-scene tension values; beat position as % of story; arc fields | 5 |
| Branches | Snapshot history, what-if branches, differences and new findings; switch, merge, discard | Snapshots; branch diff; run checks on both and compare; merge | 6 |
| Findings (panel) | All problems in one list | `check(&Project) -> Vec<Finding>`, each with a severity, message, scene links, and a stable ID so dismissals persist | 3 (full: 7) |

**Rules for the front end**
- No story logic in the UI crate: it asks the core and draws the answer.
- Every view reads the same project data, so an edit in one shows in all.
- Empty and optional fields stay out of the way.
- Findings use words and icons as well as color.
- Notes like "your midpoint lands at 41%" are shown as information, never as errors.

### 5e. Entering facts (proposed)

The knowledge checks are only as good as what gets recorded, so recording has to be nearly free. **If this feels like paperwork, the product fails.**

**Type a tag on its own line in the scene text:**

```markdown
---
title: The ferry
pov: Jonah
place: harbor
when: 3 days after lantern-night
---

Jonah waited until the ferryman turned his back.
@Ines wrongly-believes [[well-key]]
@Jonah acts-on [[well-key]]
```

| Tag | Meaning |
|---|---|
| `@Name learns [[fact]]` | They find out here |
| `@Name suspects [[fact]]` | They have a hunch but don't know |
| `@Name wrongly-believes [[fact]]` | They have it wrong |
| `@Name lies-about [[fact]]` | They know, and say otherwise |
| `@Name acts-on [[fact]]` | They do something that requires knowing it (this is what leak checks test) |
| `@reader learns [[fact]]` | The reader finds out |
| `@reader suspects [[fact]]` | The reader is led to guess it |
| `@plants [[setup]]` / `@pays-off [[setup]]` | Setups and payoffs |

- Names with spaces go in brackets: `@[[Old Tom]] learns [[well-key]]`.
- Autocomplete names and facts after `@` and `[[`. A new fact is created the first time it is typed; its description can wait.
- The same thing by clicking: the scene card has a "What changes here?" row (who, verb, fact) that writes the tag for you.
- Things a character knows before the story starts go in the character's file (`knows: [well-key]`).
- Tags are removed from every export and can be hidden while drafting.
- Everything is optional. An untagged scene produces no warnings.

```
 Scene: The ferry          POV: Jonah   Place: Harbor   Day 5
 ------------------------------------------------------------
 Jonah waited until the ferryman turned his back.

 What changes here?
   Ines   wrongly believes   the key is in the well      [x]
   Jonah  acts on            the key is in the well      [x]  ! not learned yet
   [+ add]
```

**Test before building on it:** tag ten scenes of a real or public-domain story by hand and time it. If it takes more than about a minute per scene, redesign.

### 5f. Protecting the writer's work

- **Safe saves:** write to a temporary file, flush, then rename over the original, so a crash never leaves half a file.
- **Automatic backups:** rotating copies in `.chekhov/backups/`, with a size cap, and a simple restore command.
- **Outside changes:** before saving, check whether the file changed on disk (another editor, a sync tool). If both sides changed, keep both and ask; never overwrite silently.
- **Sync conflicts:** detect conflict copies (Syncthing, Dropbox) and show them.
- **Broken files:** a file that will not parse is reported and left untouched.
- **No silent deletion:** deleted items go to a project trash folder.

### 5g. Usability baseline

- **Install:** prebuilt binaries, an AppImage or Flatpak on Linux, and `cargo install chekhov-cli`. No Rust knowledge needed to run it.
- **Keyboard:** every action reachable without a mouse; shortcuts listed in the app.
- **Accessibility:** scalable text, enough contrast, never color alone. Screen-reader support is part of the front-end spike, since `egui` is weaker here.
- **Dark and light themes.**
- **Non-English text:** full Unicode in names, tags, and search; word counts that work beyond space-separated languages; interface strings kept in one place for later translation.
- **First run:** open the demo project, so a new user sees a real finding right away.

---

## 6. Phases

Each phase should end in something usable. Checkboxes track progress.

### Phase 0 — Foundations
- [ ] Name checks before going public: domain, trademark search, and existing writing software called Chekhov; claim `chekhov` on crates.io with a placeholder and the GitHub repo or org name
- [x] `git init`, add `LICENSE-MIT` and `LICENSE-APACHE`
- [x] Add `README.md` (including a one-page "how a project is laid out"), `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, issue/PR templates
- [x] CI with `fmt`, `clippy`, `test`, and `cargo deny` (licence allowlist)
- [x] Publish the repo and this roadmap publicly
- [ ] Write the data model: Project, Scene, Chapter/Part, Character, Place (with travel times), Item, Fact, Knowledge change, Relationship, Setup/Payoff, Thread, Moment, Idea, Finding
- [ ] Try the fact tags (5e) on ten scenes by hand and time it before fixing the file format
- [x] Define the on-disk format and a sample project folder (a short public-domain-style demo story)
- [x] `cargo new` workspace with `chekhov-core` and `chekhov-cli`; set up the low-RAM build profile and `cargo check` loop
- [ ] Parser/serializer with round-trip tests (hand-edit file → load → save → no diff)
- [x] Safe saves from the first write: temp file then rename; never overwrite a file that failed to parse
- [x] `chekhov check` on the demo novel prints findings (even if there is just one check) before any UI work
- [x] Pick the front end: `egui`, after measuring RAM and compile time (the web and TUI options were not measured)

### Phase 1 — Outline core
- [x] Create and edit scenes
- [ ] Reorder and delete scenes; show chapters in the scene list
- [x] A basic text box for each scene, so there is somewhere to write and type tags (plain text only; editing the files in another editor also works)
- [ ] Views: outline list, corkboard, and a simple linear timeline
- [ ] Scene fields: POV, location, characters present, summary, status, goal/conflict/outcome (all optional)
- [ ] Quick-capture box and idea parking lot
- [x] Undo/redo; autosave to files
- [x] Rotating backups and outside-change detection (5f)
- [ ] Project trash for deleted items (5f)
- [x] Dark and light themes
- [ ] Keyboard access and scalable text (5g)
- [x] Linux install script that builds from source and adds a menu entry
- [ ] A demo project that opens on first run
- [ ] Search across everything
- [x] Simple manuscript import: split a Markdown or plain-text file into chapters and scenes at headings and scene breaks

### Phase 2 — Story bible
- [x] Characters: add and edit them in the window
- [ ] Places and items in the window
- [ ] `[[wiki links]]` between notes and scenes, with backlinks
- [x] Per-character "appears in" derived automatically
- [ ] Tags and saved filters
- [ ] Import characters/scenes from Markdown, CSV, and Scrivener `.scriv` (read-only)

### Phase 3 — Time & knowledge engine *(the wedge)*
- [x] Story-time: relative ("3 days after scene X") and numbered days
- [ ] Calendar dates and custom calendars
- [x] Flashbacks: character knowledge follows story order, not reading order
- [ ] Per-character timeline lanes showing where each character is
- [x] Travel times between places, entered by the writer; no travel warning where none is given
- [x] Impossible-journey check (travel too fast)
- [ ] Age mismatches, and two places at once where no travel time is given
- [x] **Facts** and **knowledge states**: who learns, knows, suspects, believes, or is lying about each fact, per scene
- [x] Fact tags typed in the scene (5e)
- [ ] The "What changes here?" row and autocomplete
- [x] Findings list with dismiss/silence that persists
- [ ] Reader-knowledge track alongside character-knowledge tracks, following reading order
- [x] Knowledge-leak check ("character acts on a fact they haven't learned yet")
- [ ] Mystery/reveal view: what the reader knows vs. suspects vs. doesn't know, over time

### Phase 4 — Setups, payoffs & threads
- [x] Mark a scene as planting/paying off a promise, foreshadow, or Chekhov's gun
- [x] Orphan report: planted and never paid off; paid off with no plant
- [ ] Plot threads/subplots as colored lanes across scenes; thread health (long gaps, dropped threads)
- [ ] Multi-POV views, with a toggle between story order and reading order

### Phase 5 — Arcs, structure & pacing
- [ ] Structure overlays: three-act, Save the Cat, Hero's Journey, Story Grid, Kishōtenketsu, custom — switchable and comparable
- [ ] Beat placement shown against actual scene positions (e.g., "midpoint lands at 38%")
- [ ] Character arc view (want / need / lie / change) with scene-level markers
- [ ] Tension and emotional-value curves derived from scene fields
- [ ] Relationship graph with a scene scrubber
- [ ] Pacing view: scene length, POV balance, action vs. reflection

### Phase 6 — Revision & what-if branches
- [ ] Snapshots of the whole plan, named and diffable
- [ ] Branches: try "what if the mentor lives" without losing the original; merge or discard
- [ ] Ripple view: pick a scene/fact → show everything that depends on it (knowledge, threads, setups, timeline)
- [ ] Revision checklist generated from open findings, notes-to-self, and editor/beta feedback
- [ ] Git-friendly output so users can version the folder themselves

### Phase 7 — Continuity checker
- [ ] One "Findings" panel collecting all checks (schedule, knowledge, orphans, and the pattern checks below)
- [ ] Reasons on dismissed findings, and a view to review or restore them
- [ ] Trait tracker with scene-anchored changes (eye colour, injuries, possessions)
- [ ] Simple pattern checks (no LLM, optional): clashing descriptions, name spelling drift, characters mentioned but not listed

### Phase 8 — Drafting handoff & export
- [ ] Fuller drafting view (distraction-free, building on the Phase 1 text box); scene cards linked to prose files with word counts and status
- [ ] Reverse outline: building on the Phase 1 import, list the known character names found in each; the writer fills in POV and summaries
- [ ] Export: Markdown, DOCX, Fountain (screenplays), Scrivener-friendly, plain outline, printable PDF of boards (fact tags stripped)
- [ ] Round-trip with Obsidian (vault-compatible links)

### Phase 9 — Series, sharing & extras
- [ ] Series bible spanning several projects; shared characters/places/facts
- [ ] Spoiler-aware wiki: entries show only what's revealed up to a chosen point
- [ ] Read-only shareable export (single HTML file) for editors and beta readers, with comment import
- [ ] Interactive/branching-narrative mode and TTRPG campaign prep as variant templates
- [ ] Quick-capture web page for phones on the local network

---

## 7. How we'll know it's working

- A writer can load a 100k-word, 80-scene novel and have the app respond instantly on a 3.5 GB-RAM laptop.
- On a deliberately flawed demo story, the Findings panel catches the planted knowledge leak, impossible journey, and orphaned gun without false-alarm spam.
- Opening the project folder in a plain text editor shows files a human can read and fix.
- A pantser can finish a draft, run reverse outline, and get a useful plan in under ten minutes.
- Two-minute test: a new user adds a scene, a character, and a plot thread without reading docs.
- Tagging what changes in a scene takes under a minute.
- Killing the app in the middle of a save loses nothing already written.
- A flashback does not raise a false knowledge leak.

## 8. First milestone (suggested)

Two checks working end to end on the demo story: **catch a character acting on something they haven't learned yet**, and **catch a setup that never pays off.**

It needs:
- Phase 0
- From Phase 1: scenes, chapters, outline view, the scene text box, simple manuscript import, safe saves and backups
- From Phase 2: basic characters
- From Phase 3: facts and fact tags, story vs. reading order, the knowledge-leak check, and a findings list with dismiss
- From Phase 4: `@plants` / `@pays-off` tags and the unpaid-setup check

If those checks feel like magic, the product has a reason to exist.

### Before inviting writers

- [x] **A ready-made download** (AppImage or binary on a GitHub release, built by CI), so writers don't need Rust
- [ ] Reorder and delete scenes, and show chapters (Phase 1)
- [ ] Add and edit places and their travel times in the window; today the files are made by hand
- [ ] Try non-English text (accents, Cyrillic, Greek, CJK): display, typing, tags, and names; bundle or load fonts where needed
- [ ] Check screen-reader support (eframe's `accesskit` feature is currently off)

### Then: test with real writers

- [ ] Find 3–5 writers (include at least one who doesn't outline) and have them use it on their own story
- [ ] Watch where they get stuck, especially while tagging facts
- [ ] Count false alarms
- [ ] Revise the tags and the roadmap before going further into Phase 3 and beyond
