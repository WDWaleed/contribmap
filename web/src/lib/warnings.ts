/**
 * The warnings list, in the order a reader should meet it.
 *
 * The report already sorts nothing: it emits warnings as it finds them, which
 * means an `info` about a future day can arrive above a `critical` about a day
 * the plan has lost. That order is fine for a file and wrong for a page, so the
 * sort lives here rather than in the component.
 *
 * The titles are a second vocabulary on purpose. `text_level_lost` is the id the
 * report and `check` use, and it is the right thing to grep for; it is not the
 * right thing to read. The mapping is exhaustive over D13a's list, and an id
 * this build has never heard of falls back to its own words rather than
 * disappearing — a new warning must still be visible before anyone names it.
 */

import type { WarningReport } from '../api/types'

/** The order the severities are shown in. */
const SEVERITY_RANK: Record<WarningReport['severity'], number> = {
    critical: 0,
    warning: 1,
    info: 2,
}

/** What each warning id means, in the reader's words (D13a). */
const TITLE: Record<string, string> = {
    text_missing: 'A text day is short',
    text_level_lost: 'A text day lost the top level',
    text_short_projected: 'A text day will fall short',
    text_level_at_risk: 'A text day is at risk of losing the top level',
    above_target: 'A day is above the target',
    stray: 'Activity on a day the plan does not use',
    contrast: 'A non-text day is dark enough to read as text',
    plan_background_mismatch: 'A background day is at the wrong level',
    future_unreflected: 'Future commits GitHub has not counted',
    mismatch_past: 'A past day has more local commits than GitHub counted',
    not_cloned: 'Repositories without a local clone',
    ignored_email: 'Commits ignored by e-mail',
    stale_data: 'GitHub figures are stale',
    actual_unavailable: 'No GitHub figures',
    projection_unreliable: 'The projection model is not trustworthy yet',
    projection_extrapolated: 'The projection is outside what it was calibrated on',
    insufficient_data: 'Too few active days to calibrate',
    breakdown_incomplete: 'The API breakdown is incomplete',
    scan_incomplete: 'A local scan is incomplete',
    eligibility_uncertain: 'Some commits may not count',
    token_scope: 'The token may not cover everything',
}

/** The reader's name for a warning id, or the id itself. */
export function warningTitle(id: string): string {
    return TITLE[id] ?? id.replaceAll('_', ' ')
}

/** Warnings, critical first, then by date, then by id. */
export function sortedWarnings(warnings: WarningReport[]): WarningReport[] {
    return [...warnings].sort((one, two) => {
        const bySeverity = SEVERITY_RANK[one.severity] - SEVERITY_RANK[two.severity]
        if (bySeverity !== 0) {
            return bySeverity
        }
        const byDate = (one.date ?? '').localeCompare(two.date ?? '')
        if (byDate !== 0) {
            return byDate
        }
        return one.id.localeCompare(two.id)
    })
}

/** How many of each severity, for the heading. */
export function severityCounts(warnings: WarningReport[]): {
    critical: number
    warning: number
    info: number
} {
    const counts = { critical: 0, warning: 0, info: 0 }
    for (const warning of warnings) {
        counts[warning.severity] += 1
    }
    return counts
}
