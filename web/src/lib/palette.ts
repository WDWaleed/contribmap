/**
 * The five colours a cell can take, per theme.
 *
 * GitHub's calendar API returns its **light** ramp whatever theme the page is
 * in — `#ebedf0` for a day with nothing, `#216e39` for the top level. Painting
 * those verbatim is what D12 originally asked for, and it is right in light mode
 * and wrong in dark mode twice over: a quiet day came out near-white on a dark
 * page, and a busy day came out in a green dark enough to read as "quiet".
 *
 * So the graph paints from the **level** GitHub returned, through this theme's
 * ramp, rather than from the colour string beside it. The level is the part of
 * the answer that means something; the string is one theme's rendering of it.
 *
 * The dark ramp is the configured `[palette]`, which is the palette the tool was
 * designed against and the one the command line uses. The light ramp is fixed
 * here because the configuration carries only one palette, and it is the one
 * `index.css` already defines for `[data-theme='light']` — `palette.test.ts`
 * reads the stylesheet and fails if the two ever disagree.
 */

import type { EffectiveConfig } from '../api/types'
import { levelIndex } from './levels'
import type { Theme } from '../theme'

/** The five entries the graph paints with. */
export type Palette = EffectiveConfig['palette']

/** GitHub's light ramp, as `index.css` defines it for the light theme. */
export const LIGHT_RAMP: Palette = {
    l0: '#ebedf0',
    l1: '#9be9a8',
    l2: '#40c463',
    l3: '#30a14e',
    l4: '#216e39',
}

/**
 * The ramp to paint with.
 *
 * Dark is the configured palette — dark is the default theme and the palette was
 * chosen against GitHub's dark ramp. Light is fixed, because a light-mode reader
 * is looking at GitHub's light colours everywhere else on the page.
 */
export function rampFor(theme: Theme, configured: Palette): Palette {
    return theme === 'light' ? LIGHT_RAMP : configured
}

/** The colour a level takes, clamped to the ramp's range. */
export function colourOf(ramp: Palette, level: number): string {
    return ramp[`l${String(levelIndex(level))}` as keyof Palette]
}

/** The colour a level takes, as the stylesheet's variable for the current theme. */
export function levelVariable(level: number): string {
    return `var(--l${String(levelIndex(level))})`
}
