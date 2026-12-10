# Chekhov

A story planner for writers that tracks **what happens, to whom, when, and who knows it**.
Named for Chekhov's gun: every setup should pay off.

![Chekhov showing a story's scenes, the text of one scene, and four continuity warnings](docs/window.png)

Add a short tag while you write, and Chekhov warns you about:

- a character acting on something they haven't learned yet
- a journey that is too short
- a setup that never pays off, or a payoff with no setup

It works offline, needs no account, uses no large language models, and keeps your story
in plain text files that you own.

**This is an early version**, and we're looking for writers to try it.
[Tell us how it goes.](../../issues/new/choose) Keep your own copy of anything important.

## Download (Linux)

1. Get the `.AppImage` file from the [latest release](https://github.com/soupfly/chekhov/releases/latest).
2. Right-click it, choose **Properties**, and allow it to run as a program.
3. Double-click it.

macOS and Windows haven't been tried yet.

## Or build it yourself

You need [Rust](https://rustup.rs) and git. Download this repository, then from its folder:

```bash
scripts/install.sh
```

The first build takes a few minutes. Then open **Chekhov** from your applications menu.

## Your first story

1. On the start screen, choose **Import a manuscript** and pick a `.txt` or `.md` file.
   (Word and LibreOffice documents need saving as plain text first.) To just look around,
   import `examples/sample-manuscript.txt`.
2. A new scene starts at each heading, such as `Chapter 3`, and at each scene break
   (`***`, `* * *` or `#` alone on a line). Your original file isn't changed.
3. Add tags as you go.

## Tags

Put a tag on its own line in a scene:

```
Jonah watched the ferryman turn his back.

@Jonah acts-on [[well-key]]
```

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

Every tag is optional. A story with no tags gets no warnings.

## Writing in the window

- Your work saves two seconds after you stop typing, when you switch scenes, and when you
  close the window. Ctrl+S saves at once, and Ctrl+Z undoes.
- Old versions are kept in your story's `.chekhov/backups/` folder, up to 20 per file.
  They are ordinary text files: to get one back, copy its contents into the scene.
- If another program changes a scene while you're editing it, Chekhov asks which to keep.
- To add a scene, type a title above the scene list and press **Add**. It goes at the end.
- **Move up** and **Move down** reorder scenes. **Delete scene** moves it to your story's
  `.chekhov/trash/` folder; press **Undo** to bring it straight back.
- Add `chapter: Chapter 2` to a scene's header to group it under that heading in the list.
- The **Characters** tab lists your characters. Each page shows which scenes they're in,
  and is where you list what they know before the story starts: `knows: [well-key]`.
- If a finding is fine as it is, press **Dismiss**. You can bring it back under
  **Dismissed**.

## When and where

At the top of each scene is a short header:

```
---
title: The ferry
pov: Jonah
place: harbor
when: day 5
present: [Jonah, Ines]
---
```

`when` accepts `day 5`, `20 years before day 1`, or `3 days after 04-the-ferry`
(a scene's file name). Flashbacks work: characters learn things in story order.

To check journeys, add a file for each place in your story's `places/` folder with
its travel times, for example `places/salt-market.md`:

```
---
name: Salt market
travel:
  harbor: 2 days
---
```

## The files

```
my-story/
  project.toml        title and format version
  scenes/             one Markdown file per scene, read in file-name order
  order.txt           your own scene order, once you've moved one
  characters/         one file per character
  places/             one file per place, with travel times
  facts/              optional descriptions of facts
  dismissed.txt       warnings you've dismissed
```

## Command line

```bash
cargo run -- check examples/demo-novel
```

```bash
cargo run -- import my-novel.txt my-story
```

The sample story in `examples/demo-novel` has four mistakes planted on purpose.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [roadmap](ROADMAP.md).

## Licence

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice.
