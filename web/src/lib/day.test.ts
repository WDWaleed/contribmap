/**
 * Turning a day's tokens into sentences.
 *
 * The one rule under test is that a token this build does not recognise comes
 * out as itself. Inventing a sentence for `some_new_reason` would be the tool
 * confidently explaining something it has never seen.
 */

import { describe, expect, it } from 'vitest'

import type { LocalCommit, RepoDay, Stat } from '../api/types'
import {
    blockerOf,
    clockOf,
    eligibilityTitle,
    hintOf,
    reasonOf,
    reconciliationLine,
    shortSha,
} from './day'

/** A number with its provenance. */
function stat(value: number): Stat<number> {
    return { value, provenance: 'local' }
}

/** A commit with nothing interesting about it. */
const COMMIT: LocalCommit = {
    sha: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
    authored_at: '2027-01-03T10:15:00+05:30',
    subject: 'fix the handshake',
    source_ref: 'main',
    state: 'on_remote_default_branch',
    eligibility: 'eligible',
    eligibility_reasons: ['owner'],
    future: false,
    is_merge: false,
}

/** A repository-day, compared. */
function repo(overrides: Partial<RepoDay> = {}): RepoDay {
    return {
        repo: 'acme/alpha',
        date: '2027-01-03',
        local_on_default: stat(1),
        api_commits: { value: 3, provenance: 'github' },
        raw_delta: { value: -2, provenance: 'derived' },
        comparable: true,
        blockers: [],
        scan: 'complete',
        class: 'api_higher',
        reason_hint: ['clone_behind_or_history_rewritten'],
        ...overrides,
    }
}

describe('the clock a commit was authored at', () => {
    it('keeps the offset it was written in', () => {
        expect(clockOf('2027-01-03T10:15:00+05:30')).toEqual({
            time: '10:15',
            offset: 'UTC+05:30',
        })
    })

    it('names UTC as UTC rather than as +00:00', () => {
        expect(clockOf('2027-01-03T00:05:00Z')).toEqual({ time: '00:05', offset: 'UTC' })
    })

    it('keeps a negative offset negative', () => {
        // 23:40 in -08:00 is the next UTC day, which is why the offset is shown.
        expect(clockOf('2027-01-03T23:40:00-08:00')).toEqual({
            time: '23:40',
            offset: 'UTC-08:00',
        })
    })

    it('shows an unreadable timestamp as itself', () => {
        expect(clockOf('not a timestamp')).toEqual({ time: 'not a timestamp', offset: '' })
    })
})

describe('a SHA', () => {
    it('is abbreviated the way git abbreviates it', () => {
        expect(shortSha('0123456789abcdef0123456789abcdef01234567')).toBe('0123456')
    })
})

describe('a verdict and its evidence', () => {
    it('lists the reasons next to the verdict', () => {
        expect(eligibilityTitle(COMMIT)).toBe('counts: you own it')
    })

    it('says so when no reason was recorded', () => {
        expect(eligibilityTitle({ ...COMMIT, eligibility: 'uncertain', eligibility_reasons: [] })).toBe(
            'counted as uncertain: no reason recorded',
        )
    })

    it('lists several reasons', () => {
        expect(
            eligibilityTitle({
                ...COMMIT,
                eligibility: 'ineligible',
                eligibility_reasons: ['fork', 'email_not_linked'],
            }),
        ).toBe('does not count: it is a fork; its author address is not linked to your account')
    })
})

describe('the token vocabulary', () => {
    it('turns a known reason into evidence', () => {
        expect(reasonOf('org_member')).toBe('you are a member of the owning organisation')
    })

    it('shows an unknown token as itself', () => {
        expect(reasonOf('a_reason_from_the_future')).toBe('a reason from the future')
    })

    it('turns a known blocker into a sentence', () => {
        expect(blockerOf('scan_incomplete')).toBe('the clone scan was incomplete')
    })

    it('turns a known hint into a sentence', () => {
        expect(hintOf('day_boundary')).toBe(
            'a commit was authored on a different date in its own offset',
        )
    })
})

describe('a like-for-like comparison', () => {
    it('names which side is higher', () => {
        expect(reconciliationLine(repo())).toBe('local 1 · API 3 · API 2 higher')
    })

    it('says equal when the two agree', () => {
        expect(
            reconciliationLine(
                repo({
                    local_on_default: stat(2),
                    api_commits: { value: 2, provenance: 'github' },
                    raw_delta: { value: 0, provenance: 'derived' },
                    class: 'equal',
                }),
            ),
        ).toBe('local 2 · API 2 · equal')
    })

    it('says local higher when the clone holds more', () => {
        expect(
            reconciliationLine(
                repo({ raw_delta: { value: 4, provenance: 'derived' }, class: 'local_higher' }),
            ),
        ).toBe('local 1 · API 3 · local 4 higher')
    })

    it('reports an incomparable repository as unknown, with its blockers', () => {
        // Never as zero: a difference the tool cannot see is not a difference of
        // zero (D13).
        const entry = repo({
            comparable: false,
            blockers: ['breakdown_incomplete', 'identity_unknown'],
            class: 'unknown',
            reason_hint: [],
        })
        // The server omits what it does not know rather than writing `null`.
        delete entry.api_commits
        delete entry.raw_delta

        expect(reconciliationLine(entry)).toBe(
            'local 1 · API unknown — the API breakdown does not cover this day; ' +
                'the viewer identity is unknown',
        )
    })

    it('still says unknown when no blocker was named', () => {
        const entry = repo({ comparable: false, blockers: [] })
        delete entry.api_commits
        delete entry.raw_delta

        expect(reconciliationLine(entry)).toBe(
            'local 1 · API unknown — the two counts are not comparable',
        )
    })
})
