# Levels and palettes

This page explains GitHub's five levels, how a count becomes a level, which
colours the tool paints a cell with, and why a counted cell is never repainted
by a target.

**On this page**

- [GitHub's five levels](#githubs-five-levels)
- [A level is relative to the year](#a-level-is-relative-to-the-year)
- [A counted cell is never repainted](#a-counted-cell-is-never-repainted)
- [The palette](#the-palette)
- [Dark and light](#dark-and-light)
- [Reading the terminal grid](#reading-the-terminal-grid)

## GitHub's five levels

GitHub's calendar returns one level per day, and the tool indexes them 0–4:

| GitHub's name | Index | Meaning |
|---|---|---|
| `NONE` | 0 | no contributions |
| `FIRST_QUARTILE` | 1 | the lowest quarter of active days |
| `SECOND_QUARTILE` | 2 | the second quarter |
| `THIRD_QUARTILE` | 3 | the third quarter |
| `FOURTH_QUARTILE` | 4 | the top quarter — what the tool calls the **top level** |

An **actual** level is GitHub's own value, copied as returned together with the
colour string GitHub sent. A **projected** level is the output of the level
model described in [The projection model](projection-model.md). The two are
never mixed: the JSON keeps them in different containers, the terminal labels
the projected one, and the web interface badges it.

## A level is relative to the year

The level is a quartile of the year's **active days** — the days with at least
one contribution — not a fraction of your target. In a quiet year a handful of
contributions reaches the top level; in a busy year the same count sits in the
middle. That is why the tool reports a text day's target status (count against
`target_contributions`) and its level status (level against
`FOURTH_QUARTILE`) separately, and why it never claims that reaching the target
guarantees the level.

Ties resolve consistently: when 135 days were tied at 12 commits, GitHub gave
every one of them the same level, and 30 days tied at 7 likewise **(verified by
experiment, 2026-12-07)**. The level model's `ties` parameter records which side
of a cut-off a tie falls on; where the rule has not been observed, a projected
level near a tie is marked `uncertain`.

## A counted cell is never repainted

A cell GitHub counted keeps GitHub's colour and level. A target — a text day's
`target_contributions`, a background day's planned level — is never painted over
an actual figure, and a projected figure never replaces an actual one. In the
web interface an actual cell is filled with the colour string GitHub returned; a
projected, plan or diff cell is filled from the configured palette and marked
(hatched, ringed or glyph-drawn) so the two cannot be confused.

## The palette

The `[palette]` section of the configuration sets the colours used for
**projected, plan and diff cells only**. Actual cells always use GitHub's own
colour. The defaults are the dark ramp:

```toml
[palette]
l0 = "#151b23"   # no contributions
l1 = "#033a16"   # first quartile
l2 = "#196c2e"   # second quartile
l3 = "#2ea043"   # third quartile
l4 = "#56d364"   # fourth quartile
```

The dark defaults are marked **unverified** in the configuration reference: the
verification run did not capture GitHub's colour strings, so they were chosen to
sit beside GitHub's dark ramp rather than measured from it. The palette is
yours to change — any `#rrggbb` value is accepted, and a value that does not
parse is left unpainted rather than failing a run.

## Dark and light

The web interface is dark-first: the first load follows the operating system's
`prefers-color-scheme`, a choice is remembered per tab, and the sun/moon button
switches the theme. The theme's cell ramp is the palette above in dark, and
GitHub's light ramp in light (`#ebedf0`, `#9be9a8`, `#40c463`, `#30a14e`,
`#216e39`). In the terminal the palette paints the cells when colour is on;
`NO_COLOR` or `--no-color` disables colour, and `--ascii` prints the level as a
digit `0`–`4` instead of a block.

## Reading the terminal grid

```sh
contribmap graph --mode plan
```

```text
      Jan       Feb     Mar     Apr     May       Jun     Jul     Aug       Sep     Oct       Nov     Dec
      █T█T█T█T█T· · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
Mon   · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
      · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
Wed   · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
      · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
Fri · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
    · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · ·   
0 = none, 4 = top level, the glyph marks a text day
```

- **Seven rows**, Sunday at the top, Monday, Wednesday and Friday labelled; one
  column per week, with the month labels above.
- **Two characters per day**: a block — `·` for level 0, `█` for any level
  above — then the plan's glyph on a text day. In colour, `█` is painted from
  the palette so the four levels differ; without colour every non-zero level
  looks the same.
- **The four modes**: `actual` shows GitHub's levels; `projected` adds what the
  clones hold (`p` marks a day GitHub counted 0 and the projection lifts);
  `plan` shows what the plan intends — a text day at the top level with its
  glyph, a background day at its planned level; `diff` marks disagreements
  (`!` short or below the top level, `+` stray, `~` mismatch, `.` otherwise).
- `--compact` uses one character per day for narrow terminals; `--ascii` prints
  digits instead of blocks.

The graphical version is in [The web interface](../guides/web-interface.md).

## See also

- [The projection model](projection-model.md) — how a projected level is chosen.
- [Text days and the plan file](text-days-and-plans.md) — target status and level status.
- [Configuration](../reference/configuration.md) — `[palette]`, `contrast_warn_level`.
- [The web interface](../guides/web-interface.md) — the graph and its legend.
