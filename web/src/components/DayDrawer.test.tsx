/**
 * The day drawer, against the golden day.
 *
 * The fixture is the one the Rust contract test pins, so these assertions are
 * about real output rather than a hand-built object. What is being tested is the
 * separation the whole tool rests on: GitHub's count, the clones' commits and
 * the model's estimate are three different claims, and each has its own section
 * and its own marks.
 */

import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, it, vi } from 'vitest'

import type { DayDetail, LocalCommit, ModelReport, RepoDay, YearReport } from '../api/types'
import { DayDrawer } from './DayDrawer'

const GOLDEN = resolve(process.cwd(), '..', 'crates/contribmap-core/tests/golden')

function read<T>(name: string): T {
    return JSON.parse(readFileSync(resolve(GOLDEN, name), 'utf8')) as T
}

const YEAR = read<YearReport>('year_report.json')
const DETAIL = read<DayDetail>('day_detail.json')

/** The golden day's line in the year report. */
const ENTRY = YEAR.days.find((day) => day.date === '2027-01-03')

const MODEL: ModelReport = YEAR.model

/** A drawer opened on the golden day. */
function open(overrides: Partial<Parameters<typeof DayDrawer>[0]> = {}) {
    return render(
        <DayDrawer
            date="2027-01-03"
            entry={ENTRY}
            detail={DETAIL}
            loading={false}
            error={null}
            model={MODEL}
            onClose={() => {
                /* nothing */
            }}
            {...overrides}
        />,
    )
}

/** The dialog. */
function dialog(): HTMLElement {
    return screen.getByRole('dialog')
}

afterEach(() => {
    for (const stray of document.querySelectorAll('[data-test-opener]')) {
        stray.remove()
    }
})

describe('the GitHub section', () => {
    it('shows the count, the level and the colour GitHub returned', () => {
        open()
        const section = screen.getByRole('region', { name: 'GitHub (actual)' })

        expect(within(section).getByText('11')).toBeInTheDocument()
        expect(within(section).getByText(/level 3/)).toBeInTheDocument()
        expect(within(section).getByText('#40c463')).toBeInTheDocument()
        // Provenance is a badge, not a footnote (D15).
        expect(within(section).getByTitle(/Counted by GitHub/)).toHaveTextContent('github')
    })

    it('lists the repositories the API attributes commits to, and the remainder', () => {
        open()
        const section = screen.getByRole('region', { name: 'GitHub (actual)' })

        expect(
            within(section).getByRole('cell', {
                name: 'acme-secret-owner/secret-project-alpha',
            }),
        ).toBeInTheDocument()
        // 11 counted, 3 explained by a repository: the other 8 are admitted, not
        // rounded away.
        expect(
            within(section).getByText(/contributions no repository explains/),
        ).toBeInTheDocument()
        expect(within(section).getByText('8')).toBeInTheDocument()
    })

    it('says so when there are no GitHub figures at all', () => {
        // A local-only run: the field is absent rather than zero, which is the
        // difference between "no contributions" and "no figures".
        const withoutActual: DayDetail = { ...DETAIL, repos_api: [] }
        delete withoutActual.actual
        open({ detail: withoutActual })

        expect(
            screen.getByText('GitHub has no figures for this day in this report.'),
        ).toBeInTheDocument()
    })
})

describe('the local section', () => {
    it('shows a commit with its time, its own offset and its ref', () => {
        open()
        const section = screen.getByRole('region', { name: 'Local clones' })

        expect(within(section).getByText('10:15')).toBeInTheDocument()
        // The offset is part of the fact: 10:15 in +05:30 is not 10:15 in UTC.
        expect(within(section).getByText('UTC+05:30')).toBeInTheDocument()
        expect(within(section).getByText('fix secret-handshake regression')).toBeInTheDocument()
        expect(within(section).getByText('on secret-feature-branch')).toBeInTheDocument()
        expect(within(section).getByText('aaaaaaa')).toBeInTheDocument()
    })

    it('marks the commit as counted, with the evidence in the tooltip', () => {
        open()
        const mark = screen.getByText('counts')

        expect(mark).toHaveAttribute('title', 'counts: you own it')
    })

    it('marks the last commit of the day', () => {
        open()

        expect(screen.getByText('last commit of the day')).toBeInTheDocument()
        expect(document.querySelector('[data-last="true"]')).not.toBeNull()
    })

    it('marks a future commit and a merge commit', () => {
        const commit: LocalCommit = {
            sha: 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb',
            authored_at: '2027-01-03T23:40:00+05:30',
            subject: 'wip: the handshake',
            source_ref: 'feature',
            state: 'unpushed',
            eligibility: 'ineligible',
            eligibility_reasons: ['fork'],
            future: true,
            is_merge: true,
        }
        open({
            detail: { ...DETAIL, local: { repos: [{ repo: 'alpha', commits: [commit] }] } },
        })

        expect(screen.getByText('future')).toBeInTheDocument()
        expect(screen.getByText('merge')).toBeInTheDocument()
        // Unpushed is the state that changes the projection, so it is not muted.
        expect(screen.getByText('unpushed')).toBeInTheDocument()
        // The reason a commit does not count is evidence, not a verdict.
        expect(screen.getByText('does not count')).toHaveAttribute(
            'title',
            'does not count: it is a fork',
        )
    })

    it('says when no clone holds the day', () => {
        open({ detail: { ...DETAIL, local: { repos: [] } } })

        expect(
            screen.getByText('No clone in the scan holds a commit on this day.'),
        ).toBeInTheDocument()
    })
})

describe('the projection section', () => {
    it('is absent when the projection agrees with the count', () => {
        // 11 projected, 11 counted: a projection that repeats a count would teach
        // the reader to read projections as counts.
        open()

        expect(screen.queryByRole('region', { name: 'Projection' })).toBeNull()
    })

    it('appears with its terms and its model when it differs', () => {
        open({
            detail: { ...DETAIL, projected: { ...DETAIL.projected, count: 14, level: 4 } },
            entry:
                ENTRY === undefined
                    ? undefined
                    : { ...ENTRY, local: { ...ENTRY.local, unpushed: 3 } },
        })
        const section = screen.getByRole('region', { name: 'Projection' })

        expect(within(section).getByText('14')).toBeInTheDocument()
        expect(within(section).getByText(/level 4/)).toBeInTheDocument()
        expect(
            within(section).getByText('actual 11 + unpushed 3 + pending 0 + unreflected 0'),
        ).toBeInTheDocument()
        expect(within(section).getByText(/active_day_quartiles/)).toBeInTheDocument()
        expect(within(section).getByText(/0.91 historical/)).toBeInTheDocument()
    })

    it('marks an incomplete projection', () => {
        open({
            detail: {
                ...DETAIL,
                projected: {
                    ...DETAIL.projected,
                    count: 14,
                    incomplete: true,
                    commits_only: true,
                },
            },
        })

        expect(screen.getByText('incomplete')).toBeInTheDocument()
        expect(screen.getByText('commit-only')).toBeInTheDocument()
    })
})

describe('the reconciliation section', () => {
    it('compares like for like and names the likely reason', () => {
        open()
        const section = screen.getByRole('region', { name: 'Reconciliation' })

        expect(within(section).getByText('local 1 · API 3 · API 2 higher')).toBeInTheDocument()
        expect(
            within(section).getByText('the clone may be behind, or its history was rewritten'),
        ).toBeInTheDocument()
    })

    it('reports an incomparable repository as unknown, never as zero', () => {
        const entry = DETAIL.reconciliation.repos[0]
        expect(entry).toBeDefined()
        if (entry === undefined) {
            return
        }
        const incomparable: RepoDay = {
            ...entry,
            comparable: false,
            blockers: ['breakdown_incomplete'],
            class: 'unknown',
            reason_hint: [],
        }
        delete incomparable.api_commits
        delete incomparable.raw_delta
        open({
            detail: {
                ...DETAIL,
                reconciliation: { day_class: 'unknown', repos: [incomparable] },
            },
        })

        expect(
            screen.getByText(
                'local 1 · API unknown — the API breakdown does not cover this day',
            ),
        ).toBeInTheDocument()
    })

    it('says when there is nothing to compare', () => {
        open({ detail: { ...DETAIL, reconciliation: { repos: [], day_class: 'unknown' } } })

        expect(
            screen.getByText('No clone holds this day, so there is nothing to compare.'),
        ).toBeInTheDocument()
    })
})

describe('the drawer as a dialog', () => {
    it('closes on Escape', async () => {
        const onClose = vi.fn()
        open({ onClose })

        await userEvent.keyboard('{Escape}')

        expect(onClose).toHaveBeenCalledOnce()
    })

    it('takes focus when it opens and gives it back when it closes', () => {
        const opener = document.createElement('button')
        opener.setAttribute('data-test-opener', '')
        document.body.appendChild(opener)
        opener.focus()

        const { unmount } = open()
        expect(dialog()).toHaveFocus()

        unmount()
        expect(opener).toHaveFocus()
    })

    it('keeps Tab inside the dialog', async () => {
        open()
        const close = screen.getByRole('button', { name: 'close the day detail' })
        // The only other focusable thing inside is the SHA copy button, which
        // comes after the close button in document order.
        const copy = screen.getByRole('button', { name: /copy the full SHA/ })

        copy.focus()
        await userEvent.tab()
        expect(close).toHaveFocus()

        await userEvent.tab({ shift: true })
        expect(copy).toHaveFocus()
    })

    it('says when the detail could not be read, and keeps the dialog usable', () => {
        open({ detail: null, error: 'day 2027-01-03: HTTP 500' })

        expect(screen.getByRole('alert')).toHaveTextContent('HTTP 500')
        expect(screen.getByRole('button', { name: 'close the day detail' })).toBeEnabled()
    })

    it('says when it is still reading', () => {
        open({ detail: null, loading: true })

        expect(screen.getByRole('status')).toHaveTextContent('Reading 2027-01-03')
    })
})

describe('the day a reader picked', () => {
    it('names the plan’s word for it', () => {
        open()

        expect(screen.getByText('a text day in the plan')).toBeInTheDocument()
    })
})
