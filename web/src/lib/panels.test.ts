/**
 * The readings behind the panels.
 *
 * These are the only places the page turns a report into a number the report did
 * not carry, so they are tested on their own: a count of top-level days that
 * quietly included projected ones would disagree with `contribmap status` on the
 * same data, and nobody would notice until the two were read side by side.
 */

import { describe, expect, it } from 'vitest'

import type { DayReport, RepoContribution, YearReport } from '../api/types'
import {
    atTopLevel,
    breakdownState,
    distribution,
    distributionTotal,
    ignoredEmail,
    scanState,
    textDay,
} from './panels'

/** A day, with only the fields these functions read. */
function day(date: string, role: DayReport['role'], level?: string): DayReport {
    return {
        date,
        role,
        ...(level === undefined
            ? {}
            : { actual: { count: 12, level, color: '#2ea043', provenance: 'github' } }),
        local: {
            on_remote_default_branch: 0,
            unpushed: 0,
            pending: 0,
            uncertain: 0,
            future: 0,
            complete: true,
            provenance: 'local',
        },
        projected: {
            count: 12,
            level: 4,
            provenance: 'projection',
            uncertain: 0,
            incomplete: false,
            commits_only: false,
        },
        level_status: 'top',
        warnings: [],
    } as DayReport
}

function repo(name: string, commits: number, share: number): RepoContribution {
    return {
        repo: name,
        commit_contributions: { value: commits, provenance: 'github' },
        share: { value: share, provenance: 'derived' },
        api: { value: commits, provenance: 'github' },
        local: { value: 0, provenance: 'local' },
    }
}

/** A report carrying only what the panels read. */
function report(parts: Partial<YearReport>): YearReport {
    return {
        days: [],
        repos_on_text_days: [],
        ignored: { email: [] },
        not_cloned: [],
        local_scan: { complete: true, repos: [], walk_errors: [] },
        breakdown: { windows: [] },
        ...parts,
    } as unknown as YearReport
}

describe('days at the top level', () => {
    it('counts a text day GitHub placed at the top level', () => {
        const data = report({
            days: [day('2027-01-03', 'text', 'FOURTH_QUARTILE')],
        })
        expect(atTopLevel(data)).toBe(1)
    })

    it('does not count a projected top level', () => {
        // A day with no GitHub figures is below the top level however good the
        // projection looks: the target is what earns the level, and GitHub has
        // not said so yet. The command line counts the same way.
        const data = report({ days: [day('2027-01-03', 'text')] })
        expect(atTopLevel(data)).toBe(0)
    })

    it('does not count a non-text day', () => {
        const data = report({ days: [day('2027-01-04', 'unplanned', 'FOURTH_QUARTILE')] })
        expect(atTopLevel(data)).toBe(0)
    })

    it('counts a text day below the top level as not at it', () => {
        const data = report({ days: [day('2027-01-03', 'text', 'SECOND_QUARTILE')] })
        expect(atTopLevel(data)).toBe(0)
    })
})

describe('the local scan', () => {
    it('is complete when every clone was read and the report says so', () => {
        const data = report({
            local_scan: {
                complete: true,
                repos: [{ repo: 'alpha', completeness: 'complete', errors: [] }],
                walk_errors: [],
            },
        })
        expect(scanState(data)).toEqual({ complete: true, problems: [] })
    })

    it('is incomplete when the report says so, even with no named problem', () => {
        // `complete` is the report's verdict and can be false for a reason a
        // client cannot see, such as a walk that stopped early.
        const data = report({ local_scan: { complete: false, repos: [], walk_errors: [] } })
        expect(scanState(data).complete).toBe(false)
    })

    it('lists a shallow clone as a problem', () => {
        const data = report({
            local_scan: {
                complete: true,
                repos: [{ repo: 'beta', completeness: 'shallow', errors: [] }],
                walk_errors: [],
            },
        })
        const state = scanState(data)
        expect(state.complete).toBe(false)
        expect(state.problems).toEqual([{ repo: 'beta', completeness: 'shallow', errors: [] }])
    })

    it('lists a repository with errors even when it claims to be complete', () => {
        const data = report({
            local_scan: {
                complete: true,
                repos: [
                    { repo: 'gamma', completeness: 'complete', errors: ['git log timed out'] },
                ],
                walk_errors: [],
            },
        })
        expect(scanState(data).problems[0]?.errors).toEqual(['git log timed out'])
    })
})

describe('the API breakdown', () => {
    it('is complete when every window was', () => {
        const data = report({
            breakdown: {
                windows: [
                    {
                        from: '2027-01-01',
                        to: '2027-12-31',
                        completeness: 'complete',
                        audit: {
                            enumerated_commits: 4,
                            enumerated_repos: 1,
                            limits_hit: [],
                            reason: 'every contribution was enumerated',
                        },
                    },
                ],
            },
        })
        expect(breakdownState(data).complete).toBe(true)
    })

    it('carries the state and the reason of a window that was not', () => {
        const data = report({
            breakdown: {
                windows: [
                    {
                        from: '2027-01-01',
                        to: '2027-12-31',
                        completeness: 'truncated',
                        audit: {
                            enumerated_commits: 4,
                            enumerated_repos: 1,
                            limits_hit: ['maxRepositories'],
                            reason: 'the repository limit was reached',
                        },
                    },
                ],
            },
        })
        expect(breakdownState(data)).toEqual({
            complete: false,
            windows: [
                {
                    from: '2027-01-01',
                    to: '2027-12-31',
                    completeness: 'truncated',
                    reason: 'the repository limit was reached',
                },
            ],
        })
    })

    it('is complete when there is no window to be incomplete', () => {
        expect(breakdownState(report({})).complete).toBe(true)
    })
})

describe('the distribution', () => {
    it('puts the biggest first and formats the share', () => {
        const data = report({
            repos_on_text_days: [repo('small', 1, 0.25), repo('big', 3, 0.75)],
        })
        const rows = distribution(data)
        expect(rows.map((row) => row.repo)).toEqual(['big', 'small'])
        expect(rows[0]?.percent).toBe('75.0%')
        expect(rows[1]?.percent).toBe('25.0%')
    })

    it('uses the share as the bar width, so the bars add up to the whole', () => {
        const data = report({
            repos_on_text_days: [repo('one', 1, 0.4), repo('two', 1, 0.6)],
        })
        const widths = distribution(data).map((row) => row.width)
        expect(widths.reduce((sum, width) => sum + width, 0)).toBeCloseTo(1, 6)
    })

    it('clamps a share the report should never emit', () => {
        const data = report({ repos_on_text_days: [repo('odd', 5, 1.4)] })
        expect(distribution(data)[0]?.width).toBe(1)
    })

    it('totals the commit contributions', () => {
        const data = report({ repos_on_text_days: [repo('one', 3, 0.5), repo('two', 2, 0.5)] })
        expect(distributionTotal(data)).toBe(5)
    })

    it('is empty for a report with none', () => {
        expect(distribution(report({}))).toEqual([])
        expect(distributionTotal(report({}))).toBe(0)
    })
})

describe('the ignored commits', () => {
    it('are listed biggest first', () => {
        const data = report({
            ignored: {
                email: [
                    { repo: 'a', count: 1 },
                    { repo: 'b', count: 8 },
                ],
            },
        })
        expect(ignoredEmail(data).map((row) => row.repo)).toEqual(['b', 'a'])
    })
})

describe('a named text day', () => {
    it('is found', () => {
        const data = report({ days: [day('2027-01-03', 'text')] })
        expect(textDay(data, '2027-01-03')?.date).toBe('2027-01-03')
    })

    it('is undefined when the report names no day', () => {
        expect(textDay(report({}), undefined)).toBeUndefined()
    })

    it('is undefined when the report names a day it does not carry', () => {
        expect(textDay(report({}), '2027-01-03')).toBeUndefined()
    })
})
