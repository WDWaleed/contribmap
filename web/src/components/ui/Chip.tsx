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
    neutral: 'border-edge bg-surface-2 text-ink-2',
    accent: 'border-accent/50 bg-accent-soft text-accent',
    ok: 'border-ok/40 bg-ok-soft text-ok',
    warn: 'border-warn/40 bg-warn-soft text-warn',
    crit: 'border-crit/40 bg-crit-soft text-crit',
    info: 'border-info/40 bg-info-soft text-info',
}

const BASE =
    'inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[11px] font-semibold ' +
    'tracking-[0.06em] uppercase'

/** A small pill label. */
export function Chip({ tone = 'neutral', className, ...rest }: ChipProps) {
    return <span className={cx(BASE, TONE[tone], className)} {...rest} />
}
