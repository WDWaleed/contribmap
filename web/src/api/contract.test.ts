/**
 * The contract test: the Rust goldens against the TypeScript types.
 *
 * The goldens in `crates/contribmap-core/tests/golden/` are what the Rust suite
 * compares its own output to, byte for byte. Reading the same files here means
 * the page and the report cannot drift apart without a test failing: a field the
 * server renames is a field this build still expects, and a field it adds is one
 * this build has never heard of.
 *
 * The key lists below are tied to the interfaces in `types.ts` at *compile*
 * time — the two `const` assertions after each list are the tie — so adding a
 * field to `YearReport` without adding it here fails `tsc`, and adding it here
 * without adding it to the interface fails too.
 */

import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

import { describe, expect, it } from 'vitest'

import { SCHEMA_VERSION, SchemaVersionError, assertKeys, assertSchemaVersion } from './contract'
import type { DayDetail, Reconciliation, SummaryReport, YearReport } from './types'

/**
 * A golden, parsed.
 *
 * Resolved from the working directory rather than from `import.meta.url`: the
 * test runner rewrites module URLs to its own `/@fs/` form, which is not a path
 * the filesystem knows. `npm test` runs with `web/` as the directory.
 */
function golden(name: string): unknown {
    const path = resolve(process.cwd(), '..', 'crates/contribmap-core/tests/golden', name)
    return JSON.parse(readFileSync(path, 'utf8')) as unknown
}

// --- the year report -------------------------------------------------------

const YEAR_KEYS = [
    'schema_version',
    'year',
    'source',
    'generated_at',
    'actual_fetched_at',
    'stale',
    'viewer',
    'breakdown',
    'local_scan',
    'grid',
    'model',
    'target',
    'days',
    'summary',
    'repos_on_text_days',
    'warnings',
    'not_cloned',
    'ignored',
    'scan_errors',
] as const

type YearKey = (typeof YEAR_KEYS)[number]
/** Fails to compile when `YearReport` has a field this list does not. */
const YEAR_LIST_IS_COMPLETE: Exclude<keyof YearReport, YearKey> extends never ? true : never =
    true
/** Fails to compile when this list has a field `YearReport` does not. */
const YEAR_LIST_IS_KNOWN: Exclude<YearKey, keyof YearReport> extends never ? true : never = true

const SUMMARY_KEYS = [
    'text_days_total',
    'text_days_met',
    'text_days_short',
    'shortfall',
    'stray_days',
    'latest_text_day_with_contributions',
    'next_text_day_needing_contributions',
] as const

const SUMMARY_REQUIRED = [
    'text_days_total',
    'text_days_met',
    'text_days_short',
    'shortfall',
    'stray_days',
] as const

type SummaryKey = (typeof SUMMARY_KEYS)[number]
const SUMMARY_LIST_IS_COMPLETE: Exclude<keyof SummaryReport, SummaryKey> extends never
    ? true
    : never = true
const SUMMARY_LIST_IS_KNOWN: Exclude<SummaryKey, keyof SummaryReport> extends never
    ? true
    : never = true

const DAY_KEYS = [
    'date',
    'role',
    'actual',
    'api_commits',
    'not_itemised',
    'local',
    'projected',
    'target_status',
    'level_status',
    'warnings',
] as const

const DAY_REQUIRED = ['date', 'role', 'local', 'projected', 'level_status', 'warnings'] as const

// --- the tests -------------------------------------------------------------

describe('the year report', () => {
    it('is the version this build understands', () => {
        assertSchemaVersion('year_report.json', golden('year_report.json'))
    })

    it('has exactly the fields the TypeScript type declares', () => {
        const report = golden('year_report.json') as object
        assertKeys('year_report.json', report, YEAR_KEYS)
    })

    it('has a summary this build can read', () => {
        const report = golden('year_report.json') as YearReport
        assertKeys('year_report.json summary', report.summary, SUMMARY_KEYS, SUMMARY_REQUIRED)
        for (const key of SUMMARY_REQUIRED) {
            const stat = report.summary[key]
            expect(typeof stat.value, `${key}.value`).toBe('number')
            expect(typeof stat.provenance, `${key}.provenance`).toBe('string')
        }
    })

    it('has days this build can read', () => {
        const report = golden('year_report.json') as YearReport
        expect(report.days.length).toBeGreaterThan(0)
        for (const day of report.days) {
            assertKeys(`year_report.json day ${day.date}`, day, DAY_KEYS, DAY_REQUIRED)
            expect(['text', 'background', 'unplanned']).toContain(day.role)
            if (day.actual !== undefined) {
                expect(typeof day.actual.count).toBe('number')
                expect(day.actual.color).toMatch(/^#[0-9a-f]{6}$/i)
                expect(day.actual.provenance).toBe('github')
            }
            expect(day.local.provenance).toBe('local')
            expect(day.projected.provenance).toBe('projection')
        }
    })

    it('lays the year out in a grid this build can draw', () => {
        const report = golden('year_report.json') as YearReport
        expect(report.grid.columns).toBeGreaterThanOrEqual(53)
        expect(report.grid.first_column_date).toMatch(/^\d{4}-\d{2}-\d{2}$/)
        expect(typeof report.grid.from_api).toBe('boolean')
    })
})

describe('the day detail', () => {
    it('is the version this build understands', () => {
        assertSchemaVersion('day_detail.json', golden('day_detail.json'))
    })

    it('has the fields the type declares', () => {
        const detail = golden('day_detail.json') as DayDetail
        assertKeys(
            'day_detail.json',
            detail,
            [
                'schema_version',
                'date',
                'role',
                'actual',
                'api_commits',
                'not_itemised',
                'repos_api',
                'local',
                'projected',
                'reconciliation',
            ],
            [
                'schema_version',
                'date',
                'role',
                'repos_api',
                'local',
                'projected',
                'reconciliation',
            ],
        )
    })
})

describe('the reconciliation', () => {
    it('is the version this build understands', () => {
        assertSchemaVersion('reconciliation.json', golden('reconciliation.json'))
    })

    it('carries totals this build can read', () => {
        const document = golden('reconciliation.json') as Reconciliation
        assertKeys(
            'reconciliation.json',
            document,
            ['schema_version', 'totals', 'counts', 'day_boundary', 'repos', 'note'],
            ['schema_version', 'totals', 'counts', 'day_boundary', 'repos'],
        )
        expect(typeof document.totals.actual.value).toBe('number')
        expect(typeof document.counts.api_higher.value).toBe('number')
    })
})

describe('the contract itself', () => {
    it('refuses a version it does not know', () => {
        expect(() => assertSchemaVersion('payload', { schema_version: 2 })).toThrow(
            SchemaVersionError,
        )
    })

    it('refuses a missing version', () => {
        expect(() => assertSchemaVersion('payload', {})).toThrow(SchemaVersionError)
    })

    it('refuses a field the contract does not have', () => {
        expect(() => assertKeys('payload', { a: 1, b: 2 }, ['a'])).toThrow(/unexpected field b/)
    })

    it('refuses a missing required field', () => {
        expect(() => assertKeys('payload', { a: 1 }, ['a', 'b'], ['a', 'b'])).toThrow(
            /missing field b/,
        )
    })

    it('accepts an optional field being absent', () => {
        expect(() => assertKeys('payload', { a: 1 }, ['a', 'b'], ['a'])).not.toThrow()
    })

    it('agrees with the constant it exports', () => {
        expect(SCHEMA_VERSION).toBe(1)
    })

    it('keeps the compile-time ties alive', () => {
        // Referenced so `noUnusedLocals` is satisfied; the assertions did their work
        // at compile time.
        expect([YEAR_LIST_IS_COMPLETE, YEAR_LIST_IS_KNOWN]).toEqual([true, true])
        expect([SUMMARY_LIST_IS_COMPLETE, SUMMARY_LIST_IS_KNOWN]).toEqual([true, true])
    })
})
