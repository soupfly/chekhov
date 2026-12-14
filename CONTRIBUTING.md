# Contributing to Chekhov

Thanks for helping. Feedback from writers is as useful as code.

## If you're a writer

Try it on your own story, then [open an issue](../../issues/new/choose). We especially
want to know:

- where you got stuck
- whether typing tags felt natural or like paperwork
- any warning that was wrong

Please don't paste parts of your manuscript you wouldn't want public. A few made-up
lines that show the problem are enough.

## If you're a programmer

You need a recent stable [Rust](https://rustup.rs).

```bash
cargo test --workspace
cargo fmt
cargo clippy --workspace --all-targets
```

| Folder | What's in it |
|---|---|
| `crates/chekhov-core` | Reading, saving and checking stories. No user interface. |
| `crates/chekhov-cli` | The `chekhov` command |
| `crates/chekhov-ui` | The window (egui) |
| `examples/demo-novel` | A story with four mistakes planted on purpose; the tests expect exactly those |
| `examples/salvage-rights`, `examples/low-tide` | Reference samples with no mistakes; the tests expect none. Both are built into the program, so list any new file in `templates.rs` |

A few rules keep the project healthy:

- Story logic goes in `chekhov-core`, with a test.
- Never lose a writer's work: files are only written through the safe-save code.
- Keep it light. It has to build and run on a computer with little memory, so a new
  dependency needs a good reason.
- No large language models, and nothing that writes or tags the story for the writer.
- No telemetry, accounts or network calls.
- Dependencies must have licences that are compatible with the GPL (see `deny.toml`).

For anything big, open an issue first so we can agree on the approach. The plan is in
[ROADMAP.md](ROADMAP.md).

## Licence

Unless you say otherwise, anything you contribute is licensed under GPL-3.0-or-later,
like the rest of the project.
