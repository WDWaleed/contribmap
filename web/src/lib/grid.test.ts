/**
 * The grid arithmetic, against the numbers D10 fixes.
 *
 * The fixture grid starts on Sunday 2026-12-27, so 2027-01-01 is a Friday in the
 * first column and the year's first Sunday — 2027-01-03 — opens the second.
 */

import { describe, expect, it } from 'vitest'

import type { GridReport } from '../api/types'
import { ROWS, cellOf, daysBetween, monthLabels, monthOf, shift, utc } from './grid'

const GRID: GridReport = {
    columns: 53,
    first_column_date: '2026-12-27',
    from_api: true,
}

describe('the year grid', () => {
    it('puts the first Sunday of the year in the second column', () => {
        expect(cellOf('2027-01-03', GRID)).toEqual({ column: 1, row: 0 })
    })

    it('puts 1 January where its weekday falls in the first column', () => {
        // 2026-12-27 is a Sunday, so Friday 2027-01-01 is five rows down.
        expect(cellOf('2027-01-01', GRID)).toEqual({ column: 0, row: 5 })
    })

    it('starts at row zero on the grid’s own first day', () => {
        expect(cellOf(GRID.first_column_date, GRID)).toEqual({ column: 0, row: 0 })
    })

    it('keeps every row inside the seven', () => {
        for (let day = 0; day < 400; day += 1) {
            const { row } = cellOf(shift('2026-12-27', day), GRID)
            expect(row).toBeGreaterThanOrEqual(0)
            expect(row).toBeLessThan(ROWS)
        }
    })

    it('counts whole days, not instants', () => {
        expect(daysBetween('2026-12-27', '2027-01-03')).toBe(7)
        expect(utc('2027-01-03')).toBe(Date.UTC(2027, 0, 3))
    })

    it('shifts across month and year boundaries', () => {
        expect(shift('2027-01-31', 1)).toBe('2027-02-01')
        expect(shift('2027-12-31', 1)).toBe('2028-01-01')
        expect(shift('2027-01-01', -1)).toBe('2026-12-31')
    })

    it('names the month of a date', () => {
        expect(monthOf('2027-03-14')).toBe('Mar')
    })
})

describe('month labels', () => {
    const days = Array.from({ length: 365 }, (_, index) => shift('2027-01-01', index))

    it('labels every month once, at its first day', () => {
        const labels = monthLabels(days, GRID)
        expect(labels.map((label) => label.label)).toEqual([
            'Jan',
            'Feb',
            'Mar',
            'Apr',
            'May',
            'Jun',
            'Jul',
            'Aug',
            'Sep',
            'Oct',
            'Nov',
            'Dec',
        ])
    })

    it('leaves three columns between labels so none overlaps', () => {
        const labels = monthLabels(days, GRID)
        for (let index = 1; index < labels.length; index += 1) {
            const previous = labels[index - 1]?.column ?? 0
            const current = labels[index]?.column ?? 0
            expect(current - previous).toBeGreaterThanOrEqual(3)
        }
    })

    it('drops a repeated label rather than drawing it twice', () => {
        // Real months are four columns apart, so the spacing rule only bites on
        // a malformed report — a day list that repeats a month's first.
        const grid: GridReport = {
            columns: 53,
            first_column_date: '2027-01-01',
            from_api: false,
        }
        const labels = monthLabels(['2027-01-01', '2027-01-01'], grid)
        expect(labels).toHaveLength(1)
    })
})
