/**
 * The ramp, and the one place it is written twice.
 *
 * The dark ramp comes from the configuration and needs no test. The light ramp
 * is a constant in `palette.ts` *and* a block of custom properties in
 * `index.css`, because the stylesheet cannot be read at build time and the graph
 * needs real hex values to work out which ink a cell's ring should be. So the
 * duplication is pinned here rather than trusted: if someone re-themes the light
 * page, this fails instead of the graph quietly disagreeing with the legend.
 */

import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

import { describe, expect, it } from 'vitest'

import { LIGHT_RAMP, colourOf, levelVariable, rampFor } from './palette'

const CSS = readFileSync(resolve(process.cwd(), 'src', 'index.css'), 'utf8')

/** The custom properties inside one `[data-theme='…']` block. */
function themeBlock(theme: 'light' | 'dark'): Record<string, string> {
    const start = CSS.indexOf(`[data-theme='${theme}']`)
    if (start === -1) {
        throw new Error(`index.css has no [data-theme='${theme}'] block`)
    }
    const open = CSS.indexOf('{', start)
    const close = CSS.indexOf('}', open)
    const body = CSS.slice(open + 1, close)

    const found: Record<string, string> = {}
    for (const line of body.split(';')) {
        const [name, value] = line.split(':')
        if (name === undefined || value === undefined) {
            continue
        }
        const key = name.trim()
        if (key.startsWith('--l')) {
            found[key] = value.trim()
        }
    }
    return found
}

const DARK_RAMP = {
    l0: '#161b22',
    l1: '#033a16',
    l2: '#196c2e',
    l3: '#2ea043',
    l4: '#56d364',
}

describe('the light ramp', () => {
    it('matches the light theme in the stylesheet', () => {
        const css = themeBlock('light')
        expect(css).toEqual({
            '--l0': LIGHT_RAMP.l0,
            '--l1': LIGHT_RAMP.l1,
            '--l2': LIGHT_RAMP.l2,
            '--l3': LIGHT_RAMP.l3,
            '--l4': LIGHT_RAMP.l4,
        })
    })

    it('is the only ramp that differs from the dark one', () => {
        // A reminder of why two ramps exist at all: the light end of each is
        // near-white and the dark end near-black, so one cannot serve both.
        expect(LIGHT_RAMP.l0).not.toBe(DARK_RAMP.l0)
        expect(themeBlock('dark')).toEqual({
            '--l0': DARK_RAMP.l0,
            '--l1': DARK_RAMP.l1,
            '--l2': DARK_RAMP.l2,
            '--l3': DARK_RAMP.l3,
            '--l4': DARK_RAMP.l4,
        })
    })
})

describe('choosing a ramp', () => {
    it('uses the configured palette in dark mode', () => {
        expect(rampFor('dark', DARK_RAMP)).toBe(DARK_RAMP)
    })

    it('uses the fixed light ramp in light mode', () => {
        expect(rampFor('light', DARK_RAMP)).toBe(LIGHT_RAMP)
    })
})

describe('a level as a colour', () => {
    it('maps each index to its entry', () => {
        expect(colourOf(DARK_RAMP, 0)).toBe(DARK_RAMP.l0)
        expect(colourOf(DARK_RAMP, 4)).toBe(DARK_RAMP.l4)
    })

    it('clamps what the ramp cannot show', () => {
        expect(colourOf(DARK_RAMP, -3)).toBe(DARK_RAMP.l0)
        expect(colourOf(DARK_RAMP, 9)).toBe(DARK_RAMP.l4)
    })

    it('names the stylesheet variable the drawer uses', () => {
        expect(levelVariable(3)).toBe('var(--l3)')
        expect(levelVariable(7)).toBe('var(--l4)')
    })
})
