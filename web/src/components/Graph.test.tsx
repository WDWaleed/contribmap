/**
 * The graph, against the golden year.
 *
 * The fixture is the one the Rust contract test pins, so these assertions are
 * about real output rather than a hand-built object that could drift from it.
 */

import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

import { fireEvent, render } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'

import type { EffectiveConfig, YearReport } from '../api/types'
import { Graph } from './Graph'

const GOLDEN = resolve(
    process.cwd(),
    '..',
    'crates/contribmap-core/tests/golden',
    'year_report.json',
)
const REPORT = JSON.parse(readFileSync(GOLDEN, 'utf8')) as YearReport

const PALETTE: EffectiveConfig['palette'] = {
    l0: '#161b22',
    l1: '#033a16',
    l2: '#196c2e',
    l3: '#2ea043',
    l4: '#56d364',
}

/** Geometry constants the component uses, repeated so a change is visible here. */
const LEFT = 30
const TOP = 18
const STEP = 15

function draw(overrides: Partial<Parameters<typeof Graph>[0]> = {}) {
    return render(
        <Graph
            report={REPORT}
            palette={PALETTE}
            mode="projected"
            showLetters={false}
            {...overrides}
        />,
    )
}

function cell(container: HTMLElement, date: string): SVGGElement {
    const found = container.querySelector<SVGGElement>(`[data-date="${date}"]`)
    if (found === null) {
        throw new Error(`no cell for ${date}`)
    }
    return found
}

function box(container: HTMLElement, date: string): { x: number; y: number } {
    const rect = cell(container, date).querySelector('rect')
    return {
        x: Number(rect?.getAttribute('x')),
        y: Number(rect?.getAttribute('y')),
    }
}

describe('the year graph', () => {
    it('draws one cell per day', () => {
        const { container } = draw()
        expect(container.querySelectorAll('[data-date]')).toHaveLength(365)
    })

    it('places 2027-01-03 in the second column of the first row', () => {
        const { container } = draw()
        expect(box(container, '2027-01-03')).toEqual({
            x: LEFT + 1 * STEP,
            y: TOP + 0 * STEP,
        })
    })

    it('places 2027-01-01 on the Friday row of the first column', () => {
        const { container } = draw()
        expect(box(container, '2027-01-01')).toEqual({
            x: LEFT,
            y: TOP + 5 * STEP,
        })
    })

    it('keeps the colour GitHub returned for a counted day', () => {
        // §0 rule 11: a counted cell is never repainted with a palette colour.
        const { container } = draw()
        const rect = cell(container, '2027-01-03').querySelector('rect')
        expect(rect?.getAttribute('fill')).toBe('#40c463')
    })

    it('rings a text day', () => {
        const { container } = draw()
        const rect = cell(container, '2027-01-03').querySelector('rect')
        expect(rect?.getAttribute('stroke-width')).toBe('2')
        expect(rect?.getAttribute('stroke')).toMatch(/^#[0-9a-f]{6}$/)
    })

    it('leaves an ordinary day unringed', () => {
        const { container } = draw()
        const rect = cell(container, '2027-02-15').querySelector('rect')
        expect(rect?.getAttribute('stroke-width')).toBe('0')
    })

    it('hatches a projected day that disagrees with GitHub', () => {
        // 2027-01-04: 5 counted, 6 projected.
        const { container } = draw()
        expect(cell(container, '2027-01-04').querySelector('[data-hatch]')).not.toBeNull()
    })

    it('does not hatch a day where the projection agrees', () => {
        const { container } = draw()
        expect(cell(container, '2027-01-03').querySelector('[data-hatch]')).toBeNull()
    })

    it('never hatches in actual mode', () => {
        const { container } = draw({ mode: 'actual' })
        expect(container.querySelectorAll('[data-hatch]')).toHaveLength(0)
    })

    it('marks a future-dated commit with a corner dot', () => {
        const { container } = draw()
        expect(cell(container, '2027-01-20').querySelector('[data-future]')).not.toBeNull()
        expect(cell(container, '2027-01-04').querySelector('[data-future]')).toBeNull()
    })

    it('names the provenance of a projected cell', () => {
        const { container } = draw()
        const label = cell(container, '2027-01-04').getAttribute('aria-label') ?? ''
        expect(label).toContain('contributions (GitHub)')
        expect(label).toContain('6 projected')
        expect(label).toContain('projected, active_day_quartiles')
    })

    it('names a counted cell as counted', () => {
        const { container } = draw()
        const label = cell(container, '2027-01-03').getAttribute('aria-label') ?? ''
        expect(label).toContain('11 contributions (GitHub)')
        expect(label).toContain('text day missing')
    })

    it('draws letters on text days only when asked', () => {
        const plain = draw()
        expect(plain.container.querySelectorAll('text').length).toBeGreaterThan(0)
        const letters = draw({ showLetters: true })
        expect(cell(letters.container, '2027-01-03').querySelector('text')?.textContent).toBe(
            'T',
        )
    })

    it('has no motion to reduce', () => {
        // The graph animates nothing, so `prefers-reduced-motion` needs no branch.
        const { container } = draw()
        expect(container.querySelectorAll('animate, animateTransform')).toHaveLength(0)
    })
})

describe('keyboard navigation', () => {
    it('starts on the first text day', () => {
        const { container } = draw()
        expect(cell(container, '2027-01-03').getAttribute('tabindex')).toBe('0')
        expect(cell(container, '2027-01-04').getAttribute('tabindex')).toBe('-1')
    })

    it('moves one day right and left', () => {
        const { container } = draw()
        fireEvent.keyDown(cell(container, '2027-01-03'), { key: 'ArrowRight' })
        expect(cell(container, '2027-01-04').getAttribute('tabindex')).toBe('0')

        fireEvent.keyDown(cell(container, '2027-01-04'), { key: 'ArrowLeft' })
        expect(cell(container, '2027-01-03').getAttribute('tabindex')).toBe('0')
    })

    it('moves a week down and up', () => {
        const { container } = draw()
        fireEvent.keyDown(cell(container, '2027-01-03'), { key: 'ArrowDown' })
        expect(cell(container, '2027-01-10').getAttribute('tabindex')).toBe('0')
    })

    it('stays put at the edge of the year', () => {
        const { container } = draw()
        fireEvent.keyDown(cell(container, '2027-01-03'), { key: 'Home' })
        expect(cell(container, '2027-01-01').getAttribute('tabindex')).toBe('0')

        // There is no 2026-12-31 in the report, so the cursor cannot leave it.
        fireEvent.keyDown(cell(container, '2027-01-01'), { key: 'ArrowLeft' })
        expect(cell(container, '2027-01-01').getAttribute('tabindex')).toBe('0')
    })

    it('opens a day on Enter and on Space', () => {
        const onOpenDay = vi.fn()
        const { container } = draw({ onOpenDay })
        fireEvent.keyDown(cell(container, '2027-01-03'), { key: 'Enter' })
        expect(onOpenDay).toHaveBeenCalledWith('2027-01-03')
        fireEvent.keyDown(cell(container, '2027-01-10'), { key: ' ' })
        expect(onOpenDay).toHaveBeenCalledWith('2027-01-10')
    })

    it('opens a day on click', () => {
        const onOpenDay = vi.fn()
        const { container } = draw({ onOpenDay })
        fireEvent.click(cell(container, '2027-01-05'))
        expect(onOpenDay).toHaveBeenCalledWith('2027-01-05')
    })
})
