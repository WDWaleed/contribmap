//! Measuring how well a model reproduces GitHub's displayed levels (D11).
//!
//! Calibration answers one question: *on days that have already happened, how
//! often would this model have drawn the level GitHub drew?* It does not
//! validate GitHub's algorithm, and a high score is not a promise about the
//! future — the plan says so, and the report must too.
//!
//! The order matters more than the arithmetic:
//!
//! 1. the chronological split is fixed **before any selection**;
//! 2. a model and its parameters are chosen on the training days only;
//! 3. that choice is scored on the holdout days — the *holdout fit*;
//! 4. the choice is repeated on all active days, and that is the model used for
//!    projections, with an in-sample *historical fit*.
//!
//! Cut-offs come from counts alone, never from GitHub's level labels, so using
//! the whole window's counts is not leakage.

use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::calendar::{ActualCalendar, GhLevel};
use crate::levels::{ActiveDayQuartiles, LevelContext, LevelModel, QuartersOfMax};

/// The fewest active days calibration will draw a conclusion from.
pub const MINIMUM_DAYS: usize = 20;

/// The fewest active days a holdout split needs.
pub const MINIMUM_HOLDOUT_DAYS: usize = 40;

/// The share of active days used for training.
const TRAINING_SHARE: f64 = 0.7;

/// A model with its parameters, in a form that can be stored and compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChosenModel {
    /// Quartiles of the population's active days.
    ActiveDayQuartiles(ActiveDayQuartiles),
    /// Fractions of an effective maximum.
    QuartersOfMax(QuartersOfMax),
}

impl LevelModel for ChosenModel {
    fn name(&self) -> String {
        match self {
            ChosenModel::ActiveDayQuartiles(model) => model.name(),
            ChosenModel::QuartersOfMax(model) => model.name(),
        }
    }

    fn prepare(&self, context: &LevelContext) -> crate::levels::Prepared {
        match self {
            ChosenModel::ActiveDayQuartiles(model) => model.prepare(context),
            ChosenModel::QuartersOfMax(model) => model.prepare(context),
        }
    }
}

/// One model's fit.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelFit {
    /// The model, with its parameters.
    pub name: String,
    /// The share of days it reproduced exactly, 0–1.
    pub fit: f64,
    /// How many days it was scored on.
    pub days: usize,
}

/// One cell of the confusion table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfusionRow {
    /// What GitHub displayed.
    pub github: u8,
    /// What the model said.
    pub model: u8,
    /// How many days landed here.
    pub days: usize,
}

/// What calibration could establish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Both fits were measured.
    Ok,
    /// Too few active days to hold anything back.
    HoldoutUnavailable,
    /// Too few active days to say anything at all.
    InsufficientData,
}

impl Status {
    /// The status as it appears in a report.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::HoldoutUnavailable => "holdout_unavailable",
            Status::InsufficientData => "insufficient_data",
        }
    }
}

/// The result of calibration.
#[derive(Debug, Clone)]
pub struct Calibration {
    /// The model a projection should use.
    pub model: ChosenModel,
    /// Its name, for every label that shows it.
    pub model_name: String,
    /// The in-sample fit over all active days.
    pub historical_fit: Option<f64>,
    /// The fit of the *selection procedure* on days it never saw.
    pub holdout_fit: Option<f64>,
    /// Active days the historical fit was measured on.
    pub n_historical: usize,
    /// Active days used to choose the model.
    pub n_train: usize,
    /// Active days held back.
    pub n_holdout: usize,
    /// Every candidate's training fit, best first.
    pub candidates: Vec<ModelFit>,
    /// Where the chosen model and GitHub agreed, and where they did not.
    pub confusion: Vec<ConfusionRow>,
    /// How many active days were evaluated.
    pub days_evaluated: usize,
    /// The highest count among the calibration's active days.
    pub max_count: u32,
    /// What could be established.
    pub status: Status,
}

impl Calibration {
    /// A calibration that could not be made, with the model a projection should
    /// fall back to.
    #[must_use]
    pub fn unavailable(active_days: usize, status: Status) -> Self {
        let model = ChosenModel::ActiveDayQuartiles(ActiveDayQuartiles::default());
        Calibration {
            model,
            model_name: model.name(),
            historical_fit: None,
            holdout_fit: None,
            n_historical: active_days,
            n_train: 0,
            n_holdout: 0,
            candidates: Vec::new(),
            confusion: Vec::new(),
            days_evaluated: active_days,
            max_count: 0,
            status,
        }
    }

    /// The share of active days the chosen model reproduces, when measured.
    #[must_use]
    pub fn fit_summary(&self) -> String {
        match (self.historical_fit, self.holdout_fit) {
            (Some(historical), Some(holdout)) => format!(
                "historical {:.1} % ({} days), holdout {:.1} % ({} days)",
                historical * 100.0,
                self.n_historical,
                holdout * 100.0,
                self.n_holdout
            ),
            (Some(historical), None) => format!(
                "historical {:.1} % ({} days); no holdout, too few active days",
                historical * 100.0,
                self.n_historical
            ),
            _ => format!("not measured: {}", self.status.as_str()),
        }
    }
}

/// One day calibration scores.
#[derive(Debug, Clone, Copy)]
struct Day {
    count: u32,
    github: u8,
}

/// Calibrates against a calendar's own levels.
///
/// `today` decides which days have already happened: a future day has a level of
/// `NONE` and would drag any fit towards zero if it were counted.
#[must_use]
pub fn calibrate(calendar: &ActualCalendar, target: u32, today: NaiveDate) -> Calibration {
    let context = LevelContext::from_calendar(calendar);
    let days: Vec<Day> = calendar
        .days
        .values()
        .filter(|day| day.date <= today && day.count > 0)
        .map(|day| Day {
            count: day.count,
            github: day.level.value(),
        })
        .collect();

    if days.len() < MINIMUM_DAYS {
        return Calibration::unavailable(days.len(), Status::InsufficientData);
    }

    // 1. The split is fixed before anything is chosen.
    let train_end = split_point(days.len());
    let (train, holdout) = days.split_at(train_end);

    // 2. Model and parameters chosen on the training days only.
    let candidates = candidates(target);
    let mut fits: Vec<ModelFit> = candidates
        .iter()
        .map(|candidate| fit(candidate, &context, train))
        .collect();
    // Best fit first; ties keep the candidate order, which is fixed.
    fits.sort_by(|left, right| {
        right
            .fit
            .partial_cmp(&left.fit)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let chosen_for_holdout = candidates[best_index(&candidates, &context, train)];

    // 3. That choice, scored on the days it never saw. D11 fixes the threshold
    //    in active days, not in a share of them: below 40 there is no holdout.
    let holdout_available = days.len() >= MINIMUM_HOLDOUT_DAYS;
    let holdout_fit = holdout_available.then(|| fit(&chosen_for_holdout, &context, holdout));

    // 4. The choice repeated on every active day: the model projections use.
    let chosen = candidates[best_index(&candidates, &context, &days)];
    let historical = fit(&chosen, &context, &days);

    let mut confusion: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    let prepared = chosen.prepare(&context);
    for day in &days {
        *confusion
            .entry((day.github, prepared.level(day.count)))
            .or_default() += 1;
    }

    Calibration {
        model: chosen,
        model_name: chosen.name(),
        historical_fit: Some(historical.fit),
        holdout_fit: holdout_fit.map(|fit| fit.fit),
        n_historical: days.len(),
        n_train: train.len(),
        n_holdout: holdout.len(),
        candidates: fits,
        confusion: confusion
            .into_iter()
            .map(|((github, model), days)| ConfusionRow {
                github,
                model,
                days,
            })
            .collect(),
        days_evaluated: days.len(),
        max_count: days.iter().map(|day| day.count).max().unwrap_or(0),
        status: if holdout_available {
            Status::Ok
        } else {
            Status::HoldoutUnavailable
        },
    }
}

fn candidates(target: u32) -> Vec<ChosenModel> {
    let mut candidates: Vec<ChosenModel> = ActiveDayQuartiles::candidates()
        .into_iter()
        .map(ChosenModel::ActiveDayQuartiles)
        .collect();
    candidates.push(ChosenModel::QuartersOfMax(QuartersOfMax { target }));
    candidates
}

/// Where training ends: the earliest 70 % of the days.
fn split_point(days: usize) -> usize {
    let point = (days as f64 * TRAINING_SHARE).ceil() as usize;
    point.clamp(1, days)
}

fn best_index(candidates: &[ChosenModel], context: &LevelContext, days: &[Day]) -> usize {
    let mut best = 0;
    let mut best_fit = f64::NEG_INFINITY;
    for (index, candidate) in candidates.iter().enumerate() {
        let score = fit(candidate, context, days).fit;
        if score > best_fit {
            best = index;
            best_fit = score;
        }
    }
    best
}

fn fit(model: &ChosenModel, context: &LevelContext, days: &[Day]) -> ModelFit {
    let prepared = model.prepare(context);
    let hits = days
        .iter()
        .filter(|day| prepared.level(day.count) == day.github)
        .count();
    ModelFit {
        name: model.name(),
        fit: if days.is_empty() {
            0.0
        } else {
            hits as f64 / days.len() as f64
        },
        days: days.len(),
    }
}

/// The level GitHub displays for a count, as a number.
#[must_use]
pub fn level_number(level: GhLevel) -> u8 {
    level.value()
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::github::Viewer;

    fn calendar_from(days: &[(NaiveDate, u32, GhLevel)]) -> ActualCalendar {
        let first = days
            .first()
            .map(|(date, _, _)| *date)
            .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 1).expect("a date"));
        let last = days.last().map(|(date, _, _)| *date).unwrap_or(first);

        ActualCalendar {
            viewer: Viewer {
                login: "octocat".to_string(),
                node_id: "1".to_string(),
                organizations: None,
            },
            from: first,
            to: last,
            weeks: Vec::new(),
            days: days
                .iter()
                .map(|(date, count, level)| {
                    (
                        *date,
                        crate::calendar::ContributionDay {
                            date: *date,
                            weekday: 0,
                            count: *count,
                            level: *level,
                            color: String::new(),
                        },
                    )
                })
                .collect(),
            total: days.iter().map(|(_, count, _)| count).sum(),
            fetched_at: chrono::DateTime::parse_from_rfc3339("2026-12-07T09:00:00Z")
                .expect("a timestamp")
                .to_utc(),
            stale: false,
            scopes: Vec::new(),
        }
    }

    fn levels_of(level: u8) -> GhLevel {
        match level {
            0 => GhLevel::None,
            1 => GhLevel::FirstQuartile,
            2 => GhLevel::SecondQuartile,
            3 => GhLevel::ThirdQuartile,
            _ => GhLevel::FourthQuartile,
        }
    }

    /// A year whose levels were drawn by a known model.
    fn calendar_drawn_by(model: &ChosenModel, days: usize) -> ActualCalendar {
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).expect("a date");
        let counts: Vec<u32> = (0..days)
            .map(|index| u32::try_from(index % 9).unwrap_or(0))
            .collect();
        let context = LevelContext::new(
            counts
                .iter()
                .enumerate()
                .map(|(index, count)| (start + chrono::Duration::days(index as i64), *count))
                .collect(),
        );
        let prepared = model.prepare(&context);

        calendar_from(
            &counts
                .iter()
                .enumerate()
                .map(|(index, count)| {
                    (
                        start + chrono::Duration::days(index as i64),
                        *count,
                        levels_of(prepared.level(*count)),
                    )
                })
                .collect::<Vec<_>>(),
        )
    }

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 31).expect("a date")
    }

    #[test]
    fn a_calendar_drawn_by_a_model_is_recovered() {
        let model = ChosenModel::ActiveDayQuartiles(ActiveDayQuartiles {
            ties: crate::levels::Ties::Upper,
            ..ActiveDayQuartiles::default()
        });
        let calendar = calendar_drawn_by(&model, 200);

        let calibration = calibrate(&calendar, 12, today());

        assert_eq!(calibration.status, Status::Ok);
        assert_eq!(
            calibration.historical_fit,
            Some(1.0),
            "the model that drew the levels is among the candidates: {}",
            calibration.fit_summary()
        );
    }

    #[test]
    fn too_few_active_days_measure_nothing() {
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).expect("a date");
        let days: Vec<_> = (0..10)
            .map(|index| {
                (
                    start + chrono::Duration::days(index),
                    3,
                    GhLevel::SecondQuartile,
                )
            })
            .collect();
        let calendar = calendar_from(&days);

        let calibration = calibrate(&calendar, 12, today());

        assert_eq!(calibration.status, Status::InsufficientData);
        assert_eq!(calibration.historical_fit, None);
        assert_eq!(calibration.holdout_fit, None);
        assert_eq!(calibration.days_evaluated, 10);
    }

    #[test]
    fn a_short_history_has_no_holdout() {
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).expect("a date");
        let days: Vec<_> = (0..30)
            .map(|index| {
                (
                    start + chrono::Duration::days(index),
                    u32::try_from(index % 5).unwrap_or(0) + 1,
                    GhLevel::FirstQuartile,
                )
            })
            .collect();
        let calendar = calendar_from(&days);

        let calibration = calibrate(&calendar, 12, today());

        assert_eq!(calibration.status, Status::HoldoutUnavailable);
        assert!(
            calibration.historical_fit.is_some(),
            "the in-sample fit still exists"
        );
        assert_eq!(calibration.holdout_fit, None);
        assert_eq!(calibration.n_historical, 30);
    }

    #[test]
    fn the_counts_are_reported_and_add_up() {
        let model = ChosenModel::ActiveDayQuartiles(ActiveDayQuartiles::default());
        let calendar = calendar_drawn_by(&model, 120);
        // `calendar_drawn_by` writes `index % 9`, so every ninth day is quiet and
        // is not an active day.
        let active = (0..120).filter(|index| index % 9 != 0).count();

        let calibration = calibrate(&calendar, 12, today());

        assert_eq!(
            calibration.n_train + calibration.n_holdout,
            calibration.n_historical
        );
        assert_eq!(calibration.n_historical, active);
        assert_eq!(calibration.days_evaluated, active);
        assert_eq!(
            calibration
                .confusion
                .iter()
                .map(|row| row.days)
                .sum::<usize>(),
            active,
            "every active day lands in exactly one cell"
        );
    }

    #[test]
    fn the_split_comes_before_the_selection() {
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).expect("a date");
        let days: Vec<(NaiveDate, u32, GhLevel)> = (0..120)
            .map(|index| {
                (
                    start + chrono::Duration::days(index),
                    u32::try_from(index % 7).unwrap_or(0),
                    levels_of(u8::try_from(index % 5).unwrap_or(0)),
                )
            })
            .collect();
        let calendar = calendar_from(&days);

        let first = calibrate(&calendar, 12, today());

        // Rewrite every holdout day's level: the training days are untouched, so
        // the choice made *for* the holdout evaluation cannot move.
        let mut changed = days.clone();
        let split = split_point(days.len());
        for day in changed.iter_mut().skip(split) {
            day.2 = levels_of(if day.2.value() == 4 {
                0
            } else {
                day.2.value() + 1
            });
        }
        let second = calibrate(&calendar_from(&changed), 12, today());

        let best_before = &first.candidates[0];
        let best_after = &second.candidates[0];
        assert_eq!(
            best_before.name, best_after.name,
            "the training fit must not see the holdout days"
        );
    }

    #[test]
    fn the_confusion_table_names_both_sides() {
        let model = ChosenModel::ActiveDayQuartiles(ActiveDayQuartiles::default());
        let calendar = calendar_drawn_by(&model, 100);

        let calibration = calibrate(&calendar, 12, today());

        assert!(!calibration.confusion.is_empty());
        assert!(calibration
            .confusion
            .iter()
            .all(|row| row.github <= 4 && row.model <= 4));
    }

    #[test]
    fn the_summary_says_what_was_measured() {
        let model = ChosenModel::ActiveDayQuartiles(ActiveDayQuartiles::default());
        let calendar = calendar_drawn_by(&model, 120);

        let summary = calibrate(&calendar, 12, today()).fit_summary();

        assert!(summary.contains("historical"), "{summary}");
        assert!(summary.contains("holdout"), "{summary}");
    }
}
