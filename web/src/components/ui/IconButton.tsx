/**
 * The square icon-only button (style_guide.md §6.3).
 *
 * An icon has no text for a screen reader, so `aria-label` is a required prop
 * here rather than a convention: a caller cannot forget it without the type
 * checker saying so.
 */

import type { ButtonHTMLAttributes } from 'react'

import { cx } from '../../lib/cx'

/** Props for {@link IconButton}; the accessible name is not optional. */
export interface IconButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
    'aria-label': string
}

/** A 32×32 icon-only button. */
export function IconButton({ className, type = 'button', ...rest }: IconButtonProps) {
    return (
        <button
            type={type}
            className={cx(
                'inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-control border border-edge bg-surface-2 text-ink-2',
                'transition-colors duration-150 hover:border-edge-strong hover:bg-surface-3 hover:text-ink',
                'disabled:pointer-events-none disabled:opacity-45',
                className,
            )}
            {...rest}
        />
    )
}
