/**
 * What the run is unhappy about, worst first.
 *
 * The list is the report's own warnings, re-ordered (critical, then warning,
 * then info) and given readable titles; the message underneath is the report's
 * text verbatim, because that is the sentence `contribmap check` prints and the
 * two must not diverge.
 *
 * A warning that names a day gets a button that moves the graph's cursor there.
 * That is the whole reason the list is on the page: "2027-01-19 is at risk" is a
 * fact, and the square it refers to is the thing you actually want to look at.
 */

import type { WarningReport } from '../api/types'
import { severityCounts, sortedWarnings, warningTitle } from '../lib/warnings'

/** The chip in front of a warning. */
function Severity({ severity }: { severity: WarningReport['severity'] }) {
    const tone =
        severity === 'critical'
            ? 'border-red-500/60 text-red-400'
            : severity === 'warning'
              ? 'border-amber-500/60 text-amber-400'
              : 'border-edge text-muted'
    return (
        <span
            className={`inline-flex shrink-0 items-center rounded border px-1.5 py-px text-[10px] font-medium uppercase tracking-wide ${tone}`}
        >
            {severity}
        </span>
    )
}

/** The list. */
export function Warnings({
    warnings,
    onFocusDay,
}: {
    warnings: WarningReport[]
    onFocusDay: (date: string) => void
}) {
    const ordered = sortedWarnings(warnings)
    const counts = severityCounts(warnings)
    return (
        <section aria-labelledby="warnings-heading" className="flex flex-col gap-2">
            <div className="flex flex-wrap items-baseline gap-2">
                <h2
                    id="warnings-heading"
                    className="text-sm font-semibold uppercase tracking-wide"
                >
                    Warnings
                </h2>
                <span className="text-xs text-muted">
                    {ordered.length === 0
                        ? 'none'
                        : `${String(counts.critical)} critical · ${String(counts.warning)} warning · ${String(counts.info)} info`}
                </span>
            </div>

            {ordered.length === 0 ? (
                <p className="rounded border border-edge bg-surface px-3 py-2 text-sm text-muted">
                    Nothing to report: the plan is being met, and every number came from a layer
                    that was readable.
                </p>
            ) : (
                <ul className="divide-y divide-edge rounded border border-edge bg-surface text-sm">
                    {ordered.map((warning, index) => (
                        <li
                            key={`${warning.id}-${warning.date ?? 'year'}-${String(index)}`}
                            className="flex flex-col gap-1 px-3 py-2 sm:flex-row sm:items-start sm:gap-3"
                            data-warning={warning.id}
                        >
                            <Severity severity={warning.severity} />
                            <div className="min-w-0 flex-1">
                                <p className="font-medium">{warningTitle(warning.id)}</p>
                                <p className="text-muted">{warning.message}</p>
                            </div>
                            {warning.date === undefined ? null : (
                                <FocusButton date={warning.date} onFocusDay={onFocusDay} />
                            )}
                        </li>
                    ))}
                </ul>
            )}
        </section>
    )
}

/** Moves the graph's cursor to the day a warning names. */
function FocusButton({
    date,
    onFocusDay,
}: {
    date: string
    onFocusDay: (date: string) => void
}) {
    return (
        <button
            type="button"
            className="shrink-0 self-start rounded border border-edge px-1.5 py-px text-xs tabular-nums hover:bg-surface"
            onClick={() => {
                onFocusDay(date)
            }}
            aria-label={`Show ${date} in the graph`}
        >
            {date}
        </button>
    )
}
