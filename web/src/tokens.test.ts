/**
 * The design tokens (docs/ui_overhaul/style_guide.md §2).
 *
 * A token that exists in one theme only, or that is defined but never mapped
 * into Tailwind, fails quietly: the class is generated, the value is empty, and
 * a component looks broken in one theme only. This pins the whole set in both
 * themes and the `@theme inline` mapping that makes `bg-surface-2` mean
 * `var(--surface-2)`.
 */

import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

import { describe, expect, it } from 'vitest'

const CSS = readFileSync(resolve(process.cwd(), 'src', 'index.css'), 'utf8')

/** Every semantic colour token, plus the five level colours. */
const REQUIRED = [
    'canvas',
    'surface',
    'surface-2',
    'surface-3',
    'edge',
    'edge-strong',
    'ink',
    'ink-2',
    'muted',
    'accent',
    'accent-ink',
    'accent-soft',
    'ok',
    'ok-soft',
    'warn',
    'warn-soft',
    'crit',
    'crit-soft',
    'info',
    'info-soft',
    'l0',
    'l1',
    'l2',
    'l3',
    'l4',
] as const

/** The custom properties inside one `[data-theme='…']` block. */
function themeBlock(theme: 'dark' | 'light'): Record<string, string> {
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
        found[name.trim()] = value.trim()
    }
    return found
}

describe('the design tokens', () => {
    for (const theme of ['dark', 'light'] as const) {
        it(`defines every token in the ${theme} theme`, () => {
            const tokens = themeBlock(theme)
            for (const name of REQUIRED) {
                expect(tokens[`--${name}`], `--${name} in the ${theme} theme`).toBeTruthy()
            }
        })
    }

    it('maps every colour token into Tailwind under --color-', () => {
        for (const name of REQUIRED) {
            expect(CSS).toContain(`--color-${name}: var(--${name});`)
        }
    })

    it('keeps the two themes apart where they must differ', () => {
        const dark = themeBlock('dark')
        const light = themeBlock('light')
        for (const name of ['canvas', 'surface', 'ink', 'muted', 'accent'] as const) {
            expect(dark[`--${name}`]).not.toBe(light[`--${name}`])
        }
    })
})
