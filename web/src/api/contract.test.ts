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
import type {
    BreakdownWindow,
    DayByType,
    DayDetail,
    LocalCommit,
    LocalRepo,
    Reconciliation,
    RepoContribution,
    RepoDay,
    SummaryReport,
    TypeCount,
    TypeItem,
    WarningReport,
    YearReport,
} from './types'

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

// --- the day detail --------------------------------------------------------

const COMMIT_KEYS = [
    'sha',
    'authored_at',
    'subject',
    'source_ref',
    'state',
    'eligibility',
    'eligibility_reasons',
    'future',
    'is_merge',
] as const

type CommitKey = (typeof COMMIT_KEYS)[number]
const COMMIT_LIST_IS_COMPLETE: Exclude<keyof LocalCommit, CommitKey> extends never
    ? true
    : never = true
const COMMIT_LIST_IS_KNOWN: Exclude<CommitKey, keyof LocalCommit> extends never ? true : never =
    true

const LOCAL_REPO_KEYS = ['repo', 'commits'] as const

type LocalRepoKey = (typeof LOCAL_REPO_KEYS)[number]
const LOCAL_REPO_LIST_IS_COMPLETE: Exclude<keyof LocalRepo, LocalRepoKey> extends never
    ? true
    : never = true
const LOCAL_REPO_LIST_IS_KNOWN: Exclude<LocalRepoKey, keyof LocalRepo> extends never
    ? true
    : never = true

/**
 * One repository-day.
 *
 * Pinned in full because the day drawer reads every field: an `api_commits` that
 * became a plain number, or a `class` that gained a value, would render as
 * "unknown" at best and as a wrong comparison at worst.
 */
const REPO_DAY_KEYS = [
    'repo',
    'date',
    'local_on_default',
    'api_commits',
    'raw_delta',
    'comparable',
    'blockers',
    'scan',
    'class',
    'reason_hint',
] as const

const REPO_DAY_REQUIRED = [
    'repo',
    'date',
    'local_on_default',
    'comparable',
    'blockers',
    'scan',
    'class',
    'reason_hint',
] as const

type RepoDayKey = (typeof REPO_DAY_KEYS)[number]
const REPO_DAY_LIST_IS_COMPLETE: Exclude<keyof RepoDay, RepoDayKey> extends never
    ? true
    : never = true
const REPO_DAY_LIST_IS_KNOWN: Exclude<RepoDayKey, keyof RepoDay> extends never ? true : never =
    true

// --- the panels' documents -------------------------------------------------

/**
 * The distribution row.
 *
 * `commit_contributions` and `share` are `Stat`s, not numbers: they carry the
 * layer that produced them, and the panel prints that provenance. This list
 * exists because the type once said `number` and the test only pinned the top
 * level of the year report — so the page would have read `undefined` where a
 * count should be, and nothing failed.
 */
const CONTRIBUTION_KEYS = ['repo', 'commit_contributions', 'share', 'api', 'local'] as const
/** The two layer counts are optional; the rest are never omitted. */
const CONTRIBUTION_REQUIRED = ['repo', 'commit_contributions', 'share'] as const

type ContributionKey = (typeof CONTRIBUTION_KEYS)[number]
const CONTRIBUTION_LIST_IS_COMPLETE: Exclude<
    keyof RepoContribution,
    ContributionKey
> extends never
    ? true
    : never = true
const CONTRIBUTION_LIST_IS_KNOWN: Exclude<ContributionKey, keyof RepoContribution> extends never
    ? true
    : never = true

const WARNING_KEYS = [
    'id',
    'severity',
    'date',
    'message',
    'depends_on',
    'stale',
    'local_incomplete',
    'breakdown_incomplete',
] as const
const WARNING_REQUIRED = ['id', 'severity', 'message', 'depends_on'] as const

type WarningKey = (typeof WARNING_KEYS)[number]
const WARNING_LIST_IS_COMPLETE: Exclude<keyof WarningReport, WarningKey> extends never
    ? true
    : never = true
const WARNING_LIST_IS_KNOWN: Exclude<WarningKey, keyof WarningReport> extends never
    ? true
    : never = true

const WINDOW_KEYS = ['from', 'to', 'completeness', 'audit'] as const

const AUDIT_KEYS = [
    'aggregate_commits',
    'aggregate_repos',
    'restricted_contributions',
    'has_restricted',
    'enumerated_commits',
    'enumerated_repos',
    'limits_hit',
    'reason',
] as const
const AUDIT_REQUIRED = [
    'enumerated_commits',
    'enumerated_repos',
    'limits_hit',
    'reason',
] as const

type WindowKey = (typeof WINDOW_KEYS)[number]
const WINDOW_LIST_IS_COMPLETE: Exclude<keyof BreakdownWindow, WindowKey> extends never
    ? true
    : never = true
const WINDOW_LIST_IS_KNOWN: Exclude<WindowKey, keyof BreakdownWindow> extends never
    ? true
    : never = true

type AuditKey = (typeof AUDIT_KEYS)[number]
const AUDIT_LIST_IS_COMPLETE: Exclude<keyof BreakdownWindow['audit'], AuditKey> extends never
    ? true
    : never = true
const AUDIT_LIST_IS_KNOWN: Exclude<AuditKey, keyof BreakdownWindow['audit']> extends never
    ? true
    : never = true

// --- the type breakdown ----------------------------------------------------

/**
 * The per-type itemisation the drawer prints (M7.3).
 *
 * Pinned in full because the drawer reads every field: a `count` that became a
 * `Stat` would render as `undefined`, and a `completeness` the page did not know
 * would silently read as complete — which is the one mistake the model exists to
 * prevent.
 */
const TYPE_COUNT_KEYS = ['kind', 'label', 'count', 'completeness'] as const
const TYPE_ITEM_KEYS = ['kind', 'repo', 'title', 'url'] as const
const BY_TYPE_KEYS = ['counts', 'unattributed', 'items'] as const
/** `unattributed` is absent — never zero — when no honest number exists. */
const BY_TYPE_REQUIRED = ['counts', 'items'] as const

type TypeCountKey = (typeof TYPE_COUNT_KEYS)[number]
const TYPE_COUNT_LIST_IS_COMPLETE: Exclude<keyof TypeCount, TypeCountKey> extends never
    ? true
    : never = true
const TYPE_COUNT_LIST_IS_KNOWN: Exclude<TypeCountKey, keyof TypeCount> extends never
    ? true
    : never = true

type TypeItemKey = (typeof TYPE_ITEM_KEYS)[number]
const TYPE_ITEM_LIST_IS_COMPLETE: Exclude<keyof TypeItem, TypeItemKey> extends never
    ? true
    : never = true
const TYPE_ITEM_LIST_IS_KNOWN: Exclude<TypeItemKey, keyof TypeItem> extends never
    ? true
    : never = true

type ByTypeKey = (typeof BY_TYPE_KEYS)[number]
const BY_TYPE_LIST_IS_COMPLETE: Exclude<keyof DayByType, ByTypeKey> extends never
    ? true
    : never = true
const BY_TYPE_LIST_IS_KNOWN: Exclude<ByTypeKey, keyof DayByType> extends never ? true : never =
    true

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

    it('has a distribution this build can read', () => {
        const report = golden('year_report.json') as YearReport
        for (const row of report.repos_on_text_days) {
            assertKeys(
                `year_report.json contribution ${row.repo}`,
                row,
                CONTRIBUTION_KEYS,
                CONTRIBUTION_REQUIRED,
            )
            // Every figure is a Stat. A bare number here is the drift this test
            // was added for, and it would print as `undefined` on the page.
            for (const key of ['commit_contributions', 'share'] as const) {
                expect(typeof row[key].value, `${row.repo}.${key}.value`).toBe('number')
                expect(typeof row[key].provenance, `${row.repo}.${key}.provenance`).toBe(
                    'string',
                )
            }
            // `api` and `local` are `Option<Stat<u32>>` on the wire and are
            // omitted rather than zeroed when a layer does not cover the
            // repository, so a row may carry neither. Reading one as if it were
            // always there threw inside `StatValue` and left the page blank —
            // which no golden could show, because a golden always has both.
            for (const key of ['api', 'local'] as const) {
                const stat = row[key]
                if (stat === undefined) {
                    continue
                }
                expect(typeof stat.value, `${row.repo}.${key}.value`).toBe('number')
                expect(typeof stat.provenance, `${row.repo}.${key}.provenance`).toBe('string')
            }
        }
    })

    it('has warnings this build can read', () => {
        const report = golden('year_report.json') as YearReport
        for (const warning of report.warnings) {
            assertKeys(
                `year_report.json warning ${warning.id}`,
                warning,
                WARNING_KEYS,
                WARNING_REQUIRED,
            )
            expect(['critical', 'warning', 'info']).toContain(warning.severity)
            expect(Array.isArray(warning.depends_on)).toBe(true)
        }
    })

    it('has a breakdown this build can read', () => {
        const report = golden('year_report.json') as YearReport
        for (const window of report.breakdown.windows) {
            assertKeys(`year_report.json window ${window.from}`, window, WINDOW_KEYS)
            assertKeys(
                `year_report.json window ${window.from} audit`,
                window.audit,
                AUDIT_KEYS,
                AUDIT_REQUIRED,
            )
        }
    })

    it('has a local scan this build can read', () => {
        const report = golden('year_report.json') as YearReport
        expect(typeof report.local_scan.complete).toBe('boolean')
        expect(Array.isArray(report.local_scan.walk_errors)).toBe(true)
        for (const repo of report.local_scan.repos) {
            expect(typeof repo.repo).toBe('string')
            expect(typeof repo.completeness).toBe('string')
            expect(Array.isArray(repo.errors)).toBe(true)
        }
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
                'by_type',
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

    it('carries the type breakdown the drawer prints', () => {
        const detail = golden('day_detail_by_type.json') as DayDetail
        const byType = detail.by_type
        expect(byType, 'the type-rich golden must carry by_type').toBeDefined()
        if (byType === undefined) {
            return
        }

        assertKeys('day_detail_by_type.json by_type', byType, BY_TYPE_KEYS, BY_TYPE_REQUIRED)
        expect(byType.counts.length, 'one row per contribution type').toBe(4)
        for (const row of byType.counts) {
            assertKeys(`day_detail_by_type.json type ${row.kind}`, row, TYPE_COUNT_KEYS)
            expect(typeof row.count).toBe('number')
            expect(typeof row.completeness).toBe('string')
        }

        expect(byType.items.length).toBeGreaterThan(0)
        for (const item of byType.items) {
            assertKeys(`day_detail_by_type.json item ${item.url}`, item, TYPE_ITEM_KEYS)
            // The drawer links only http(s), so anything else would be shown as
            // plain text — worth knowing if it ever happens.
            expect(item.url).toMatch(/^https:\/\//)
        }

        // A remainder is a number or absent, never null: the drawer distinguishes
        // "nothing left over" from "cannot say", and null would erase that.
        if ('unattributed' in byType) {
            expect(typeof byType.unattributed).toBe('number')
        }
    })

    it('carries commits this build can read', () => {
        const detail = golden('day_detail.json') as DayDetail
        expect(detail.local.repos.length).toBeGreaterThan(0)
        for (const repo of detail.local.repos) {
            assertKeys(`day_detail.json repo ${repo.repo}`, repo, LOCAL_REPO_KEYS)
            for (const commit of repo.commits) {
                assertKeys(`day_detail.json commit ${commit.sha}`, commit, COMMIT_KEYS)
                expect(['on_remote_default_branch', 'unpushed', 'pending']).toContain(
                    commit.state,
                )
                expect(['eligible', 'ineligible', 'uncertain']).toContain(commit.eligibility)
                expect(Array.isArray(commit.eligibility_reasons)).toBe(true)
            }
        }
    })

    it('compares a repository-day the way the year view does', () => {
        // The same record in both documents: if one grew a field and the other
        // did not, the drawer and `/api/reconcile` would disagree.
        const detail = golden('day_detail.json') as DayDetail
        for (const entry of detail.reconciliation.repos) {
            assertKeys(
                `day_detail.json comparison ${entry.repo}`,
                entry,
                REPO_DAY_KEYS,
                REPO_DAY_REQUIRED,
            )
            expect(typeof entry.local_on_default.value).toBe('number')
            if (entry.api_commits !== undefined) {
                expect(typeof entry.api_commits.value).toBe('number')
            }
        }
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

    it('lists repository-days the same way the day detail does', () => {
        const document = golden('reconciliation.json') as Reconciliation
        expect(document.repos.length).toBeGreaterThan(0)
        for (const entry of document.repos) {
            assertKeys(
                `reconciliation.json repo ${entry.repo} ${entry.date}`,
                entry,
                REPO_DAY_KEYS,
                REPO_DAY_REQUIRED,
            )
        }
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
        expect([COMMIT_LIST_IS_COMPLETE, COMMIT_LIST_IS_KNOWN]).toEqual([true, true])
        expect([LOCAL_REPO_LIST_IS_COMPLETE, LOCAL_REPO_LIST_IS_KNOWN]).toEqual([true, true])
        expect([REPO_DAY_LIST_IS_COMPLETE, REPO_DAY_LIST_IS_KNOWN]).toEqual([true, true])
        expect([CONTRIBUTION_LIST_IS_COMPLETE, CONTRIBUTION_LIST_IS_KNOWN]).toEqual([
            true,
            true,
        ])
        expect([WARNING_LIST_IS_COMPLETE, WARNING_LIST_IS_KNOWN]).toEqual([true, true])
        expect([WINDOW_LIST_IS_COMPLETE, WINDOW_LIST_IS_KNOWN]).toEqual([true, true])
        expect([AUDIT_LIST_IS_COMPLETE, AUDIT_LIST_IS_KNOWN]).toEqual([true, true])
        expect([TYPE_COUNT_LIST_IS_COMPLETE, TYPE_COUNT_LIST_IS_KNOWN]).toEqual([true, true])
        expect([TYPE_ITEM_LIST_IS_COMPLETE, TYPE_ITEM_LIST_IS_KNOWN]).toEqual([true, true])
        expect([BY_TYPE_LIST_IS_COMPLETE, BY_TYPE_LIST_IS_KNOWN]).toEqual([true, true])
    })
})
