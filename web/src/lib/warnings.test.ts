/**
 * The warnings list's order and vocabulary.
 *
 * The report emits warnings as it finds them; the page must not. A `critical`
 * below an `info` is the kind of thing a reader skims past, and the whole point
 * of the list is that the worst thing on the page is at the top of it.
 */

import { describe, expect, it } from 'vitest'

import type { WarningReport } from '../api/types'
import { severityCounts, sortedWarnings, warningTitle } from './warnings'

function warning(
    id: string,
    severity: WarningReport['severity'],
    date?: string,
): WarningReport {
    return {
        id,
        severity,
        ...(date === undefined ? {} : { date }),
        message: `${id} happened`,
        depends_on: ['local'],
    }
}

describe('the order warnings are shown in', () => {
    it('puts critical above warning above info', () => {
        const ordered = sortedWarnings([
            warning('stray', 'info', '2027-01-20'),
            warning('ignored_email', 'warning'),
            warning('text_level_lost', 'critical', '2027-01-05'),
        ])
        expect(ordered.map((entry) => entry.severity)).toEqual(['critical', 'warning', 'info'])
    })

    it('keeps the date order within a severity', () => {
        const ordered = sortedWarnings([
            warning('text_level_at_risk', 'warning', '2027-01-20'),
            warning('text_level_at_risk', 'warning', '2027-01-18'),
        ])
        expect(ordered.map((entry) => entry.date)).toEqual(['2027-01-18', '2027-01-20'])
    })

    it('puts a warning about the year as a whole before the dated ones', () => {
        const ordered = sortedWarnings([
            warning('stale_data', 'warning', '2027-01-20'),
            warning('insufficient_data', 'warning'),
        ])
        expect(ordered[0]?.id).toBe('insufficient_data')
    })

    it('does not reorder the caller’s array', () => {
        const input = [warning('stray', 'info'), warning('text_level_lost', 'critical')]
        sortedWarnings(input)
        expect(input[0]?.id).toBe('stray')
    })
})

describe('what a warning is called', () => {
    it('names the ids the report uses', () => {
        expect(warningTitle('text_level_lost')).toBe('A text day lost the top level')
        expect(warningTitle('insufficient_data')).toBe('Too few active days to calibrate')
    })

    it('falls back to the id in words, so a new warning is still readable', () => {
        // A warning this build has never heard of must not vanish: the id is the
        // only thing anyone can act on until it is named.
        expect(warningTitle('some_new_thing')).toBe('some new thing')
    })
})

describe('the count in the heading', () => {
    it('counts each severity', () => {
        expect(
            severityCounts([
                warning('a', 'critical'),
                warning('b', 'warning'),
                warning('c', 'warning'),
                warning('d', 'info'),
            ]),
        ).toEqual({ critical: 1, warning: 2, info: 1 })
    })

    it('is all zeroes for no warnings', () => {
        expect(severityCounts([])).toEqual({ critical: 0, warning: 0, info: 0 })
    })
})
