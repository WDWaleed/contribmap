/**
 * Everything the report says it could not see.
 *
 * Kept out of the component that renders it for two reasons: the count in the
 * collapsed notice must be the whole truth (a scan error that only appeared in a
 * corner of the page would be worse than not showing it at all), and collecting
 * it is data logic, not presentation.
 */

import type { Health, YearReport } from '../api/types'

/** One reason the data is not everything it could be. */
export interface Note {
    id: string
    text: string
}

/** Collects every gap the report admits to, in the order they matter. */
export function notesOf(report: YearReport, health: Health): Note[] {
    const notes: Note[] = []
    if (health.startup_error !== null) {
        notes.push({ id: 'startup', text: health.startup_error })
    }
    if (report.actual_fetched_at === undefined) {
        notes.push({
            id: 'actual',
            text: 'No GitHub figures: this run has no calendar, so every count below is local or projected.',
        })
    }
    for (const error of report.scan_errors) {
        notes.push({ id: `walk:${error}`, text: `A directory could not be read: ${error}` })
    }
    for (const error of report.local_scan.walk_errors) {
        notes.push({ id: `scan:${error}`, text: `The scan reported: ${error}` })
    }
    for (const repo of report.local_scan.repos) {
        for (const error of repo.errors) {
            notes.push({ id: `repo:${repo.repo}:${error}`, text: `${repo.repo}: ${error}` })
        }
    }
    for (const window of report.breakdown.windows) {
        if (window.completeness !== 'complete') {
            notes.push({
                id: `breakdown:${window.from}`,
                text: `The API breakdown for ${window.from}–${window.to} is ${window.completeness}: ${window.audit.reason}`,
            })
        }
    }
    return notes
}
