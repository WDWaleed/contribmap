/**
 * Where the year stands, and how much of it the tool can actually see.
 *
 * The five big numbers are the ones the command line prints, and they are
 * labelled with their provenance because two of them are projections: "met" and
 * "short" are estimates of what GitHub will show, not counts of what it has.
 *
 * Below them sits the part a table of numbers cannot express — whether the API's
 * breakdown covered the year, whether every clone was readable, how old GitHub's
 * figures are, and what the model was fitted on. A report built from half the
 * data looks exactly like one built from all of it until someone says so.
 *
 * U4 of the web UI overhaul (style_guide.md §6.7–6.8): the five figures are
 * StatCards with a thin progress bar where a fraction exists, and the detail
 * list is a definition grid inside one card.
 */

import type { ReactNode } from 'react'

import type { Stat, YearReport } from '../api/types'
import { atTopLevel, breakdownState, scanState, textDay } from '../lib/panels'
import { DataAgeBadge, Marker, StatValue } from './Badge'
import { Button } from './ui/Button'
import { Card } from './ui/Card'
import { SectionHeader } from './ui/SectionHeader'
import { StatCard } from './ui/StatCard'

/** One labelled line of the detail list. */
function Row({ label, children }: { label: string; children: ReactNode }) {
    return (
        <div className="flex flex-col gap-0.5 border-t border-edge/70 py-2.5 first:border-t-0 first:pt-0 sm:flex-row sm:gap-4">
            <dt className="w-56 shrink-0 text-[13px] text-muted">{label}</dt>
            <dd className="min-w-0 text-[13px] break-words">{children}</dd>
        </div>
    )
}

/** A count worked out here from other numbers, never presented as a count. */
function derived(value: number): Stat<number> {
    return { value, provenance: 'derived', from: ['meta', 'github'] }
}

/** A clamped fraction for the thin progress bar, or undefined when the whole is zero. */
function fraction(part: number, whole: number): number | undefined {
    return whole > 0 ? Math.max(0, Math.min(1, part / whole)) : undefined
}

/** The summary. */
export function Summary({
    report,
    onOpenDay,
}: {
    report: YearReport
    onOpenDay: (date: string) => void
}) {
    const scan = scanState(report)
    const breakdown = breakdownState(report)
    const latest = textDay(report, report.summary.latest_text_day_with_contributions)
    const next = textDay(report, report.summary.next_text_day_needing_contributions)

    const total = report.summary.text_days_total.value
    const owed = total * report.target
    const placed =
        owed > 0
            ? Math.max(0, Math.min(1, 1 - report.summary.shortfall.value / owed))
            : undefined

    return (
        <section aria-labelledby="summary-heading" className="flex flex-col gap-3">
            <SectionHeader id="summary-heading" title="Where the year stands" />

            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
                <StatCard
                    name="met"
                    label="text days met"
                    value={<StatValue stat={report.summary.text_days_met} />}
                    hint="Text days whose projected count reaches the target. A projection, not a count."
                    progress={fraction(report.summary.text_days_met.value, total)}
                    tone="ok"
                />
                <StatCard
                    name="short"
                    label="short"
                    value={<StatValue stat={report.summary.text_days_short} />}
                    hint="Text days below the target, projected."
                    progress={fraction(report.summary.text_days_short.value, total)}
                    tone="warn"
                />
                <StatCard
                    name="shortfall"
                    label="still needed"
                    value={<StatValue stat={report.summary.shortfall} />}
                    hint="Contributions still owed across the text days."
                    progress={placed}
                    tone="accent"
                />
                <StatCard
                    name="top"
                    label="at GitHub's top level"
                    value={<StatValue stat={derived(atTopLevel(report))} />}
                    hint="Text days GitHub itself already places at the top level. A projected top level does not count."
                />
                <StatCard
                    name="stray"
                    label="stray days"
                    value={<StatValue stat={report.summary.stray_days} />}
                    hint="Days with activity that the plan does not use."
                />
            </div>

            <Card className="px-4 py-3 text-sm">
                <dl>
                    <Row label="GitHub's figures">
                        <span className="flex flex-wrap items-center gap-2">
                            <DataAgeBadge
                                fetchedAt={report.actual_fetched_at}
                                stale={report.stale}
                            />
                            {report.actual_fetched_at === undefined ? null : (
                                <span className="text-muted">{report.actual_fetched_at}</span>
                            )}
                        </span>
                    </Row>

                    <Row label="Source">
                        {report.source === 'both'
                            ? 'GitHub + local clones'
                            : report.source === 'github'
                              ? 'GitHub only'
                              : 'local clones only, no network'}
                    </Row>

                    <Row label="Projection model">
                        <span className="flex flex-wrap items-center gap-2">
                            <span className="font-mono text-xs">{report.model.name}</span>
                            <span className="text-muted">
                                historical fit {fit(report.model.historical_fit)} over{' '}
                                {String(report.model.n_historical)} active days · holdout fit{' '}
                                {fit(report.model.holdout_fit)} over{' '}
                                {String(report.model.n_holdout)}
                            </span>
                        </span>
                    </Row>

                    <Row label="API breakdown">
                        {breakdown.complete ? (
                            'complete — every contribution was enumerated'
                        ) : (
                            <ul className="space-y-1">
                                {breakdown.windows.map((window) => (
                                    <li
                                        key={`${window.from}-${window.to}`}
                                        className="flex flex-wrap items-center gap-2"
                                    >
                                        <Marker kind="incomplete" />
                                        <span>
                                            {window.from} – {window.to} is{' '}
                                            <span className="font-medium">
                                                {window.completeness}
                                            </span>
                                            : {window.reason}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Row>

                    <Row label="Local scan">
                        {scan.complete ? (
                            `${String(report.local_scan.repos.length)} clones read in full`
                        ) : (
                            <ul className="space-y-1">
                                {scan.problems.length === 0 ? (
                                    <li>
                                        <Marker kind="incomplete" /> the scan reported itself
                                        incomplete
                                    </li>
                                ) : null}
                                {scan.problems.map((problem) => (
                                    <li
                                        key={problem.repo}
                                        className="flex flex-wrap items-center gap-2"
                                    >
                                        <Marker kind="incomplete" />
                                        <span className="font-medium">{problem.repo}</span>
                                        <span className="text-muted">
                                            {problem.completeness}
                                            {problem.errors.length > 0
                                                ? ` — ${problem.errors.join('; ')}`
                                                : ''}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Row>

                    <Row label="Latest text day with contributions">
                        {latest === undefined ? (
                            <span className="text-muted">none yet</span>
                        ) : (
                            <span className="flex flex-wrap items-center gap-2">
                                <DayButton date={latest.date} onOpenDay={onOpenDay} />
                                <span className="text-muted">
                                    {latest.actual === undefined
                                        ? `${String(latest.projected.count)} projected`
                                        : `${String(latest.actual.count)} counted by GitHub`}
                                </span>
                            </span>
                        )}
                    </Row>

                    <Row label="Next text day needing contributions">
                        {next === undefined ? (
                            <span className="text-muted">
                                none — every text day has its target
                            </span>
                        ) : (
                            <span className="flex flex-wrap items-center gap-2">
                                <DayButton date={next.date} onOpenDay={onOpenDay} />
                                <span className="text-muted">
                                    {String(next.projected.count)} of {String(report.target)}{' '}
                                    projected
                                </span>
                            </span>
                        )}
                    </Row>
                </dl>
            </Card>
        </section>
    )
}

/** A date that opens its day. */
function DayButton({ date, onOpenDay }: { date: string; onOpenDay: (date: string) => void }) {
    return (
        <Button
            size="sm"
            className="px-2 font-mono"
            title={`Open ${date}`}
            onClick={() => {
                onOpenDay(date)
            }}
        >
            {date}
        </Button>
    )
}

/** A fit, or an em dash when the model could not be measured. */
function fit(value: number | undefined): string {
    return value === undefined ? '—' : value.toFixed(2)
}
