/**
 * The chip primitive (style_guide.md §6.1): a small pill label.
 *
 * Tones are semantic tokens only — no component names a palette colour, so a
 * theme is one attribute on `<html>` and a tone means the same thing in both.
 */

import type { HTMLAttributes } from 'react'

import { cx } from '../../lib/cx'

/** The tones a chip can take. */
export type ChipTone = 'neutral' | 'accent' | 'ok' | 'warn' | 'crit' | 'info'

/** Props for {@link Chip}. */
export interface ChipProps extends HTMLAttributes<HTMLSpanElement> {
    tone?: ChipTone | undefined
}

const TONE: Record<ChipTone, string> = {
    neutral: 'border-edge text-muted',
    accent: 'border-accent/60 text-accent',
    ok: 'border-ok/60 text-ok',
    warn: 'border-warn/60 text-warn',
    crit: 'border-crit/60 text-crit',
    info: 'border-info/60 text-info',
}

const BASE =
    'inline-flex items-center gap-1 rounded border px-1.5 py-px text-[10px] font-medium ' +
    'tracking-wide uppercase'

/** A small pill label. */
export function Chip({ tone = 'neutral', className, ...rest }: ChipProps) {
    return <span className={cx(BASE, TONE[tone], className)} {...rest} />
}
