# The projection model

This page explains how a projected day gets its level: why a future day's level
is unknown, what the two level models are, how calibration measures them, and
when the tool refuses to claim a level at all.

**On this page**

- [Why a future day has no level](#why-a-future-day-has-no-level)
- [The two models](#the-two-models)
- [How active_day_quartiles works](#how-active_day_quartiles-works)
- [Calibration: the historical and holdout fits](#calibration-the-historical-and-holdout-fits)
- [When the model refuses to claim](#when-the-model-refuses-to-claim)
- [An actual level is never modelled](#an-actual-level-is-never-modelled)

## Why a future day has no level

GitHub's calendar returns a level for every day it lists — including future days
inside the current year, which come back with a count of 0 and level `NONE`
**(verified by the 2026-12-07 verification run)**. That is a statement about
today, not a forecast: the level of a day depends on the distribution of the
whole year's active days, which is not known until the year is over.

So a projected day — a day with a count that is not GitHub's own — cannot borrow
a level. It is assigned one by a **level model**, and every projected number
carries the model's name and fit beside it. The model is an estimate; GitHub's
actual levels stay authoritative.

## The two models

| Model | Name in output | Idea | Status |
|---|---|---|---|
| `active_day_quartiles` | `active_day_quartiles(<window>, <trim>, <cut>, <ties>)` | the day's count is ranked against the population of the year's active days | the default |
| `quarters_of_max` | `quarters_of_max(target=<N>)` | the level is `ceil(4·n / max_eff)`, a fraction of the effective maximum | legacy, kept for comparison in `calibrate` |

The default rests on GitHub's own description of the levels as quartiles of
days ("Lowest 25% of days of contributions"). `quarters_of_max` is selectable
with `--model quarters_of_max` or `projection.model = "quarters_of_max"` and is
treated as low-confidence: its cut-offs depend on the target rather than on the
year's distribution.

## How active_day_quartiles works

The model has four parameters. All of them are candidates that calibration
scores; the default combination is `year, no_trim, nearest_rank, ties_lower`.

| Parameter | Values | Meaning |
|---|---|---|
| `window` | `year`, `trailing365` | which days form the population: the calendar year, or the 365 days ending with the window's last date |
| `outlier_trim` | `no_trim`, `iqr_trim` | whether days beyond 1.5 × the interquartile range are left out before the cut-offs are computed |
| `cut_method` | `nearest_rank`, `linear` | how a percentile (25 %, 50 %, 75 %) becomes a cut-off: the value of the nearest rank above it, or interpolated between neighbours |
| `ties` | `ties_lower`, `ties_upper` | whether a day exactly equal to a cut-off stays at the lower level or rises to the level above |

Zero days never enter the population: the model ranks active days only. A count
of 0 is level 0 by definition. The three cut-offs split the active days into
quarters: a day above no cut-off is level 1, above one is level 2, above two is
level 3, above all three is level 4.

The population is built from **projected counts**, one entry per calendar date
of the window: a day's entry is its projected count, which equals GitHub's
count when no local-only term applies. A future day that the calendar lists as 0
and that has no projection stays one entry at 0 — never a second entry and never
both a zero and a projected value. `calibrate` builds its population from actual
counts only.

## Calibration: the historical and holdout fits

`contribmap calibrate` measures how well a candidate model reproduces the levels
GitHub **already displayed** on past days. It does not validate, and does not
reverse-engineer, GitHub's algorithm. The order of the steps matters more than
the arithmetic:

1. The chronological split is fixed **before any selection**: the earliest 70 %
   of the past active days are training, the rest are holdout.
2. A model family and its parameters are selected on the training days only.
3. That selection is scored on the holdout days — the **holdout fit**. Cut-offs
   come from counts alone, never from GitHub's level labels, so using the whole
   window's counts is not leakage.
4. The selection is repeated on all past active days — that is the model used
   for projections — and its **historical fit** is an in-sample diagnostic.

The holdout fit describes the selection *procedure*, not the final model. Each
fit is reported with the number of active days it was measured on: `n_train`,
`n_holdout`, `n_historical`. A holdout is unavailable below 40 active days
(`holdout_unavailable`), and calibration draws no conclusion at all below 20
active days (`insufficient_data`). The table `calibrate` prints shows every
candidate's training fit, best first, with the chosen model marked, and where
the chosen model and GitHub agreed and disagreed.

A high fit is **not proof of future reliability**: a future year whose
population differs from the past is settled only by measurement, and GitHub's
actual levels stay authoritative.

## When the model refuses to claim

| Warning | Raised when |
|---|---|
| `projection_unreliable` | the historical fit is below `projection.min_fit` (default 0.9), or a holdout fit exists and is below it |
| `insufficient_data` | fewer than 20 active days exist, so calibration cannot say anything |
| `projection_extrapolated` | the projected population is unlike the one calibration saw: fewer than 40 calibration active days, or a projected count above the highest count among the calibration's active days |

Independently of calibration, a **projected level is marked `uncertain`** when
another admissible tie or percentile rule would have drawn a different level for
that day, or when the day's count contains a commit whose eligibility is
uncertain. Experiment 4 established that ties resolve consistently, not which
side of a cut-off they fall on, so the four variants of the chosen model
(`nearest_rank`/`linear` × `ties_lower`/`ties_upper`) decide whether a level is
ambiguous. `uncertain` is shown beside the number in the terminal, in JSON and
as a badge in the web interface.

## An actual level is never modelled

When a day's projected count equals GitHub's count, the day uses GitHub's own
level — the model is not consulted, and the value is marked as GitHub's. Only a
day whose projected count differs from GitHub's (or that has no GitHub count)
goes through the model. This is the same rule as
[Provenance](provenance.md): a projected level is always labelled as one, and an
actual level is never repainted by the model.

## See also

- [Levels and palettes](levels-and-palettes.md) — the five levels and how cells are painted.
- [Provenance](provenance.md) — how a projected number says so.
- [Calibrating the model](../guides/calibrating.md) — reading the `calibrate` table.
- [Configuration](../reference/configuration.md) — `projection.model`, `projection.min_fit`, `projection.include`.
- [FAQ](../faq.md) — the same rules in question-and-answer form.
