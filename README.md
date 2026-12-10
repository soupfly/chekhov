# Chekhov

A story planner for writers that tracks **what happens, to whom, when, and who knows it**.
Named for Chekhov's gun: every setup should pay off.

Early days: you can bring in a manuscript, edit its scenes in a window, and check it.

## Try it

```bash
cargo run -- check examples/demo-novel
```

It reports:

- a character acting on something they haven't learned yet
- a journey that is too short
- a setup that never pays off, or a payoff with no setup

## Install it (Linux)

You need [Rust](https://rustup.rs). Then, from this folder:

```bash
scripts/install.sh
```

Chekhov appears in your applications menu. Its start screen lets you create a story,
open one, or import a `.txt` or `.md` manuscript.

## Open the window

```bash
cargo run --release -p chekhov-ui -- examples/demo-novel
```

It shows your scenes, an editor and the findings. The first build takes a few minutes.

- Your work saves two seconds after you stop typing, when you switch scenes, and when you
  close the window. Ctrl+S saves at once, and Ctrl+Z undoes.
- Old versions are kept in your story's `.chekhov/backups/` folder, up to 20 per scene.
  They are ordinary text files: to get one back, copy its contents into the scene.
- If another program changes a scene while you're editing it, Chekhov asks which to keep.
- To add a scene, type a title above the scene list and press **Add**. It goes at the end.
- The **Characters** tab lists your characters. Type a name and press **Add** to make one.
  Each page shows which scenes they're in, and is where you list what they know before
  the story starts.
- If a finding is fine as it is, press **Dismiss**. It stays hidden, and you can bring it back
  under **Dismissed**. The list is saved in your story's `dismissed.txt`.

## Bring in your own story

```bash
cargo run -- import my-novel.md my-story
```

This splits a Markdown or plain-text file into one file per scene, in a new folder.
A new scene starts at each heading (`## The ferry`, or a line like `Chapter 3`) and at
each scene break (`***`, `* * *` or `#` alone on a line). Your original file is not changed,
and Chekhov won't import into a folder that already has something in it.

Word and LibreOffice files need saving as plain text first.

Then add tags to the scenes and run `cargo run -- check my-story`.

## How a project is laid out

```
my-story/
  project.toml        title and format version
  scenes/             one Markdown file per scene, read in file-name order
  characters/         one file per character
  places/             one file per place, with travel times
  facts/              optional descriptions of facts
```

A scene:

```markdown
---
title: The ferry
pov: Jonah
place: harbor
when: day 5
present: [Jonah, Ines]
---

Jonah watched the ferryman turn his back.

@Jonah acts-on [[well-key]]
```

Tags go on their own line:

| Tag | Meaning |
|---|---|
| `@Name learns [[fact]]` | They find out here |
| `@Name suspects [[fact]]` | They have a hunch |
| `@Name wrongly-believes [[fact]]` | They have it wrong |
| `@Name lies-about [[fact]]` | They know, and say otherwise |
| `@Name acts-on [[fact]]` | They do something that requires knowing it |
| `@reader learns [[fact]]` | The reader finds out |
| `@plants [[setup]]` | Something is set up |
| `@pays-off [[setup]]` | It pays off |

Names with spaces go in brackets: `@[[Old Tom]] learns [[well-key]]`.

`when` accepts `day 5`, `20 years before day 1`, or `3 days after 04-the-ferry`
(a scene's file name). A scene without `when` happens at the same time as the one before it.

A character who knows something before the story starts lists it: `knows: [well-key]`.

A place lists travel times: 

```markdown
---
name: Salt market
travel:
  harbor: 2 days
---
```

## Licence

MIT OR Apache-2.0, at your choice.
