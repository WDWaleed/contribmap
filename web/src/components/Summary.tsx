/**
 * Where the year stands, and how much of it the tool can actually see.
 *
 * The four big numbers are the ones the command line prints, and they are
 * labelled with their provenance because two of them are projections: "met" and
 * "short" are estimates of what GitHub will show, not counts of what it has.
 *
 * Below them sits the part a table of numbers cannot express — whether the API's
 * breakdown covered the year, whether every clone was readable, how old GitHub's
 * figures are, and what the model was fitted on. A report built from half the
 * data looks exactly like one built from all of it until someone says so.
 */

import type { Stat, YearReport } from '../api/types'
import { atTopLevel, breakdownState, scanState, textDay } from '../lib/panels'
import { DataAgeBadge, Marker, StatValue } from './Badge'

/**
 * One number with its label.
 *
 * `name` is the handle the end-to-end tests hold the card by. A test that
 * asserted on the visible label would break the day someone reworded it, and one
 * that asserted on the whole card's text could not tell the value from the
 * badge beside it.
 */
function Figure({
    name,
    label,
    value,
    hint,
}: {
    name: string
    label: string
    value: React.ReactNode
    hint?: string
}) {
    return (
        <div className="rounded border border-edge bg-surface px-3 py-2" data-figure={name}>
            <div className="text-xs uppercase tracking-wide text-muted">{label}</div>
            <div className="text-lg font-medium" title={hint}>
                {value}
            </div>
        </div>
    )
}

/** One labelled line of the detail list. */
function Row({ label, children }: { label: string; children: React.ReactNode }) {
    return (
        <div className="flex flex-col gap-0.5 border-t border-edge py-1.5 first:border-t-0 first:pt-0 sm:flex-row sm:gap-3">
            <dt className="w-56 shrink-0 text-muted">{label}</dt>
            <dd className="min-w-0 break-words">{children}</dd>
        </div>
    )
}

/** A count worked out here from other numbers, never presented as a count. */
function derived(value: number): Stat<number> {
    return { value, provenance: 'derived', from: ['meta', 'github'] }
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

    return (
        <section aria-labelledby="summary-heading" className="flex flex-col gap-3">
            <h2 id="summary-heading" className="text-sm font-semibold uppercase tracking-wide">
                Where the year stands
            </h2>

            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
                <Figure
                    name="met"
                    label="text days met"
                    value={<StatValue stat={report.summary.text_days_met} />}
                    hint="Text days whose projected count reaches the target. A projection, not a count."
                />
                <Figure
                    name="short"
                    label="short"
                    value={<StatValue stat={report.summary.text_days_short} />}
                    hint="Text days below the target, projected."
                />
                <Figure
                    name="shortfall"
                    label="still needed"
                    value={<StatValue stat={report.summary.shortfall} />}
                    hint="Contributions still owed across the text days."
                />
                <Figure
                    name="top"
                    label="at GitHub's top level"
                    value={<StatValue stat={derived(atTopLevel(report))} />}
                    hint="Text days GitHub itself already places at the top level. A projected top level does not count."
                />
                <Figure
                    name="stray"
                    label="stray days"
                    value={<StatValue stat={report.summary.stray_days} />}
                    hint="Days with activity that the plan does not use."
                />
            </div>

            <dl className="rounded border border-edge bg-surface px-3 py-2 text-sm">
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
                        <span className="text-muted">none — every text day has its target</span>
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
        </section>
    )
}

/** A date that opens its day. */
function DayButton({ date, onOpenDay }: { date: string; onOpenDay: (date: string) => void }) {
    return (
        <button
            type="button"
            className="rounded border border-edge px-1.5 py-px font-medium tabular-nums hover:bg-surface"
            onClick={() => {
                onOpenDay(date)
            }}
            title={`Open ${date}`}
        >
            {date}
        </button>
    )
}

/** A fit, or an em dash when the model could not be measured. */
function fit(value: number | undefined): string {
    return value === undefined ? '—' : value.toFixed(2)
}
