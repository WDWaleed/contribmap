/**
 * The summary, warnings and distribution panels, against the golden report.
 *
 * The golden is the same file the Rust suite compares its own output to, so a
 * field that changes shape breaks these tests rather than the page. What is
 * asserted here is the promise each panel makes: a projected number is marked as
 * projected, an incomplete layer is named rather than smoothed over, and a
 * warning that names a day offers that day.
 */

import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it, vi } from 'vitest'

import type { YearReport } from '../api/types'
import { Distribution } from './Distribution'
import { Notices } from './Notices'
import { Summary } from './Summary'
import { Warnings } from './Warnings'

function golden(name: string): unknown {
    const path = resolve(process.cwd(), '..', 'crates/contribmap-core/tests/golden', name)
    return JSON.parse(readFileSync(path, 'utf8')) as unknown
}

const REPORT = golden('year_report.json') as YearReport

describe('the summary', () => {
    it('shows the four counts the command line shows, marked by provenance', () => {
        render(<Summary report={REPORT} onOpenDay={() => undefined} />)

        expect(screen.getByText('Where the year stands')).toBeInTheDocument()
        const met = screen.getByText('text days met').parentElement
        expect(met).not.toBeNull()
        // A projected count must never read as a counted one (D15).
        expect(within(met as HTMLElement).getByText('projection')).toBeInTheDocument()
        expect(screen.getByText('still needed')).toBeInTheDocument()
    })

    it('counts the top level from GitHub’s own levels only', () => {
        // Every text day in the golden is below the top level, and the model has
        // no active days to calibrate against, so the answer is zero and not the
        // number of days the projection is happy with.
        render(<Summary report={REPORT} onOpenDay={() => undefined} />)
        const figure = screen.getByText("at GitHub's top level").parentElement
        expect(within(figure as HTMLElement).getByText('0')).toBeInTheDocument()
        expect(within(figure as HTMLElement).getByText('derived')).toBeInTheDocument()
    })

    it('names the model, both fits and the days they were fitted on', () => {
        render(<Summary report={REPORT} onOpenDay={() => undefined} />)

        expect(screen.getByText(REPORT.model.name)).toBeInTheDocument()
        expect(
            screen.getByText(
                /historical fit 0\.91 over 10 active days · holdout fit 0\.84 over 4/,
            ),
        ).toBeInTheDocument()
    })

    it('says how many clones were read in full', () => {
        render(<Summary report={REPORT} onOpenDay={() => undefined} />)
        expect(screen.getByText('1 clones read in full')).toBeInTheDocument()
    })

    it('names a clone that could not be read', () => {
        const report: YearReport = {
            ...REPORT,
            local_scan: {
                complete: false,
                repos: [
                    {
                        repo: 'alpha',
                        completeness: 'shallow',
                        errors: ['the clone is shallow'],
                    },
                ],
                walk_errors: [],
            },
        }
        render(<Summary report={report} onOpenDay={() => undefined} />)

        expect(screen.getByText('alpha')).toBeInTheDocument()
        expect(screen.getByText(/shallow — the clone is shallow/)).toBeInTheDocument()
        expect(screen.getByText('incomplete')).toBeInTheDocument()
    })

    it('names an API breakdown that did not cover the year', () => {
        const report: YearReport = {
            ...REPORT,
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
        }
        render(<Summary report={report} onOpenDay={() => undefined} />)

        expect(screen.getByText(/2027-01-01 – 2027-12-31 is/)).toBeInTheDocument()
        expect(screen.getByText(/the repository limit was reached/)).toBeInTheDocument()
    })

    it('opens the day it names', async () => {
        const onOpenDay = vi.fn()
        render(<Summary report={REPORT} onOpenDay={onOpenDay} />)

        await userEvent.click(screen.getAllByTitle('Open 2027-01-03')[0] as HTMLElement)

        expect(onOpenDay).toHaveBeenCalledWith('2027-01-03')
    })

    it('says so when there is no day to name', () => {
        const { text_days_total, text_days_met, text_days_short, shortfall, stray_days } =
            REPORT.summary
        render(
            <Summary
                report={{
                    ...REPORT,
                    // No latest, no next: a year with nothing done and nothing owed.
                    summary: {
                        text_days_total,
                        text_days_met,
                        text_days_short,
                        shortfall,
                        stray_days,
                    },
                }}
                onOpenDay={() => undefined}
            />,
        )

        expect(screen.getByText('none yet')).toBeInTheDocument()
        expect(screen.getByText('none — every text day has its target')).toBeInTheDocument()
    })
})

describe('the warnings list', () => {
    it('counts them by severity', () => {
        render(<Warnings warnings={REPORT.warnings} onFocusDay={() => undefined} />)
        expect(screen.getByText('0 critical · 1 warning · 2 info')).toBeInTheDocument()
    })

    it('shows a warning above the information below it', () => {
        render(<Warnings warnings={REPORT.warnings} onFocusDay={() => undefined} />)
        const items = screen.getAllByRole('listitem')
        expect(items[0]?.getAttribute('data-warning')).toBe('ignored_email')
    })

    it('names each warning in words rather than by id', () => {
        render(<Warnings warnings={REPORT.warnings} onFocusDay={() => undefined} />)
        expect(screen.getByText('Commits ignored by e-mail')).toBeInTheDocument()
        expect(screen.getByText('Activity on a day the plan does not use')).toBeInTheDocument()
        // The message is the report's own sentence, verbatim.
        expect(
            screen.getByText(
                '2 commits were ignored because their address is not linked to the account',
            ),
        ).toBeInTheDocument()
    })

    it('offers the day a warning names', async () => {
        const onFocusDay = vi.fn()
        render(<Warnings warnings={REPORT.warnings} onFocusDay={onFocusDay} />)

        await userEvent.click(
            screen.getAllByRole('button', {
                name: 'Show 2027-01-20 in the graph',
            })[0] as HTMLElement,
        )

        expect(onFocusDay).toHaveBeenCalledWith('2027-01-20')
    })

    it('offers no day for a warning about the year as a whole', () => {
        render(
            <Warnings
                warnings={[
                    {
                        id: 'insufficient_data',
                        severity: 'warning',
                        message: 'calibration is insufficient_data',
                        depends_on: ['github'],
                    },
                ]}
                onFocusDay={() => undefined}
            />,
        )
        expect(screen.queryByRole('button')).toBeNull()
    })

    it('says nothing when there is nothing to say', () => {
        render(<Warnings warnings={[]} onFocusDay={() => undefined} />)
        expect(screen.getByText('none')).toBeInTheDocument()
        expect(screen.getByText(/Nothing to report/)).toBeInTheDocument()
    })
})

describe('the distribution', () => {
    it('shows each repository with its count and share', () => {
        render(<Distribution report={REPORT} />)

        expect(screen.getByText('Commit contributions on the text days')).toBeInTheDocument()
        expect(screen.getByText('acme-secret-owner/secret-project-alpha')).toBeInTheDocument()
        expect(screen.getByText('100.0%')).toBeInTheDocument()
    })

    it('says the figures are commit-only', () => {
        render(<Distribution report={REPORT} />)
        expect(
            screen.getByText(/issues, reviews and pull requests are not attributed/),
        ).toBeInTheDocument()
    })

    it('totals them', () => {
        render(<Distribution report={REPORT} />)
        expect(
            screen.getByText(/3 commit contributions across 1 repository/),
        ).toBeInTheDocument()
    })

    it('says so when there are none', () => {
        render(<Distribution report={{ ...REPORT, repos_on_text_days: [] }} />)
        expect(
            screen.getByText('No commit contributions found on text days.'),
        ).toBeInTheDocument()
    })

    it('draws a row that carries neither layer count', () => {
        // Regression: `api` and `local` are optional on the wire, and the report
        // omits them when a layer does not cover the repository. Reading one as
        // if it were always there threw inside `StatValue` and left the whole
        // page blank against real data, while every fixture-based test passed.
        const [row] = REPORT.repos_on_text_days
        if (row === undefined) {
            throw new Error('the golden report has no contribution rows')
        }
        render(
            <Distribution
                report={{
                    ...REPORT,
                    repos_on_text_days: [
                        {
                            repo: row.repo,
                            commit_contributions: row.commit_contributions,
                            share: row.share,
                        },
                    ],
                }}
            />,
        )

        expect(screen.getByText(row.repo)).toBeInTheDocument()
        expect(screen.queryByText(/^API$/)).not.toBeInTheDocument()
        expect(screen.queryByText(/^local$/)).not.toBeInTheDocument()
    })

    it('shows only the layer a row actually has', () => {
        const [row] = REPORT.repos_on_text_days
        if (row === undefined || row.api === undefined) {
            throw new Error('the golden report has no API count to borrow')
        }
        render(
            <Distribution
                report={{
                    ...REPORT,
                    repos_on_text_days: [
                        {
                            repo: row.repo,
                            commit_contributions: row.commit_contributions,
                            share: row.share,
                            api: row.api,
                        },
                    ],
                }}
            />,
        )

        expect(screen.getByText(/^API$/)).toBeInTheDocument()
        expect(screen.queryByText(/^local$/)).not.toBeInTheDocument()
    })
})

describe('the two lists of commits that do not count', () => {
    it('names the repositories whose commits were ignored by e-mail', () => {
        render(<Notices report={REPORT} />)
        expect(screen.getByText('Commits ignored by e-mail')).toBeInTheDocument()
        expect(screen.getByText('alpha')).toBeInTheDocument()
        expect(screen.getByText('2')).toBeInTheDocument()
    })

    it('names a repository with no local clone', () => {
        render(<Notices report={{ ...REPORT, not_cloned: ['acme/never-cloned'] }} />)
        expect(screen.getByText('Repositories without a local clone')).toBeInTheDocument()
        expect(screen.getByText('acme/never-cloned')).toBeInTheDocument()
    })

    it('renders nothing when both lists are empty', () => {
        const { container } = render(
            <Notices report={{ ...REPORT, not_cloned: [], ignored: { email: [] } }} />,
        )
        expect(container).toBeEmptyDOMElement()
    })
})
