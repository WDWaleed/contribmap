/**
 * The URL is the state, so it has to survive a round trip.
 *
 * A shared link is the reason this exists: whatever the reader set has to be
 * recoverable from the address bar alone, and nothing in it may identify them.
 */

import { describe, expect, it } from 'vitest'

import type { EffectiveConfig } from '../api/types'
import { DEFAULT_VIEW, apiQuery, effective, parseView, viewQuery, type ViewState } from './view'

const CONFIG: EffectiveConfig = {
    schema_version: 1,
    source: 'both',
    year: 2027,
    target: 12,
    redact: false,
    projection: {
        model: 'active_day_quartiles',
        include: ['unpushed', 'pending', 'unreflected_future'],
        min_fit: 0.6,
        count_merge_commits: true,
    },
    palette: { l0: '#161b22', l1: '#033a16', l2: '#196c2e', l3: '#2ea043', l4: '#56d364' },
    server: { port: 43117 },
}

describe('reading the view out of a URL', () => {
    it('falls back to the default when there is nothing to read', () => {
        expect(parseView('')).toEqual(DEFAULT_VIEW)
    })

    it('ignores values it cannot use rather than failing', () => {
        const view = parseView('?mode=sideways&target=abc&year=12&source=cloud')
        expect(view.mode).toBe(DEFAULT_VIEW.mode)
        expect(view.overrides).toEqual({})
    })

    it('reads every setting it knows', () => {
        const view = parseView(
            '?mode=diff&letters=1&target=7&source=local&include=unpushed,pending&merges=0&model=quarters_of_max&year=2028',
        )
        expect(view).toEqual({
            mode: 'diff',
            letters: true,
            overrides: {
                target: 7,
                source: 'local',
                include: ['unpushed', 'pending'],
                merges: false,
                model: 'quarters_of_max',
                year: 2028,
            },
        })
    })

    it('drops include terms it does not know', () => {
        expect(parseView('?include=unpushed,nonsense').overrides.include).toEqual(['unpushed'])
    })

    it('refuses a target below one', () => {
        expect(parseView('?target=0').overrides.target).toBeUndefined()
    })
})

describe('writing the view into a URL', () => {
    it('writes nothing for the default', () => {
        expect(viewQuery(DEFAULT_VIEW)).toBe('')
    })

    it('round-trips everything it can carry', () => {
        const view: ViewState = {
            mode: 'plan',
            letters: true,
            overrides: {
                target: 7,
                source: 'github',
                include: ['unpushed', 'unreflected_future'],
                merges: false,
                model: 'quarters_of_max',
                year: 2028,
            },
        }
        expect(parseView(viewQuery(view))).toEqual(view)
    })

    it('never carries a token', () => {
        const query = viewQuery({ ...DEFAULT_VIEW, overrides: { target: 7 } })
        // The token lives in the fragment; the query is what gets shared.
        expect(query).not.toMatch(/token/i)
        expect(query).not.toMatch(/[?&]t=/)
    })
})

describe('spelling the same request for the API', () => {
    it('uses the server’s own words', () => {
        expect(
            apiQuery({
                target: 7,
                source: 'local',
                include: ['unpushed', 'pending'],
                merges: false,
                model: 'quarters_of_max',
                year: 2028,
            }),
        ).toEqual({
            target: '7',
            source: 'local',
            include: 'unpushed,pending',
            merges: 'false',
            model: 'quarters_of_max',
            year: '2028',
        })
    })

    it('sends nothing when nothing was asked', () => {
        expect(apiQuery({})).toEqual({})
    })
})

describe('what the controls show', () => {
    it('uses the server’s value until an override is set', () => {
        expect(effective(DEFAULT_VIEW, CONFIG)).toEqual({
            target: 12,
            source: 'both',
            include: ['unpushed', 'pending', 'unreflected_future'],
            merges: true,
            model: 'active_day_quartiles',
            year: 2027,
        })
    })

    it('prefers the override once there is one', () => {
        const view: ViewState = { ...DEFAULT_VIEW, overrides: { target: 7 } }
        expect(effective(view, CONFIG).target).toBe(7)
        expect(effective(view, CONFIG).source).toBe('both')
    })
})
