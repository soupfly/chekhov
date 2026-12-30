# Chekhov guide

Chekhov is a story planner that catches continuity mistakes. You write your scenes, note
now and then what changes in them, and it tells you when something doesn't add up.

- [Getting started](#getting-started)
- [The window](#the-window)
- [Writing](#writing)
- [Tags: telling Chekhov what changes](#tags-telling-chekhov-what-changes)
- [When and where](#when-and-where)
- [Findings](#findings)
- [Characters, places and items](#characters-places-and-items)
- [Planning views](#planning-views)
- [Who knows what](#who-knows-what)
- [Setups and plot threads](#setups-and-plot-threads)
- [Arcs, structure and pacing](#arcs-structure-and-pacing)
- [Revising](#revising)
- [Getting things in and out](#getting-things-in-and-out)
- [Series, calendars and interactive stories](#series-calendars-and-interactive-stories)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Your files](#your-files)
- [When something goes wrong](#when-something-goes-wrong)

## Getting started

### Install

On Linux, download the `.AppImage` file from the
[latest release](https://github.com/soupfly/chekhov/releases/latest), right-click it,
choose **Properties**, allow it to run as a program, and double-click it.

### The sample stories

The first time you open Chekhov, it puts a short sample story called *The Salt Road* in
your Documents folder and opens it. It has four mistakes planted on purpose, listed on the
right. Click **Go to scene** on any of them to see what caused it. It's yours to break.

Two more samples are there to look at for reference. Neither has any mistakes, so they show
what a finished plan looks like:

- ***Salvage Rights*** (science fiction): a salvage crew, a derelict colony ship and a
  captain with a secret. Shows travel times, a flashback, setups and payoffs, character
  arcs and Save the Cat beats.
- ***Low Tide at the Larkspur*** (mystery): a painting vanishes from a seaside hotel in
  1952. Shows real dates and times, clues planted and paid off, who knows what and when,
  and the Three acts beats.

Each has a `README.md` in its folder with things to try.

### Your own story

Press **Stories** (top left) to reach the start screen. From there you can:

- **Create a new story.** Type a title and pick a kind: a novel, an interactive story, or a
  tabletop campaign.
- **Import a manuscript.** Pick a `.txt` or `.md` file. A new scene starts at each
  heading, such as `Chapter 3`, and at each scene break (`***`, `* * *` or `#` alone on a
  line). Your original isn't changed. Save Word or LibreOffice documents as plain text
  first.
- **Import a Scrivener project** with the same button: pick the `.scriv` folder.
- **Help** opens this guide inside Chekhov. F1 does the same anywhere.
- **Try a sample story**: a fresh copy of *The Salt Road*, *Salvage Rights* or *Low Tide at
  the Larkspur*.

You don't need to plan anything before writing, or tag anything before it's useful.

## The window

![The Chekhov window: scenes on the left, one scene's text in the middle, findings on the right](window.png)

- **Top:** search, a box for jotting ideas, light or dark mode, **Help** for this guide
  (or press F1), and **Keys** for the list of shortcuts.
- **Tabs:** the nine views, from **Write** to **Share**.
- **Right:** the findings. They stay there whichever view you're in.

## Writing

On the **Write** view, pick a scene on the left and type. Your work saves by itself two
seconds after you stop; the top bar says **Saved**.

- **Add a scene:** type a title above the list and press **Add**.
- **Reorder:** **Move up** and **Move down**.
- **Delete:** **Delete scene**, with **Undo** if you didn't mean it.
- **Focus:** hides everything except your words.
- **Earlier versions:** tick the box to see older copies of this page and put one back.
- **Filter:** show only some scenes, such as `pov:Mara status:draft`. You can filter by
  `pov:`, `who:`, `place:`, `status:`, `label:`, `thread:` or any word, and save a filter
  under a name.

### The scene card

Each scene starts with a short header between two `---` lines:

```
---
title: The ferry
pov: Jonah
place: Harbor
when: day 5
present: [Jonah, Ines]
---
```

You can type it, or open **Scene card** and fill in the form. Everything is optional:
title, chapter, point of view, place, time, who's there, summary, status, goal, conflict,
outcome, plot threads, labels, tension, mood, kind and beat.

Give scenes the same `chapter:` to group them under a heading.

### Outlining a draft you've already written

Import your manuscript, then add your characters. Each scene then lists the characters its
text names; click a name to add it to who's there. Fill in point of view and a one-line
summary as you go, and the Outline view becomes a plan of the book you wrote.

## Tags: telling Chekhov what changes

A tag is one line in a scene, starting with `@`:

```
Jonah waited until the ferryman turned his back.

@Jonah acts-on [[well-key]]
```

`well-key` is a name you make up for a **fact**: something a character can know or not
know. Use the same name each time you mean the same fact; capitals don't matter. Tags
never appear in what you export.

| Tag | Meaning |
|---|---|
| `@Name learns [[fact]]` | They find out here |
| `@Name suspects [[fact]]` | They have a hunch |
| `@Name wrongly-believes [[fact]]` | They have it wrong |
| `@Name lies-about [[fact]]` | They know, and say otherwise |
| `@Name acts-on [[fact]]` | They do something that needs them to know it |
| `@reader learns [[fact]]` | The reader finds out |
| `@plants [[thing]]` | Something is set up |
| `@pays-off [[thing]]` | It pays off |
| `@Name has [[eyes: green]]` | A detail about them, which later scenes shouldn't contradict |
| `@Name now [[arm: broken]]` | That detail changes here |
| `@Name feels [[Jonah: distrust]]` | How they feel about someone, from here on |
| `@Name arc [[forgives herself]]` | A step in their character arc |

A name with a space goes in brackets: `@[[Old Tom]] learns [[well-key]]`.

If a character goes by other names, list them on their page, as in
`aliases: [Tom, Grandpa]`, and any of them will do. The spoiler-safe wiki is the
exception: an alias may be a disguise, so what happens under one isn't shown on the
character's page.

**Two shortcuts.** As you type `@` or `[[`, suggestions appear above the text; click one,
or press Ctrl+Space for the first. Or open **What changes here?**, choose who, what and
which fact, and press **Add**.

Tag only what matters to your plot. A few tags on the secrets that drive the story are
worth more than tagging everything.

## When and where

Chekhov can check travel and timing if scenes say when and where they happen.

`when:` accepts:

| You write | Meaning |
|---|---|
| `day 5` | Day 5 of the story |
| `1842-03-05` | A calendar date |
| `day 5 14:30` | With a time of day |
| `3 days after 04-the-ferry` | Counted from another scene (its file name) |
| `20 years before day 1` | A flashback |

A scene with no `when:` is assumed to follow the one before it.

Characters learn things in the order they *happen*, so a flashback doesn't confuse the
checks. The reader learns things in the order they're *read*.

For travel, add your places (Write view, **Places** tab), open one, and set how many days
it takes to reach another. A time works in both directions. With no travel time set,
there's no travel warning.

## Findings

The panel on the right lists what doesn't add up:

| Finding | What it means |
|---|---|
| Knowledge leak | Someone acts on, or lies about, a fact they haven't learned yet |
| Impossible journey | Someone gets somewhere faster than your travel time allows |
| In two places at once | Same day and time, different places |
| Setup never paid off | Something planted that goes nowhere |
| Payoff with no setup | Something pays off that was never planted |
| Not born yet / Already dead | A scene is dated outside someone's lifetime |
| Descriptions clash | Green eyes here, brown eyes there |
| Possible misspelled name | A name in a tag or "Who's there" is one letter off another |
| Choice leads nowhere / Scene can't be reached | Interactive stories only |

Tick **Also look for name slips** to also get guesses about misspelled names in your prose, and
characters named in a scene but missing from its "Who's there".

If a finding is fine, because the mistake is your character's or you meant it, press
**Dismiss**. It stays dismissed. Under **Dismissed** you can note why, or bring it back.

## Characters, places and items

Switch tabs above the list on the Write view. Each is a page you can write anything in.

A character's header can hold what Chekhov should know about them:

```
---
name: Mara
knows: [lullaby]
born: 1820-05-01
traits:
  eyes: green
want: To be left alone
need: Her sister
lie: She is better off by herself
change: Lets Ines in
---
```

- `knows:` is what they know before the story starts.
- `born:` and `died:` are checked against dated scenes.
- **As of a scene** shows what they knew, what they were like and how they felt at any
  point in the story.

### Renaming

To rename a character, open their page, type the new name and press **Rename everywhere**.
To rename a fact, choose it on the **Knowledge** view and press **Rename this fact**.
Giving a fact the name of another makes the two one.

Tags, scene cards, `knows:`, relationships and `[[links]]` change. Your prose doesn't, and
neither do aliases or what you wrote under them. A snapshot is saved first, so you can go
back on the **History** view. Names shared with a series can't be renamed from one book.
A what-if branch made earlier still has the old name, so rename there too before merging.

Type `[[Old Tom]]` in any page to link to another; each page lists what links to it.

## Planning views

- **Outline:** every scene in a table, with point of view, status, words and summary.
- **Board:** index cards colored by point of view, beside an **idea parking lot** for
  anything that doesn't have a home yet.
- **Timeline:** scenes in the order things happen, or the order they're read, as one list
  or with a lane for each character.

![The timeline, with a flashback shown first because it happens first](images/timeline.png)

## Who knows what

The **Knowledge** view shows one fact across every scene, for the reader and each
character. A character acting on it too early is marked **LEAK!**

![A grid showing when each character knows a fact](images/knowledge.png)

**What the reader knows** shows every fact at once, which is useful for planning
mysteries and reveals.

## Setups and plot threads

**Setups & threads** lists each thing you planted and whether it has paid off. Below it,
each plot thread (from the `threads:` on your scene cards) is a lane across the story, so
you can see where one goes quiet for too long.

## Arcs, structure and pacing

The **Arcs** view is for looking, not for rules. Nothing here counts as a mistake.

- **Tension:** a graph of each scene's tension (0 to 10) and mood (-10 to 10).
- **Structure:** compare your story with three acts, Save the Cat, the Hero's Journey,
  Story Grid or Kishōtenketsu. Mark a scene by typing the beat's name, such as
  `Midpoint`, in its **Beat** box. You can also make your own shape.
- **Character arcs:** each character's want, need, lie and change, with the steps you've
  tagged.
- **Relationships:** who feels what about whom, as of any scene.
- **Pacing:** scene lengths, and the balance of points of view and kinds of scene.

![Characters connected by how they feel about each other](images/relationships.png)

## Revising

On the **History** view:

- **Snapshots** save a copy of the whole story. Take one before a big change. Compare it
  with now, or go back to it; going back saves the present version first.
- **What-if branches** are copies to experiment in ("what if the mentor lives"). Open one,
  change anything, and compare to see what's different and which problems it creates or
  fixes. Then merge it in, or discard it. If the same file changed in both places, yours
  is kept and you're told which.
- **What depends on a scene** lists what would be affected if you changed or cut it.
- **Revision list** gathers open findings, your notes to self, and readers' comments.

A line starting `TODO` or `%%` in a scene is a note to yourself. It shows on the revision
list and is left out of exports.

## Getting things in and out

Everything here is on the **Share** view.

### Export

| Format | Use it for |
|---|---|
| Manuscript (Word or Markdown) | Sending or formatting your book |
| Screenplay (Fountain) | Screenwriting programs |
| Outline | A plain-text summary |
| Scene cards | A page to print (or save as PDF from your browser) |
| Page for readers to comment on | Beta readers and editors |
| Spoiler-safe wiki | Character and place pages that reveal nothing past a scene you choose |
| Scrivener folder | Dragging into Scrivener |
| Obsidian vault | Opening in Obsidian |

Tags and notes to self are left out. An export never replaces an existing file.

### Getting comments from readers

1. Export **Page for readers to comment on** and send them the file.
2. They open it in any web browser, type under each scene, and press **Save my comments**.
3. They send you the file it saves. On the Share view, enter its path (or drag it onto the
   window) and press **Add reader comments**.

They don't need Chekhov or an account.

### Import

Add characters, places, items or scenes from a spreadsheet saved as `.csv` (the first row
needs a `name` or `title` column; a `notes` column becomes the page's text) or from a
folder of `.md` or `.txt` notes.

### Ideas from your phone

Press **Turn on** under *Ideas from your phone*, then open the address shown on your
phone, on the same Wi-Fi. Whatever you type lands in the idea parking lot. It stops when
you press **Stop** or close Chekhov. Anyone who has the exact address can add ideas while
it's on, but can't read your story.

## Series, calendars and interactive stories

At the bottom of the Share view:

- **Series folder:** share characters, places and items between books. Set the same folder
  in each book, then press **Share with the series** on a page.
- **Your own calendar:** for invented months, write them with their lengths, such as
  `Frost:30, Thaw:31`. Then date scenes like `5 Thaw 102`.
- **Interactive story:** each scene card gets a **Leads to** box. Chekhov warns about
  choices that go nowhere and scenes no path reaches.

## Keyboard shortcuts

| Keys | Does |
|---|---|
| F1 | Open or close this guide |
| Ctrl+1 to Ctrl+9 | Switch view |
| Ctrl+N | New scene, character, place or item |
| Ctrl+F | Search everything |
| Ctrl+I | Jot down an idea |
| Ctrl+D | Focus mode, on and off |
| Ctrl+PageUp / PageDown | Previous or next scene |
| Alt+Up / Down | Move this scene earlier or later |
| Ctrl+Space | Accept the first suggestion |
| Ctrl+S | Save now |
| Ctrl+Z | Undo typing |
| Ctrl+Plus / Minus / 0 | Bigger or smaller text |
| Tab, Shift+Tab, Space | Move between buttons and press them |

## Your files

A story is an ordinary folder of text files. You can open, copy, sync or version them with
anything.

```
my-story/
  project.toml     title and settings
  scenes/          one file per scene
  characters/      one file per character
  places/          one file per place
  items/           one file per item
  order.txt        your scene order, once you've moved one
  ideas.md         the idea parking lot
  dismissed.txt    findings you've dismissed
  .chekhov/        backups, trash, snapshots and branches
```

Chekhov works offline. It has no account, sends nothing anywhere, and uses no AI language
models: the checks are plain rules applied to what you tagged.

## When something goes wrong

- **I lost some text.** On the page, tick **Earlier versions**. Up to 20 are kept for each
  file in `.chekhov/backups/`.
- **I deleted a scene.** Press **Undo**, or look in `.chekhov/trash/`.
- **"Another program changed this file."** Choose which version to keep. The other goes
  into the backups.
- **A finding is wrong.** Dismiss it. If Chekhov misread your story,
  [tell us](https://github.com/soupfly/chekhov/issues/new/choose).
- **I expected a finding and got none.** Check that the fact has exactly the same name in
  both tags (apart from capitals), and that other names a character goes by are listed as
  their aliases.
- **Letters show as boxes.** Install a font for that language, such as Noto, and restart
  Chekhov.

### From the command line

If you built Chekhov from source, the `chekhov` command can check, import, export and take
snapshots. Run `chekhov --help` for the list.
