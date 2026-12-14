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

## Your first story

The first time you open Chekhov, it opens a short sample story with four mistakes planted
on purpose. Press **Stories** to create your own, to import a manuscript or a Scrivener
project, or to open one of two finished samples, a science-fiction story and a mystery.

As you write, add a tag on its own line when something changes:

```
Jonah watched the ferryman turn his back.

@Jonah acts-on [[well-key]]
```

Every tag is optional. The [guide](docs/GUIDE.md) explains them all, and everything else.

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
