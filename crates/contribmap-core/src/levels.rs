//! Level models (D11).
//!
//! GitHub's levels are quartiles of *days*, not fractions of a target, so the
//! default model ranks a day's count against the population of active days. The
//! legacy `QuartersOfMax` is kept because `calibrate` compares against it.
//!
//! A projected level is an estimate and is always labelled as one (§0 rule 11).
//! Actual days never pass through a model at all: their level is GitHub's own,
//! copied verbatim, which is why there is no "GitHub reported" model here — that
//! is [`crate::model::LevelValue::Github`]'s job.

use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::calendar::ActualCalendar;

/// Which days a model ranks against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    /// Every date of the calendar year.
    CalendarYear,
    /// The 365 days ending with the window's last date.
    Trailing365,
}

/// How a day equal to a cut-off is treated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ties {
    /// A day equal to a cut-off stays at the lower level.
    Lower,
    /// A day equal to a cut-off rises to the level above.
    Upper,
}

/// How a percentile is turned into a cut-off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutMethod {
    /// The value of the nearest rank above the percentile.
    NearestRank,
    /// Interpolated between the two neighbouring values.
    Linear,
}

/// Whether extreme days are trimmed before the cut-offs are computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutlierTrim {
    /// Every active day counts.
    None,
    /// Days beyond 1.5 times the interquartile range are left out.
    InterquartileRange,
}

/// The population a model ranks a day against.
///
/// Exactly one entry per calendar date of the window (D11): a future day the
/// calendar lists as zero and that has no projection stays one entry at zero, and
/// a day never appears twice.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LevelContext {
    counts: BTreeMap<NaiveDate, u32>,
}

impl LevelContext {
    /// Builds a context from per-date counts.
    #[must_use]
    pub fn new(counts: BTreeMap<NaiveDate, u32>) -> Self {
        LevelContext { counts }
    }

    /// Builds a context from a calendar's actual counts.
    #[must_use]
    pub fn from_calendar(calendar: &ActualCalendar) -> Self {
        LevelContext {
            counts: calendar
                .days
                .iter()
                .map(|(date, day)| (*date, day.count))
                .collect(),
        }
    }

    /// How many dates the population has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.counts.len()
    }

    /// Whether the population is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }

    /// The counts of the days that have any activity, sorted ascending.
    ///
    /// Zero days are left out: they never affect an active-day model.
    #[must_use]
    pub fn active(&self, window: Window) -> Vec<u32> {
        let mut counts: Vec<u32> = match window {
            Window::CalendarYear => self.counts.values().copied().collect(),
            Window::Trailing365 => {
                let Some(last) = self.counts.keys().next_back().copied() else {
                    return Vec::new();
                };
                let first = last - chrono::Duration::days(364);
                self.counts
                    .range(first..=last)
                    .map(|(_, count)| *count)
                    .collect()
            }
        };
        counts.retain(|count| *count > 0);
        counts.sort_unstable();
        counts
    }

    /// The largest count in the population.
    #[must_use]
    pub fn observed_max(&self) -> u32 {
        self.counts.values().copied().max().unwrap_or(0)
    }
}

/// A model, ready to answer for a count.
#[derive(Debug, Clone, PartialEq)]
pub enum Prepared {
    /// Cut-offs over the population's active days.
    Cutoffs {
        /// The three cut-offs, ascending.
        cutoffs: [f64; 3],
        /// How a day equal to one is treated.
        ties: Ties,
    },
    /// Fractions of an effective maximum.
    OfMax {
        /// `max(target, observed max)`.
        max_eff: u32,
    },
}

impl Prepared {
    /// The level for a count, 0–4.
    #[must_use]
    pub fn level(&self, count: u32) -> u8 {
        if count == 0 {
            return 0;
        }
        match self {
            Prepared::Cutoffs { cutoffs, ties } => {
                let value = f64::from(count);
                let above = match ties {
                    Ties::Lower => cutoffs.iter().filter(|cut| **cut < value).count(),
                    Ties::Upper => cutoffs.iter().filter(|cut| **cut <= value).count(),
                };
                u8::try_from(1 + above).unwrap_or(4).min(4)
            }
            Prepared::OfMax { max_eff } => {
                if *max_eff == 0 {
                    return 1;
                }
                let scaled = (4 * count).div_ceil(*max_eff);
                u8::try_from(scaled).unwrap_or(4).clamp(1, 4)
            }
        }
    }
}

/// A model that turns a count into a level.
pub trait LevelModel {
    /// The model's name, with its parameters, for every label that shows it.
    fn name(&self) -> String;

    /// Prepares the model against a population.
    fn prepare(&self, context: &LevelContext) -> Prepared;
}

/// Quartiles of the population's active days. The default (D11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveDayQuartiles {
    /// Which days are ranked.
    pub window: Window,
    /// Whether extreme days are trimmed.
    pub outlier_trim: OutlierTrim,
    /// How a percentile becomes a cut-off.
    pub cut_method: CutMethod,
    /// How a day equal to a cut-off is treated.
    pub ties: Ties,
}

impl Default for ActiveDayQuartiles {
    fn default() -> Self {
        ActiveDayQuartiles {
            window: Window::CalendarYear,
            outlier_trim: OutlierTrim::None,
            cut_method: CutMethod::NearestRank,
            // Experiment 4 (2026-12-07) saw 135 days tied at 12 commits all
            // receive one level, so ties resolve consistently; the side the rule
            // picks is still measured by `calibrate`.
            ties: Ties::Lower,
        }
    }
}

impl ActiveDayQuartiles {
    /// Every combination of parameters, in a fixed order, for calibration.
    #[must_use]
    pub fn candidates() -> Vec<Self> {
        let mut candidates = Vec::new();
        for window in [Window::CalendarYear, Window::Trailing365] {
            for outlier_trim in [OutlierTrim::None, OutlierTrim::InterquartileRange] {
                for cut_method in [CutMethod::NearestRank, CutMethod::Linear] {
                    for ties in [Ties::Lower, Ties::Upper] {
                        candidates.push(ActiveDayQuartiles {
                            window,
                            outlier_trim,
                            cut_method,
                            ties,
                        });
                    }
                }
            }
        }
        candidates
    }
}

impl ActiveDayQuartiles {
    /// The four variants that differ only in how a tie and a percentile are
    /// resolved, for deciding whether a projected level is ambiguous.
    #[must_use]
    pub fn variants(&self) -> Vec<Self> {
        let mut variants = Vec::with_capacity(4);
        for cut_method in [CutMethod::NearestRank, CutMethod::Linear] {
            for ties in [Ties::Lower, Ties::Upper] {
                variants.push(ActiveDayQuartiles {
                    cut_method,
                    ties,
                    ..*self
                });
            }
        }
        variants
    }
}

impl LevelModel for ActiveDayQuartiles {
    fn name(&self) -> String {
        format!(
            "active_day_quartiles({}, {}, {}, {})",
            match self.window {
                Window::CalendarYear => "year",
                Window::Trailing365 => "trailing365",
            },
            match self.outlier_trim {
                OutlierTrim::None => "no_trim",
                OutlierTrim::InterquartileRange => "iqr_trim",
            },
            match self.cut_method {
                CutMethod::NearestRank => "nearest_rank",
                CutMethod::Linear => "linear",
            },
            match self.ties {
                Ties::Lower => "ties_lower",
                Ties::Upper => "ties_upper",
            }
        )
    }

    fn prepare(&self, context: &LevelContext) -> Prepared {
        let active = trim(context.active(self.window), self.outlier_trim);
        Prepared::Cutoffs {
            cutoffs: cutoffs(&active, self.cut_method),
            ties: self.ties,
        }
    }
}

/// Fractions of an effective maximum. Legacy, low confidence (D11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuartersOfMax {
    /// The contributions wanted on a text day.
    pub target: u32,
}

impl LevelModel for QuartersOfMax {
    fn name(&self) -> String {
        format!("quarters_of_max(target={})", self.target)
    }

    fn prepare(&self, context: &LevelContext) -> Prepared {
        Prepared::OfMax {
            max_eff: self.target.max(context.observed_max()),
        }
    }
}

fn trim(active: Vec<u32>, outlier_trim: OutlierTrim) -> Vec<u32> {
    if outlier_trim == OutlierTrim::None || active.len() < 4 {
        return active;
    }

    let q1 = percentile(&active, 0.25, CutMethod::NearestRank);
    let q3 = percentile(&active, 0.75, CutMethod::NearestRank);
    let spread = q3 - q1;
    let low = q1 - 1.5 * spread;
    let high = q3 + 1.5 * spread;

    active
        .into_iter()
        .filter(|count| {
            let value = f64::from(*count);
            value >= low && value <= high
        })
        .collect()
}

fn cutoffs(active: &[u32], cut_method: CutMethod) -> [f64; 3] {
    if active.is_empty() {
        // No activity to rank against: everything above zero is the top level,
        // which is the least surprising answer and is flagged as unreliable by
        // `calibrate` anyway.
        return [0.0, 0.0, 0.0];
    }
    [
        percentile(active, 0.25, cut_method),
        percentile(active, 0.5, cut_method),
        percentile(active, 0.75, cut_method),
    ]
}

fn percentile(active: &[u32], fraction: f64, cut_method: CutMethod) -> f64 {
    debug_assert!(!active.is_empty());
    let last = active.len() - 1;

    match cut_method {
        CutMethod::NearestRank => {
            let rank = (fraction * active.len() as f64).ceil().max(1.0) as usize;
            f64::from(active[rank.min(active.len()) - 1])
        }
        CutMethod::Linear => {
            let position = fraction * last as f64;
            let lower = position.floor() as usize;
            let upper = position.ceil() as usize;
            if lower == upper {
                f64::from(active[lower])
            } else {
                let weight = position - lower as f64;
                f64::from(active[lower])
                    + (f64::from(active[upper]) - f64::from(active[lower])) * weight
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use proptest::prelude::*;

    fn context(counts: &[u32]) -> LevelContext {
        let start = NaiveDate::from_ymd_opt(2027, 1, 1).expect("a date");
        LevelContext::new(
            counts
                .iter()
                .enumerate()
                .map(|(index, count)| (start + chrono::Duration::days(index as i64), *count))
                .collect(),
        )
    }

    #[test]
    fn zero_is_always_the_lowest_level() {
        let model = ActiveDayQuartiles::default();
        let prepared = model.prepare(&context(&[1, 2, 3]));

        assert_eq!(prepared.level(0), 0);
    }

    #[test]
    fn quartiles_of_a_hand_computed_population() {
        // Active days: 1 2 3 4 5 6 7 8 → nearest-rank cut-offs at 2, 4, 6.
        let model = ActiveDayQuartiles {
            ties: Ties::Upper,
            ..ActiveDayQuartiles::default()
        };
        let prepared = model.prepare(&context(&[1, 2, 3, 4, 5, 6, 7, 8]));

        assert_eq!(prepared.level(1), 1);
        assert_eq!(prepared.level(2), 2, "a tie rises with ties_upper");
        assert_eq!(prepared.level(4), 3);
        assert_eq!(prepared.level(6), 4);
        assert_eq!(prepared.level(8), 4);
    }

    #[test]
    fn the_lower_tie_rule_keeps_a_tied_day_down() {
        let model = ActiveDayQuartiles {
            ties: Ties::Lower,
            ..ActiveDayQuartiles::default()
        };
        let prepared = model.prepare(&context(&[1, 2, 3, 4, 5, 6, 7, 8]));

        assert_eq!(prepared.level(2), 1, "2 is a cut-off, and stays below it");
        assert_eq!(prepared.level(3), 2);
        assert_eq!(prepared.level(4), 2);
        assert_eq!(prepared.level(5), 3);
    }

    #[test]
    fn the_linear_cut_method_interpolates() {
        let model = ActiveDayQuartiles {
            cut_method: CutMethod::Linear,
            ties: Ties::Upper,
            ..ActiveDayQuartiles::default()
        };
        // 1 2 3 4 5 → positions 0..4, so 25 % = 2.0, 50 % = 3.0, 75 % = 4.0.
        let prepared = model.prepare(&context(&[1, 2, 3, 4, 5]));

        assert_eq!(prepared.level(1), 1);
        assert_eq!(prepared.level(2), 2);
        assert_eq!(prepared.level(3), 3);
        assert_eq!(prepared.level(4), 4);
    }

    #[test]
    fn trimming_leaves_out_the_outlier() {
        // 1 2 3 4 5 6 100: q1 = 2, q3 = 6, so the fence is 6 + 1.5·4 = 12.
        let model = ActiveDayQuartiles {
            outlier_trim: OutlierTrim::InterquartileRange,
            ties: Ties::Upper,
            ..ActiveDayQuartiles::default()
        };
        let prepared = model.prepare(&context(&[1, 2, 3, 4, 5, 6, 100]));

        // The fence is 6 + 1.5·(6 − 2) = 12, so 100 is out and the cut-offs come
        // from 1..=6: nearest-rank 25/50/75 % are the 2nd, 3rd and 5th values.
        assert_eq!(
            prepared,
            Prepared::Cutoffs {
                cutoffs: [2.0, 3.0, 5.0],
                ties: Ties::Upper
            },
            "100 was trimmed, so the cut-offs come from 1..=6"
        );
    }

    #[test]
    fn the_legacy_tables_match_appendix_a_three() {
        let at_target = |target: u32| {
            let model = QuartersOfMax { target };
            let prepared = model.prepare(&context(&[target]));
            (0..=20).map(|n| prepared.level(n)).collect::<Vec<_>>()
        };

        assert_eq!(
            at_target(12),
            vec![0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4]
        );
        assert_eq!(
            at_target(7),
            vec![0, 1, 2, 2, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4]
        );
    }

    #[test]
    fn a_busier_day_raises_every_boundary() {
        let model = QuartersOfMax { target: 12 };
        let quiet = model.prepare(&context(&[12]));
        let busy = model.prepare(&context(&[12, 24]));

        assert_eq!(quiet.level(12), 4);
        assert_eq!(busy.level(12), 2, "max_eff is 24 now");
        assert_eq!(busy.level(24), 4);
    }

    #[test]
    fn a_population_has_one_entry_per_date() {
        let calendar_days = 365;
        let counts: Vec<u32> = (0..calendar_days)
            .map(|index| u32::try_from(index % 5).unwrap_or(0))
            .collect();
        let context = context(&counts);

        assert_eq!(context.len(), calendar_days);
        assert_eq!(context.observed_max(), 4);
    }

    #[test]
    fn a_year_of_days_tied_at_the_maximum_resolves_consistently() {
        // The plan's degenerate population: 135 days at 12, everything else zero.
        let mut counts = vec![0_u32; 365];
        for count in counts.iter_mut().take(135) {
            *count = 12;
        }

        for ties in [Ties::Lower, Ties::Upper] {
            let model = ActiveDayQuartiles {
                ties,
                ..ActiveDayQuartiles::default()
            };
            let prepared = model.prepare(&context(&counts));
            let active: Vec<u8> = counts
                .iter()
                .filter(|count| **count > 0)
                .map(|count| prepared.level(*count))
                .collect();

            assert!(
                active.iter().all(|level| *level == active[0]),
                "{ties:?} gave more than one level: {active:?}"
            );
        }
    }

    #[test]
    fn a_day_above_the_target_changes_the_others() {
        // Adding one very busy day moves the cut-offs, which is the population
        // effect D11 warns about.
        let quiet: Vec<u32> = vec![1, 2, 3, 4, 5, 6, 7, 8, 0, 0];
        let mut busy = quiet.clone();
        busy[0] = 40;

        let model = ActiveDayQuartiles {
            ties: Ties::Upper,
            ..ActiveDayQuartiles::default()
        };
        let before = model.prepare(&context(&quiet)).level(6);
        let after = model.prepare(&context(&busy)).level(6);

        assert_ne!(before, after);
    }

    proptest! {
        #[test]
        fn a_bigger_count_never_gets_a_lower_level(
            counts in prop::collection::vec(0_u32..40, 1..40),
            first in 0_u32..40,
            second in 0_u32..40,
        ) {
            let model = ActiveDayQuartiles::default();
            let prepared = model.prepare(&context(&counts));
            let (low, high) = if first <= second { (first, second) } else { (second, first) };

            prop_assert!(prepared.level(low) <= prepared.level(high));
        }

        #[test]
        fn the_legacy_model_is_monotonic(counts in prop::collection::vec(0_u32..40, 1..20), target in 1_u32..20) {
            let model = QuartersOfMax { target };
            let prepared = model.prepare(&context(&counts));

            for n in 0..40 {
                prop_assert!(prepared.level(n) <= prepared.level(n + 1));
            }
        }
    }
}
