/**
 * The heading row every section starts with (style_guide.md §6.2): a small
 * tracked title, an optional meta line beside it and an optional action on the
 * right. The heading keeps its id so a section can point `aria-labelledby` at it.
 */

import type { ReactNode } from 'react'

import { cx } from '../../lib/cx'

/** Props for {@link SectionHeader}. */
export interface SectionHeaderProps {
    /** The section title. */
    title: ReactNode
    /** A short line of context beside the title. */
    meta?: ReactNode
    /** Something aligned to the right, usually a button. */
    action?: ReactNode
    /** Ties the heading to a section's `aria-labelledby`. */
    id?: string | undefined
    /** Heading level; `h2` unless the section sits inside another. */
    as?: 'h2' | 'h3' | undefined
    className?: string | undefined
}

/** The heading row a section starts with. */
export function SectionHeader({
    title,
    meta,
    action,
    id,
    as: Heading = 'h2',
    className,
}: SectionHeaderProps) {
    return (
        <div className={cx('flex flex-wrap items-baseline gap-x-2 gap-y-1', className)}>
            <Heading
                id={id}
                className="text-xs font-semibold tracking-[0.08em] text-ink-2 uppercase"
            >
                {title}
            </Heading>
            {meta === undefined || meta === null ? null : (
                <span className="text-xs text-muted">{meta}</span>
            )}
            {action === undefined || action === null ? null : (
                <div className="ml-auto">{action}</div>
            )}
        </div>
    )
}
