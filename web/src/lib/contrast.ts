/**
 * Contrast, so that a marked cell stays marked.
 *
 * A text day is outlined, and the outline has to be visible against whatever
 * fill the cell happens to have. No single colour can do that across the ramp:
 * the palette runs from near-black to a bright green, and a grey light enough for
 * the dark end is too close to the bright end. So the ring picks black or white
 * per cell — whichever the fill can actually be seen against — which reaches at
 * least 3:1 on every level (WCAG 1.4.11, non-text contrast).
 */

/** A colour as three 0–255 channels. */
interface Rgb {
    r: number
    g: number
    b: number
}

/** Parses `#rgb` or `#rrggbb`. Unknown input is treated as black, never throws. */
export function parseHex(hex: string): Rgb {
    const value = hex.trim().replace(/^#/, '')
    const full =
        value.length === 3
            ? value
                  .split('')
                  .map((part) => part + part)
                  .join('')
            : value
    if (!/^[0-9a-fA-F]{6}$/.test(full)) {
        return { r: 0, g: 0, b: 0 }
    }
    return {
        r: Number.parseInt(full.slice(0, 2), 16),
        g: Number.parseInt(full.slice(2, 4), 16),
        b: Number.parseInt(full.slice(4, 6), 16),
    }
}

/** sRGB channel to linear light. */
function linear(channel: number): number {
    const c = channel / 255
    return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4)
}

/** Relative luminance, as WCAG defines it. */
export function luminance(hex: string): number {
    const { r, g, b } = parseHex(hex)
    return 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

/** The contrast ratio between two colours, from 1 to 21. */
export function contrast(a: string, b: string): number {
    const one = luminance(a)
    const two = luminance(b)
    const lighter = Math.max(one, two)
    const darker = Math.min(one, two)
    return (lighter + 0.05) / (darker + 0.05)
}

/** Black or white, whichever stands out more against `fill`. */
export function inkOn(fill: string): string {
    return contrast(fill, '#000000') >= contrast(fill, '#ffffff') ? '#000000' : '#ffffff'
}
