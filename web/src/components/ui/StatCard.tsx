/**
 * One big number with its label, provenance and optional progress bar
 * (style_guide.md §6.7).
 *
 * `name` becomes `data-figure`, the handle the e2e suite holds the card by: a
 * test that asserted on the visible label would break the day someone reworded
 * it. The value is a node so the caller keeps control of the badge beside it.
 */

import type { ReactNode } from 'react'

import { cx } from '../../lib/cx'

/** The tone of the thin progress bar. */
export type StatTone = 'accent' | 'ok' | 'warn' | 'crit'

/** Props for {@link StatCard}. */
export interface StatCardProps {
    /** The handle tests and the e2e suite hold the card by (`data-figure`). */
    name: string
    label: ReactNode
    value: ReactNode
    /** Tooltip explaining the number. */
    hint?: string | undefined
    /** Provenance badge or similar under the value. */
    badge?: ReactNode
    /** 0..1 fill of the thin bar; omitted for no bar. */
    progress?: number | undefined
    tone?: StatTone | undefined
}

const BAR: Record<StatTone, string> = {
    accent: 'bg-accent',
    ok: 'bg-ok',
    warn: 'bg-warn',
    crit: 'bg-crit',
}

/** One big number with its label, provenance and optional progress bar. */
export function StatCard({
    name,
    label,
    value,
    hint,
    badge,
    progress,
    tone = 'accent',
}: StatCardProps) {
    const width = progress === undefined ? undefined : Math.max(0, Math.min(1, progress))
    return (
        <div
            data-figure={name}
            title={hint}
            className="flex flex-col gap-1.5 rounded-card border border-edge bg-surface p-4 shadow-card"
        >
            <div className="text-[11px] font-semibold tracking-[0.08em] text-muted uppercase">
                {label}
            </div>
            <div className="text-[28px] leading-8 font-semibold tabular-nums">{value}</div>
            {badge === undefined || badge === null ? null : <div>{badge}</div>}
            {width === undefined ? null : (
                <div className="mt-1 h-1 w-full overflow-hidden rounded-full bg-surface-2">
                    <div
                        className={cx('h-full rounded-full', BAR[tone])}
                        style={{ width: `${String(width * 100)}%` }}
                    />
                </div>
            )}
        </div>
    )
}
