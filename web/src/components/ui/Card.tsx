/**
 * The surface panel (style_guide.md §4): one hairline border, one radius, one
 * shadow. Padding is the caller's, because a hero graph and a stat card want
 * different amounts of air inside the same frame.
 */

import type { HTMLAttributes } from 'react'

import { cx } from '../../lib/cx'

/** A surface panel. */
export function Card({ className, ...rest }: HTMLAttributes<HTMLDivElement>) {
    return (
        <div
            className={cx('rounded-card border border-edge bg-surface shadow-card', className)}
            {...rest}
        />
    )
}
