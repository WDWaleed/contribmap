/**
 * A labelled field (style_guide.md §6.5): the small tracked label, the control,
 * and an optional hint line under it — the one shape every form row takes.
 *
 * The `<label>` wraps the control, so clicking the label focuses the input and
 * the accessible name is the label text without an extra `htmlFor`/`id` pair.
 */

import type { ReactNode } from 'react'

import { cx } from '../../lib/cx'

/** Props for {@link Field}. */
export interface FieldProps {
    label: ReactNode
    children: ReactNode
    /** A line under the control, e.g. the model's fit. */
    hint?: ReactNode
    className?: string | undefined
}

/** A label above its control. */
export function Field({ label, children, hint, className }: FieldProps) {
    return (
        <label className={cx('flex flex-col gap-1', className)}>
            <span className="text-[11px] font-semibold tracking-[0.08em] text-muted uppercase">
                {label}
            </span>
            {children}
            {hint === undefined || hint === null ? null : (
                <span className="text-xs text-muted">{hint}</span>
            )}
        </label>
    )
}
