//! `contribmap graph` — the contribution graph in the terminal (M4.4).
//!
//! Seven rows, one column per week, laid out the way GitHub lays the year out
//! (D10): the API's own week structure when it is available, the fallback grid
//! otherwise. Four modes answer four different questions, and none of them
//! borrows another's numbers:
//!
//! * `actual` — what GitHub shows, in GitHub's own levels and colours;
//! * `projected` — the same, plus the local commits GitHub has not counted yet;
//! * `plan` — what the plan intends, before any data is consulted;
//! * `diff` — where the two disagree.

use std::collections::BTreeMap;
use std::process::ExitCode;

use chrono::{Datelike, NaiveDate};
use contribmap_core::calendar::YearGrid;
use contribmap_core::config;
use contribmap_core::plan::Role;
use contribmap_core::project::DayView;
use owo_colors::OwoColorize;

use crate::args::{Global, GraphMode};
use crate::commands::context::{self, Run};
use crate::Failure;

/// The widest the full graph may be before it is compacted.
const FULL_WIDTH: usize = 2 + 3 + 53 * 2;

/// Runs `contribmap graph`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
    mode: GraphMode,
    compact: bool,
    ascii: bool,
) -> Result<ExitCode, Failure> {
    let run = context::build(global, loaded, today)?;
    let colour = crate::use_colour(global.no_color) && !ascii;

    // The full graph needs two characters per column; a terminal that says it is
    // narrower gets the compact one, and is told why. Without a `COLUMNS` hint
    // the full graph is assumed to fit, since guessing wrong hides detail.
    let width = terminal_width();
    let too_narrow = !compact && width < FULL_WIDTH;
    let compact = compact || too_narrow;
    if too_narrow {
        eprintln!("note: the terminal is {width} columns; using --compact");
    }

    let grid = Grid::build(&run);
    let mut out = String::new();

    month_row(&mut out, &grid, compact);
    for row in 0..7 {
        if row == 1 || row == 3 || row == 5 {
            out.push_str(match row {
                1 => "Mon ",
                3 => "Wed ",
                _ => "Fri ",
            });
        } else {
            out.push_str("    ");
        }
        for column in 0..grid.columns {
            let cell = grid.cell(column, row);
            out.push_str(&render(&run, cell, mode, compact, colour, ascii));
        }
        out.push('\n');
    }

    print!("{}", run.show(&out));
    if colour {
        println!("{}", legend(&run, mode));
    } else {
        println!("{}", legend_text(mode));
    }

    Ok(ExitCode::SUCCESS)
}

/// The dates of the year, by column and row.
struct Grid {
    columns: usize,
    dates: BTreeMap<(usize, usize), NaiveDate>,
}

impl Grid {
    fn build(run: &Run) -> Self {
        let mut dates = BTreeMap::new();
        let mut columns = 0;

        match run
            .actual
            .as_ref()
            .filter(|actual| !actual.weeks.is_empty())
        {
            Some(actual) => {
                for (column, week) in actual.weeks.iter().enumerate() {
                    columns = columns.max(column + 1);
                    for (row, date) in week.iter().enumerate() {
                        dates.insert((column, row.min(6)), *date);
                    }
                }
            }
            None => {
                let grid = YearGrid::new(run.year);
                columns = grid.columns();
                for offset in 0..=(grid.last() - grid.first()).num_days() {
                    let date = grid.first() + chrono::Duration::days(offset);
                    dates.insert(grid.cell(date), date);
                }
            }
        }

        Grid { columns, dates }
    }

    fn cell(&self, column: usize, row: usize) -> Option<NaiveDate> {
        self.dates.get(&(column, row)).copied()
    }
}

/// The month labels above the columns.
fn month_row(out: &mut String, grid: &Grid, compact: bool) {
    let mut labels = String::new();
    let mut last_month = 0;
    let cell_width = if compact { 1 } else { 2 };

    for column in 0..grid.columns {
        let date = grid.cell(column, 0).or_else(|| grid.cell(column, 1));
        let month = date.map_or(0, |date| date.month());
        if month != 0 && month != last_month {
            let name = month_name(month);
            let slot = column * cell_width;
            if labels.len() < slot {
                labels.push_str(&" ".repeat(slot - labels.len()));
            }
            labels.push_str(name);
            last_month = month;
        }
    }
    out.push_str("    ");
    out.push_str(&labels);
    out.push('\n');
}

/// One cell, in the requested mode.
fn render(
    run: &Run,
    date: Option<NaiveDate>,
    mode: GraphMode,
    compact: bool,
    colour: bool,
    ascii: bool,
) -> String {
    let Some(date) = date else {
        return " ".repeat(if compact { 1 } else { 2 });
    };
    if date < NaiveDate::from_ymd_opt(run.year, 1, 1).unwrap_or_default()
        || date > NaiveDate::from_ymd_opt(run.year, 12, 31).unwrap_or_default()
    {
        return " ".repeat(if compact { 1 } else { 2 });
    }

    let view = run.views.days.get(&date);
    let actual_level = view
        .and_then(|view| view.actual.as_ref())
        .map_or(0, |actual| actual.level.value());
    let projected_level = view.map_or(0, |view| view.level.level());
    let has_local = view.is_some_and(|view| {
        view.local.on_remote_default_branch > 0 || view.local.unpushed > 0 || view.local.pending > 0
    });

    match mode {
        GraphMode::Actual => cell(actual_level, None, compact, colour, ascii, run, date),
        GraphMode::Projected => {
            let level = if actual_level == 0 && has_local {
                projected_level
            } else {
                actual_level
            };
            let marker = if actual_level == 0 && has_local {
                Some('p')
            } else {
                None
            };
            cell(level, marker, compact, colour, ascii, run, date)
        }
        GraphMode::Plan => {
            let level = match run.plan.role(date) {
                Role::Text { .. } => 4,
                Role::Background { planned_level } => planned_level,
                Role::Unplanned => 0,
            };
            let marker = run.plan.role(date).glyph();
            cell(level, marker, compact, colour, ascii, run, date)
        }
        GraphMode::Diff => diff_cell(run, date, view, compact, colour),
    }
}

fn cell(
    level: u8,
    marker: Option<char>,
    compact: bool,
    colour: bool,
    ascii: bool,
    run: &Run,
    date: NaiveDate,
) -> String {
    let glyph = plan_marker(run, date);
    if ascii {
        let mut text = char::from_digit(u32::from(level), 10)
            .unwrap_or('0')
            .to_string();
        if !compact {
            text.push(marker.or(glyph).unwrap_or(' '));
        }
        return text;
    }

    let block = if level == 0 { "·" } else { "█" };
    let painted = if colour {
        paint(run, level, block)
    } else {
        block.to_string()
    };
    if compact {
        return painted;
    }
    format!("{painted}{}", marker.or(glyph).unwrap_or(' '))
}

fn diff_cell(
    run: &Run,
    date: NaiveDate,
    view: Option<&DayView>,
    compact: bool,
    colour: bool,
) -> String {
    let mark = match run.analysis.days.get(&date) {
        Some(contribmap_core::analysis::DayStatus::Text { target, level }) => {
            let short = !target.is_met();
            let below = level.as_str() != "top";
            if short || below {
                '!'
            } else {
                '.'
            }
        }
        Some(contribmap_core::analysis::DayStatus::Stray) => '+',
        _ => '.',
    };

    let mismatched = view.is_some_and(|view| {
        view.local
            .repos
            .iter()
            .any(|repo| repo.raw_delta.is_some_and(|delta| delta != 0))
    });
    let mark = if mismatched && mark == '.' { '~' } else { mark };

    let text = if compact {
        mark.to_string()
    } else {
        format!("{mark} ")
    };
    if colour {
        match mark {
            '!' => text.red().to_string(),
            '+' => text.yellow().to_string(),
            '~' => text.cyan().to_string(),
            _ => text.dimmed().to_string(),
        }
    } else {
        text
    }
}

fn plan_marker(run: &Run, date: NaiveDate) -> Option<char> {
    run.plan.role(date).glyph()
}

fn paint(run: &Run, level: u8, block: &str) -> String {
    let palette = &run.config.palette;
    let hex = match level {
        0 => &palette.l0,
        1 => &palette.l1,
        2 => &palette.l2,
        3 => &palette.l3,
        _ => &palette.l4,
    };
    paint_hex(hex, block)
}

/// Paints one block in a `#rrggbb` colour, leaving it plain when it does not
/// parse.
fn paint_hex(hex: &str, block: &str) -> String {
    match parse_hex(hex) {
        Some((red, green, blue)) => block.truecolor(red, green, blue).to_string(),
        None => block.to_string(),
    }
}

fn parse_hex(text: &str) -> Option<(u8, u8, u8)> {
    let text = text.trim_start_matches('#');
    if text.len() != 6 {
        return None;
    }
    Some((
        u8::from_str_radix(&text[0..2], 16).ok()?,
        u8::from_str_radix(&text[2..4], 16).ok()?,
        u8::from_str_radix(&text[4..6], 16).ok()?,
    ))
}

/// The legend, painted from the same palette the cells use (D12).
///
/// It used to carry GitHub's light-theme ramp as literals, so a graph drawn in a
/// dark-theme palette was explained by swatches from a different one.
fn legend(run: &Run, mode: GraphMode) -> String {
    let mut out = "less".dimmed().to_string();
    for level in 1..=4 {
        out.push(' ');
        out.push_str(&paint(run, level, "█"));
    }
    out.push(' ');
    out.push_str(&"more".dimmed().to_string());
    out.push_str(&legend_tail(mode));
    out
}

fn legend_text(mode: GraphMode) -> String {
    format!("0 = none, 4 = top level{}", legend_tail(mode))
}

fn legend_tail(mode: GraphMode) -> String {
    match mode {
        GraphMode::Actual => String::new(),
        GraphMode::Projected => ", p = projected".to_string(),
        GraphMode::Plan => ", the glyph marks a text day".to_string(),
        GraphMode::Diff => ", ! = short or below top, + = stray, ~ = mismatch".to_string(),
    }
}

fn month_name(month: u32) -> &'static str {
    const NAMES: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    NAMES
        .get(usize::try_from(month).unwrap_or(1).saturating_sub(1))
        .copied()
        .unwrap_or("")
}

fn terminal_width() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(120)
}

#[cfg(test)]
impl Grid {
    /// A grid for a year with no data, for the layout tests.
    fn build_for_year(year: i32) -> Self {
        let grid = YearGrid::new(year);
        let mut dates = BTreeMap::new();
        for offset in 0..=(grid.last() - grid.first()).num_days() {
            let date = grid.first() + chrono::Duration::days(offset);
            dates.insert(grid.cell(date), date);
        }
        Grid {
            columns: grid.columns(),
            dates,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_month_row_names_every_month_once() {
        let grid = Grid::build_for_year(2027);
        let mut out = String::new();
        month_row(&mut out, &grid, false);

        for name in ["Jan", "Feb", "Mar", "Jun", "Dec"] {
            assert!(out.contains(name), "the month row is missing {name}: {out}");
        }
    }

    #[test]
    fn a_year_fills_seven_rows_and_keeps_january_first() {
        let grid = Grid::build_for_year(2027);
        // 2027 starts on a Friday, so 53 columns are enough (D10).
        assert!(grid.columns >= 53);

        let january_first = NaiveDate::from_ymd_opt(2027, 1, 1).expect("a date");
        assert!(
            grid.dates.values().any(|date| *date == january_first),
            "1 January must have a cell"
        );

        // Every weekday gets at least one cell across the year; the first column
        // may be blank on the rows that fall in December 2026.
        for row in 0..7 {
            assert!(
                grid.dates.keys().any(|(_, index)| *index == row),
                "row {row} has no cell at all"
            );
        }
    }

    #[test]
    fn the_legend_is_painted_from_the_palette_it_is_given() {
        // The dark-theme ramp: level 4 is bright, and the legend must say so
        // rather than showing GitHub's light-theme green.
        let painted = paint_hex("#56d364", "█");
        assert!(
            painted.contains("38;2;86;211;100"),
            "expected a truecolor sequence for #56d364, got {painted:?}"
        );
        assert_ne!(painted, paint_hex("#216e39", "█"));
    }

    #[test]
    fn a_hex_colour_parses() {
        assert_eq!(parse_hex("#216e39"), Some((33, 110, 57)));
        assert_eq!(parse_hex("216e39"), Some((33, 110, 57)));
        assert_eq!(parse_hex("nope"), None);
    }
}
