/**
 * The numbers the panels need that the report does not carry ready-made.
 *
 * Everything here is a *reading* of the report, never a new measurement: a count
 * of days at the top level is derived from GitHub's own levels, a scan state is
 * read from the scan, and a distribution row is the report's own `Stat` with the
 * bar width worked out for the page. Nothing is guessed, and nothing is
 * defaulted to zero — a missing figure stays missing.
 */

import type { RepoContribution, YearReport } from '../api/types'

/** One repository's bar. */
export interface DistributionRow {
    repo: string
    /** The report's own record, untouched. */
    record: RepoContribution
    /** The share as a percentage, to one decimal. */
    percent: string
    /** The bar's width, 0–1: the share, so the bars add up to the whole. */
    width: number
}

/** A repository the scan could not read in full. */
export interface ScanProblem {
    repo: string
    completeness: string
    errors: string[]
}

/**
 * How many text days already sit at GitHub's own top level.
 *
 * Counted from the actual layer only, which is what the command line does: a
 * day whose top level is *projected* has not reached it, and counting it here
 * would make the page disagree with `contribmap status` on the same data.
 */
export function atTopLevel(report: YearReport): number {
    return report.days.filter(
        (day) => day.role === 'text' && day.actual?.level === 'FOURTH_QUARTILE',
    ).length
}

/** Whether every clone could be read, and the ones that could not. */
export function scanState(report: YearReport): { complete: boolean; problems: ScanProblem[] } {
    const problems: ScanProblem[] = []
    for (const repo of report.local_scan.repos) {
        if (repo.completeness !== 'complete' || repo.errors.length > 0) {
            problems.push({
                repo: repo.repo,
                completeness: repo.completeness,
                errors: repo.errors,
            })
        }
    }
    return {
        // The report's own verdict, not a re-derivation: `complete` is false for
        // reasons a client cannot see, such as a walk that stopped early.
        complete: report.local_scan.complete && problems.length === 0,
        problems,
    }
}

/** Whether the API's per-repository breakdown covered the year. */
export function breakdownState(report: YearReport): {
    complete: boolean
    windows: { from: string; to: string; completeness: string; reason: string }[]
} {
    const windows = report.breakdown.windows.map((window) => ({
        from: window.from,
        to: window.to,
        completeness: window.completeness,
        reason: window.audit.reason,
    }))
    return {
        complete: windows.every((window) => window.completeness === 'complete'),
        windows,
    }
}

/** The bars, biggest first, with their widths. */
export function distribution(report: YearReport): DistributionRow[] {
    return report.repos_on_text_days
        .map((record) => ({
            repo: record.repo,
            record,
            percent: `${(record.share.value * 100).toFixed(1)}%`,
            // A share is already a fraction of the whole, so the bars are
            // proportional to each other and to the total, with no rescaling.
            width: Math.max(0, Math.min(1, record.share.value)),
        }))
        .sort(
            (one, two) =>
                two.record.commit_contributions.value - one.record.commit_contributions.value,
        )
}

/** The total the shares are shares of. */
export function distributionTotal(report: YearReport): number {
    return report.repos_on_text_days.reduce(
        (sum, record) => sum + record.commit_contributions.value,
        0,
    )
}

/** Commits dropped because their address is not in `local.emails` (D6). */
export function ignoredEmail(report: YearReport): { repo: string; count: number }[] {
    return [...report.ignored.email].sort((one, two) => two.count - one.count)
}

/** A text day the report names, or `undefined` when it names none. */
export function textDay(report: YearReport, date: string | undefined) {
    if (date === undefined) {
        return undefined
    }
    return report.days.find((day) => day.date === date)
}
