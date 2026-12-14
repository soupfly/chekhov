# Chekhov

A story planner for writers that tracks **what happens, to whom, when, and who knows it**.
Named for Chekhov's gun: every setup should pay off.

![Chekhov showing a story's scenes, the text of one scene, and four continuity warnings](docs/window.png)

Add a short tag while you write, and Chekhov warns you about:

- a character acting on something they haven't learned yet
- a journey that is too short
- a setup that never pays off, or a payoff with no setup

It also shows your story as an outline, a corkboard, a timeline, a grid of who knows
what, and graphs of tension, structure and relationships; lets you try "what if" changes
without losing the original; and exports to Word, Scrivener, Obsidian and more.

**[Read the guide](docs/GUIDE.md)**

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

## How to use it

1. **Look at the sample.** The first time you open Chekhov, it opens *The Salt Road*, a
   short story with four mistakes planted on purpose. They're listed on the right; press
   **Go to scene** on one to see what caused it.
2. **Start your own story.** Press **Stories**, type a title, pick a novel, an interactive
   story or a tabletop campaign, and press **Create**. Or import a manuscript (`.txt` or
   `.md`) or a Scrivener project, and it's split into scenes for you.
3. **Write scenes.** On the **Write** view, add a scene and type. It saves by itself.
   Open **Scene card** to note the point of view, place, date, who's there and a one-line
   summary. All of it is optional.
4. **Add your characters and places.** Use the tabs above the scene list. A character's
   page can say what they know before the story starts, when they were born, and details
   like eye color. A place can say how many days it takes to reach another.
5. **Tag what changes.** When a character finds out something, sets something up or pays
   it off, add a tag on its own line:

   ```
   Jonah watched the ferryman turn his back.

   @Jonah acts-on [[well-key]]
   ```

   Or press **What changes here?** and pick from the lists. Tag only what matters to the
   plot.
6. **Read the findings.** The panel on the right lists anything that doesn't add up: a
   leak of knowledge, an impossible journey, a setup that never pays off. Fix it, or press
   **Dismiss** if you meant it.
7. **Plan.** The tabs across the top show your story as an outline, a board of index
   cards, a timeline, a grid of who knows what, your setups and plot threads, and graphs of
   tension and character arcs.
8. **Revise safely.** On **History**, take a snapshot before a big change, or try a
   "what if" in a branch and merge it back only if you like it.
9. **Share it.** On **Share**, export to Word, Markdown, Fountain, Scrivener or Obsidian,
   or make a page that beta readers can comment on in their browser.

For more, press **Help** (or F1) in Chekhov, or [read the guide](docs/GUIDE.md). To see
finished plans, open the two other samples from **Stories** > **Try a sample story**: a
science-fiction story and a mystery.

## Command line

```bash
cargo run -- check examples/demo-novel
```

```bash
cargo run -- import my-novel.txt my-story
```

The sample stories are in `examples/`. `cargo run -- --help` lists the other commands,
and [docs/data-model.md](docs/data-model.md) describes the files.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [roadmap](ROADMAP.md).

## Licence

[GNU General Public License v3.0 or later](LICENSE).
