/**
 * Where a date sits in the year grid (D10).
 *
 * The grid comes from the API when there is a calendar — GitHub's own week
 * boundaries, which is why `first_column_date` is read from the report rather
 * than computed here. A year that starts on a Wednesday still starts its first
 * column on a Sunday, and the cells before 1 January are simply empty.
 *
 * All arithmetic is UTC: a date string is a calendar date, not an instant, so a
 * daylight-saving shift must not be able to move a cell by a day.
 */

import type { GridReport } from '../api/types'

const MS_PER_DAY = 86_400_000

/** Rows, Sunday first — GitHub's layout, and the one D10 fixes. */
export const ROWS = 7

/** Where one day sits, zero-based. */
export interface Cell {
    column: number
    row: number
}

/** A month label and the column it starts at. */
export interface MonthLabel {
    column: number
    label: string
}

const MONTHS = [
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
]

/** Midnight UTC for an ISO date, so differences are whole days. */
export function utc(date: string): number {
    const [year, month, day] = date.split('-')
    return Date.UTC(Number(year ?? 1970), Number(month ?? 1) - 1, Number(day ?? 1))
}

/** Whole days from `from` to `to`. */
export function daysBetween(from: string, to: string): number {
    return Math.round((utc(to) - utc(from)) / MS_PER_DAY)
}

/** The cell a date occupies. */
export function cellOf(date: string, grid: GridReport): Cell {
    const days = daysBetween(grid.first_column_date, date)
    return {
        column: Math.floor(days / ROWS),
        row: ((days % ROWS) + ROWS) % ROWS,
    }
}

/** A date shifted by whole days. */
export function shift(date: string, days: number): string {
    const moved = new Date(utc(date) + days * MS_PER_DAY)
    return moved.toISOString().slice(0, 10)
}

/** The month name of an ISO date. */
export function monthOf(date: string): string {
    return MONTHS[Number(date.slice(5, 7)) - 1] ?? ''
}

/**
 * The month labels, placed so that none overlaps the last.
 *
 * A label needs three columns of room before the next one starts; without that
 * rule February would be drawn on top of January in a 53-column year that begins
 * mid-week.
 */
export function monthLabels(days: readonly string[], grid: GridReport): MonthLabel[] {
    const labels: MonthLabel[] = []
    let lastColumn = -3
    for (const date of days) {
        if (!date.endsWith('-01')) {
            continue
        }
        const { column } = cellOf(date, grid)
        if (column < lastColumn + 3) {
            continue
        }
        labels.push({ column, label: monthOf(date) })
        lastColumn = column
    }
    return labels
}

/** The weekday labels GitHub shows, and the row each belongs to. */
export const WEEKDAYS: readonly { row: number; label: string }[] = [
    { row: 1, label: 'Mon' },
    { row: 3, label: 'Wed' },
    { row: 5, label: 'Fri' },
]
