/**
 * GitHub's level, as the 0–4 index everything else speaks.
 *
 * GitHub names its levels by quartile; the palette, the projection and the
 * keyboard all count 0 to 4. One conversion, in one place, so the graph and the
 * day drawer cannot disagree about what level a day reached.
 */

import type { GhLevel } from '../api/types'

/** GitHub's spelling → the index. */
export const LEVEL_INDEX: Record<GhLevel, number> = {
    NONE: 0,
    FIRST_QUARTILE: 1,
    SECOND_QUARTILE: 2,
    THIRD_QUARTILE: 3,
    FOURTH_QUARTILE: 4,
}

/** The index for a level, clamped to the range the palette has. */
export function levelIndex(level: number): number {
    return Math.min(4, Math.max(0, Math.round(level)))
}
