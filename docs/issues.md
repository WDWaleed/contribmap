# Known issues

Things found while using the tool that are not yet fixed. Each entry says what
was seen, why it happens, and what a fix would touch — so it can be picked up
without re-deriving the analysis. Planned work is in
[`improvements.md`](improvements.md).

## 1. `graph --compact` is unreadable

**Seen:** `contribmap graph --compact` (and the automatic fallback on a narrow
terminal) prints one character per day with no spacing at all, so a row reads as
an unbroken block of `█` and `·` and the week boundaries disappear.

**Why:** in compact mode `render()` returns a single painted block per day with
no separator, and `month_row` spaces its labels by `cell_width = 1`. A day's
position can only be recovered by counting characters, which the eye cannot do
reliably at 53 columns.

**What a fix would touch:** `crates/contribmap-cli/src/commands/graph.rs` —
`cell()` and `month_row()` for the spacing, and the `FULL_WIDTH` constant if the
compact width changes. Options worth weighing:

- keep one character per day but insert a thin separator every week, or
- alternate the background of adjacent weeks so columns group visually, or
- drop `--compact` entirely and let a narrow terminal wrap with a note.

**Status:** reported by the owner on 2027-01-17, not fixed. `--ascii` is a
readable alternative in the meantime because the digits are distinguishable
without colour.
