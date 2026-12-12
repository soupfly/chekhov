# What `chekhov check` should find

*The Glass Orchard* is a larger sample: a murder mystery in 22 scenes and 5 chapters,
with 8 characters, 6 places, 3 items, an invented calendar (`months` in `project.toml`),
a flashback, plot threads, arcs, relationships, Save the Cat beats, saved filters, ideas
and reader comments. It has four mistakes planted on purpose.

| # | Finding | Where | Why |
|---|---|---|---|
| 1 | Setup never paid off | Scene 9 | `orchard-bell` is planted and never rings |
| 2 | Impossible journey | Scenes 11 to 14 | Liesl is in Corran on 12 Thaw and back in Kilnmouth on 14 Thaw; the trip takes 4 days |
| 3 | Knowledge leak | Scene 17 | Odile heads for the right tree, but she never learns `formula-in-orchard` (she only saw Wren run, in scene 10) |
| 4 | Descriptions clash | Scene 17 | Odile's eyes are "brown" here and "grey" on her page |

## What it should NOT flag

- **Fenn lying about the debt in scene 3.** His page says he knew `debt-amount` before the story began.
- **Odile lying in scene 5.** Her page says she knows `odile-visited-workshop`.
- **Osric in scene 8.** He died on 1 Thaw 412, but scene 8 is a flashback a year earlier.
- **Scene 12 coming after scene 11.** It is read later but happens earlier (10 Thaw), so
  characters' knowledge follows the dates. The `TODO` line in it shows on the revision list.
- **Wren's hands changing.** Scenes 13 and 21 use `now`, which records a change, not a clash.
- **Della acting on `who-killed-osric` in scene 19.** She learns it in scene 16. Her earlier
  `wrongly-believes` in scene 7 is a wrong belief, not knowledge.
