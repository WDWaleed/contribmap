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
 *
 * U4 of the web UI overhaul (style_guide.md §6.9): a card list with a 3px
 * severity bar on the left, a severity chip, the message and a ghost day button.
 */

import type { WarningReport } from '../api/types'
import { cx } from '../lib/cx'
import { severityCounts, sortedWarnings, warningTitle } from '../lib/warnings'
import { CheckIcon } from './icons'
import { Button } from './ui/Button'
import { Card } from './ui/Card'
import { Chip, type ChipTone } from './ui/Chip'
import { SectionHeader } from './ui/SectionHeader'

/** The chip in front of a warning. */
function Severity({ severity }: { severity: WarningReport['severity'] }) {
    const tone: ChipTone =
        severity === 'critical' ? 'crit' : severity === 'warning' ? 'warn' : 'neutral'
    return <Chip tone={tone}>{severity}</Chip>
}

/** The 3px bar on the left edge of a warning row. */
function barTone(severity: WarningReport['severity']): string {
    return severity === 'critical' ? 'bg-crit' : severity === 'warning' ? 'bg-warn' : 'bg-info'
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
            <SectionHeader
                id="warnings-heading"
                title="Warnings"
                meta={
                    ordered.length === 0
                        ? 'none'
                        : `${String(counts.critical)} critical · ${String(counts.warning)} warning · ${String(counts.info)} info`
                }
            />

            {ordered.length === 0 ? (
                <Card className="flex items-center gap-2 px-4 py-3 text-sm text-muted">
                    <CheckIcon size={14} className="shrink-0 text-ok" />
                    Nothing to report: the plan is being met, and every number came from a layer
                    that was readable.
                </Card>
            ) : (
                <Card className="overflow-hidden">
                    <ul className="divide-y divide-edge text-sm">
                        {ordered.map((warning, index) => (
                            <li
                                key={`${warning.id}-${warning.date ?? 'year'}-${String(index)}`}
                                className="relative flex flex-col gap-1 px-4 py-2.5 sm:flex-row sm:items-start sm:gap-3"
                                data-warning={warning.id}
                            >
                                <span
                                    aria-hidden="true"
                                    className={cx(
                                        'absolute inset-y-0 left-0 w-[3px]',
                                        barTone(warning.severity),
                                    )}
                                />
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
                </Card>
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
        <Button
            variant="ghost"
            size="sm"
            className="shrink-0 self-start px-2 font-mono"
            onClick={() => {
                onFocusDay(date)
            }}
            aria-label={`Show ${date} in the graph`}
        >
            {date}
        </Button>
    )
}
