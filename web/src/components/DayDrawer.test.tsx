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
/** The same day, with a per-type itemisation (M7.3). */
const TYPED = read<DayDetail>('day_detail_by_type.json')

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

describe('the type breakdown', () => {
    function github(): HTMLElement {
        return screen.getByRole('region', { name: 'GitHub (actual)' })
    }

    it('counts each type and prints its completeness beside the count', () => {
        open({ detail: TYPED })
        const scope = github()

        expect(within(scope).getByText('issues opened')).toBeInTheDocument()
        expect(within(scope).getByText('pull requests opened')).toBeInTheDocument()
        expect(within(scope).getByText('pull request reviews')).toBeInTheDocument()
        expect(within(scope).getByText('repositories created')).toBeInTheDocument()

        // Three reviews on the day, and the type says it was read in full — the
        // count and the state belong together, because a floor read as a total is
        // the mistake the model exists to prevent.
        const reviews = within(scope).getByRole('row', { name: /pull request reviews/ })
        expect(within(reviews).getByText('3')).toBeInTheDocument()
        expect(within(reviews).getByText('complete')).toBeInTheDocument()
    })

    it('names what no type explains, which is less than what no repository explains', () => {
        open({ detail: TYPED })
        const scope = github()

        // 11 counted, 3 commits, 8 with no repository; 7 of those 8 itemised by
        // type, so one contribution is left with no explanation at all.
        expect(
            within(scope).getByText(/contributions no repository explains/),
        ).toHaveTextContent(/^8\s*contributions no repository explains/)
        expect(within(scope).getByText(/contributions no type explains/)).toHaveTextContent(
            /^1\s*contributions no type explains/,
        )
    })

    it('links a contribution to its url', () => {
        open({ detail: TYPED })
        const scope = github()

        const link = within(scope).getByRole('link', {
            name: 'Flaky level model on tied days',
        })
        expect(link).toHaveAttribute(
            'href',
            'https://github.com/acme-secret-owner/secret-project-alpha/issues/12',
        )
        expect(link).toHaveAttribute('rel', 'noreferrer')
        // The repository is beside the title, not in it: the title is the
        // contribution, the repository is where it happened.
        const row = link.closest('li')
        expect(row).not.toBeNull()
        expect(row).toHaveTextContent('acme-secret-owner/secret-project-alpha')
    })

    it('does not link a url it cannot trust', () => {
        // The url is whatever GitHub returned. `javascript:` in an href is a
        // script the drawer would run, so anything but http(s) is plain text.
        open({
            detail: {
                ...TYPED,
                by_type: {
                    counts: [
                        {
                            kind: 'issues',
                            label: 'issues opened',
                            count: 1,
                            completeness: 'complete',
                        },
                    ],
                    items: [
                        {
                            kind: 'issues',
                            repo: 'acme-secret-owner/secret-project-alpha',
                            title: 'A title with an odd url',
                            url: 'javascript:alert(1)',
                        },
                    ],
                },
            },
        })

        expect(screen.queryByRole('link', { name: 'A title with an odd url' })).toBeNull()
        expect(screen.getByText('A title with an odd url')).toBeInTheDocument()
    })

    it('shows a floor with its state and refuses a remainder it cannot stand behind', () => {
        open({
            detail: {
                ...TYPED,
                by_type: {
                    counts: [
                        {
                            kind: 'issues',
                            label: 'issues opened',
                            count: 2,
                            completeness: 'complete',
                        },
                        {
                            kind: 'pull_requests',
                            label: 'pull requests opened',
                            count: 1,
                            completeness: 'truncated',
                        },
                    ],
                    items: [],
                },
            },
        })
        const scope = github()

        expect(within(scope).getByText('truncated')).toBeInTheDocument()
        // `unattributed` is absent, so nothing is claimed about the remainder.
        expect(within(scope).queryByText(/contributions no type explains/)).toBeNull()
    })

    it('is absent when the run has no itemisation', () => {
        // A commit-only run: the field is absent rather than empty, and the
        // drawer adds no section to say nothing.
        open()

        expect(screen.queryByText('issues opened')).toBeNull()
        expect(screen.queryByText(/contributions no type explains/)).toBeNull()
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
        // A repository that could not be read in full, with a GitHub layer
        // present: this is the case the incomplete marker exists for.
        open({
            detail: {
                ...DETAIL,
                projected: { ...DETAIL.projected, count: 14, incomplete: true },
            },
        })

        expect(screen.getByText('incomplete')).toBeInTheDocument()
        expect(screen.queryByText('commit-only')).toBeNull()
    })

    it('marks a commit-only projection, and does not blame a repository', () => {
        // No GitHub layer at all: `incomplete` is true because nothing could be
        // compared, but saying "incomplete" beside "commit-only" would describe
        // a read that never failed.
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

        expect(screen.getByText('commit-only')).toBeInTheDocument()
        expect(screen.queryByText('incomplete')).toBeNull()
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
