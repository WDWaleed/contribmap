/**
 * The button primitive (style_guide.md §6.3).
 *
 * Three variants and two sizes, and one rule about toggles: a button with
 * `aria-pressed="true"` is drawn pressed whatever variant it started as, so a
 * toggle never has to remember which variant class to swap. `type` defaults to
 * `button` — a button in this app never submits a form by accident.
 */

import type { ButtonHTMLAttributes } from 'react'

import { cx } from '../../lib/cx'

/** How a button is drawn. */
export type ButtonVariant = 'primary' | 'secondary' | 'ghost'

/** How tall a button is. */
export type ButtonSize = 'sm' | 'md'

/** Props for {@link Button}. */
export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
    variant?: ButtonVariant | undefined
    size?: ButtonSize | undefined
}

const BASE =
    'inline-flex items-center justify-center gap-1.5 rounded-control border font-medium ' +
    'transition-colors duration-150 disabled:pointer-events-none disabled:opacity-45'

const VARIANT: Record<ButtonVariant, string> = {
    primary: 'border-transparent bg-accent text-accent-ink hover:brightness-110',
    secondary: 'border-edge bg-surface-2 text-ink hover:border-edge-strong hover:bg-surface-3',
    ghost: 'border-transparent bg-transparent text-ink-2 hover:bg-surface-2 hover:text-ink',
}

/** A pressed toggle replaces the variant's colours rather than layering on top. */
const PRESSED = 'border-accent/50 bg-accent-soft text-accent'

const SIZE: Record<ButtonSize, string> = {
    sm: 'h-7 px-2 text-xs',
    md: 'h-8 px-3 text-sm',
}

/** A button in one of three variants and two sizes. */
export function Button({
    variant = 'secondary',
    size = 'md',
    className,
    type = 'button',
    ...rest
}: ButtonProps) {
    const pressed = rest['aria-pressed'] === true
    return (
        <button
            type={type}
            className={cx(BASE, pressed ? PRESSED : VARIANT[variant], SIZE[size], className)}
            {...rest}
        />
    )
}
