# Calibrating the model

This page explains what `contribmap calibrate` measures, how to read its
numbers, and when to switch the level model.

**On this page**

- [What calibrate measures](#what-calibrate-measures)
- [What a fit number means](#what-a-fit-number-means)
- [Reading the output](#reading-the-output)
- [When to switch models](#when-to-switch-models)
- [When the model refuses to claim](#when-the-model-refuses-to-claim)

## What calibrate measures

`contribmap calibrate` answers one question: **on days that have already
happened, how often would this model have drawn the level GitHub drew?** It
measures reproduction of levels GitHub has already displayed; it does not
validate GitHub's algorithm and does not reverse-engineer it. GitHub's actual
levels stay authoritative.

It needs GitHub's calendar — past days with GitHub's levels are the evidence —
so with `source = "local"` it refuses: `calibration needs GitHub's calendar; run
with --source both or github` (exit 4).

The order of the steps matters more than the arithmetic:

1. The chronological split is fixed **before any selection**: the earliest 70 %
   of the past active days are *training*, the rest are *holdout*.
2. A model family and its parameters are selected on the training days only.
3. That selection is scored on the holdout days — the **holdout fit**.
4. The selection is repeated on all past active days — that is the model used
   for projections — and its **historical fit** is an in-sample diagnostic.

Cut-offs come from counts alone, never from GitHub's level labels, so using the
whole window's counts is not leakage. The holdout fit describes the selection
*procedure*, not the final model; it is the one that says something about a
year the model has not seen.

## What a fit number means

A fit is a share between 0 and 1: the fraction of active days on which the
model's level equals GitHub's level. `1.000` means every active day matched.
Each fit is printed with the number of active days it was measured on —
`n_train`, `n_holdout` and `n_historical` — because a fit over ten days is not
the same evidence as a fit over a year.

A high fit is **not proof of future reliability**: a future year whose
population differs from the past (for example the plan's 135 tied maximum days)
is settled only by measurement, and GitHub's actual levels stay authoritative.

## Reading the output

`contribmap calibrate` prints the header, the chosen model and the fits, then
two tables. The output has this shape (angle brackets mark values that depend on
your history):

```text
calibration · <year>

chosen        active_day_quartiles(<window>, <trim>, <cut>, <ties>)
historical    <fit>  (<n_historical> active days)
holdout       <fit>  (<n_train> train / <n_holdout> held back)
highest count <max_count>
```

followed by:

- **The candidate table** (`Model`, `Fit`, `Days`) — every candidate model and
  parameter combination scored on the training days, best first, with its fit
  and its day count. The chosen model is the winner of that table.
- **The confusion table** (`GitHub`, `Model`, `Days`) — where the chosen model
  and GitHub agreed: each row is a GitHub level, a model level and how many days
  landed there. A row off the diagonal is a day the model would have drawn
  differently.

- **`chosen`** — the model that will be used for projections, with all four
  parameters spelled out.
- **`historical`** — its in-sample fit over all past active days, and how many
  those were.
- **`holdout`** — the fit of the selection procedure on the held-back days, with
  the training and holdout counts.
- **`highest count`** — the highest count among the calibration's active days.

Two notes replace the holdout line when there is too little history:

- **`holdout_unavailable`** — fewer than 40 active days: too few to hold any
  back, so the historical fit is the only one — and it flatters the model.
- **`insufficient_data`** — fewer than 20 active days: too few to calibrate
  anything.

`--json` gives the same as a document: `chosen`, `historical_fit`,
`holdout_fit`, `n_historical`, `n_train`, `n_holdout`, `status`, `max_count`,
`candidates` and `confusion`.

## When to switch models

The default is `active_day_quartiles`, calibrated on your own history. You can
select the legacy model with `--model quarters_of_max` or
`projection.model = "quarters_of_max"` — it is kept for comparison in the
candidate table and is treated as low-confidence, because its cut-offs depend on
the target rather than on the year's distribution.

`projection.min_fit` (default 0.9) is the threshold for trusting the result: when
the historical fit is below it, or a holdout fit exists and is below it,
`projection_unreliable` is raised. Raising `min_fit` makes the warning appear
sooner; lowering it makes the tool more willing to claim a level. The number is
yours to set; the warning is the tool's.

## When the model refuses to claim

| Warning | Raised when |
|---|---|
| `projection_unreliable` | the historical fit is below `projection.min_fit` (default 0.9), or a holdout fit exists and is below it |
| `insufficient_data` | fewer than 20 active days exist, so calibration cannot say anything |

Independently of calibration, a projected level near a tie is marked `uncertain`
when another admissible tie or percentile rule would have drawn a different
level. See [The projection model](../concepts/projection-model.md).

## See also

- [The projection model](../concepts/projection-model.md) — the models and the split.
- [Configuration](../reference/configuration.md) — `projection.model`, `projection.min_fit`.
- [CLI reference](../reference/cli.md) — `contribmap calibrate`.
- [FAQ](../faq.md) — what the calibration fits mean.
