/**
 * The contrast rule the graph depends on.
 *
 * A text day is ringed, and the ring has to be seen against the cell it rings.
 * The palettes below are the ones in `index.css`; if either theme changes, this
 * test is what notices that a marking stopped being visible.
 */

import { describe, expect, it } from 'vitest'

import { contrast, inkOn, luminance, parseHex } from './contrast'

/** The two themes, as `index.css` defines them. */
const PALETTES: Record<string, Record<string, string>> = {
    dark: {
        l0: '#161b22',
        l1: '#033a16',
        l2: '#196c2e',
        l3: '#2ea043',
        l4: '#56d364',
    },
    light: {
        l0: '#ebedf0',
        l1: '#9be9a8',
        l2: '#40c463',
        l3: '#30a14e',
        l4: '#216e39',
    },
}

describe('contrast', () => {
    it('parses short and long hex', () => {
        expect(parseHex('#fff')).toEqual({ r: 255, g: 255, b: 255 })
        expect(parseHex('#0d1117')).toEqual({ r: 13, g: 17, b: 23 })
    })

    it('treats nonsense as black rather than throwing', () => {
        expect(parseHex('not a colour')).toEqual({ r: 0, g: 0, b: 0 })
    })

    it('puts black and white at the ends of the scale', () => {
        expect(luminance('#000000')).toBeCloseTo(0, 5)
        expect(luminance('#ffffff')).toBeCloseTo(1, 5)
        expect(contrast('#000000', '#ffffff')).toBeCloseTo(21, 1)
    })

    it('is symmetric', () => {
        expect(contrast('#216e39', '#ffffff')).toBeCloseTo(contrast('#ffffff', '#216e39'), 5)
    })

    it('reaches 3:1 on every palette level in both themes', () => {
        // WCAG 1.4.11 asks for 3:1 on non-text marks. This is why the ring picks
        // its colour per cell: no single ink clears both ends of either ramp.
        for (const [theme, palette] of Object.entries(PALETTES)) {
            for (const [level, fill] of Object.entries(palette)) {
                const ink = inkOn(fill)
                expect(
                    contrast(ink, fill),
                    `${theme} ${level} (${fill}) ringed with ${ink}`,
                ).toBeGreaterThanOrEqual(3)
            }
        }
    })

    it('reaches 3:1 on the colours GitHub itself returns', () => {
        // Counted cells keep GitHub's own colour, and text days are ringed over
        // them too — so the same rule has to hold for colours we do not choose.
        for (const fill of ['#ebedf0', '#9be9a8', '#40c463', '#30a14e', '#216e39']) {
            expect(contrast(inkOn(fill), fill)).toBeGreaterThanOrEqual(3)
        }
    })

    it('cannot be satisfied by one fixed ink, which is the point', () => {
        // Documents the reason for the per-cell choice: the best single ink for
        // the dark ramp still fails its brightest level.
        const ramp = Object.values(PALETTES.dark ?? {})
        const worstWithBlack = Math.min(...ramp.map((fill) => contrast('#000000', fill)))
        const worstWithWhite = Math.min(...ramp.map((fill) => contrast('#ffffff', fill)))
        expect(Math.max(worstWithBlack, worstWithWhite)).toBeLessThan(3)
    })
})
