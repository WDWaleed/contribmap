/**
 * The day drawer, driven through the whole app.
 *
 * The component test proves the drawer renders a payload. This one proves the
 * page asks for the right payload at the right time: a click fetches that day,
 * a refusal does not destroy the report, and a refresh does not leave the drawer
 * showing evidence the scan has since replaced.
 */

import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { App } from './App'
import type { EffectiveConfig, Health } from './api/types'

function golden(name: string): unknown {
    const path = resolve(process.cwd(), '..', 'crates/contribmap-core/tests/golden', name)
    return JSON.parse(readFileSync(path, 'utf8')) as unknown
}

function reply(body: unknown, status = 200): Response {
    return {
        ok: status >= 200 && status < 300,
        status,
        text: () => Promise.resolve(JSON.stringify(body)),
    } as unknown as Response
}

const health: Health = {
    version: '0.6.0',
    schema_version: 1,
    source: 'both',
    year: 2027,
    degraded: false,
    startup_error: null,
    uptime_seconds: 12,
}

const config: EffectiveConfig = {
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

let dayCalls: string[] = []

/** Stubs `fetch`; `dayRoute` decides what a day request answers. */
function stub(dayRoute?: (url: string) => Response) {
    dayCalls = []
    vi.stubGlobal(
        'fetch',
        vi.fn((input: string) => {
            if (input.includes('/api/health')) {
                return Promise.resolve(reply(health))
            }
            if (input.includes('/api/config')) {
                return Promise.resolve(reply(config))
            }
            if (input.includes('/api/day/')) {
                dayCalls.push(input)
                return Promise.resolve(
                    dayRoute === undefined ? reply(golden('day_detail.json')) : dayRoute(input),
                )
            }
            if (input.includes('/api/refresh')) {
                return Promise.resolve(
                    reply({
                        schema_version: 1,
                        fetched_at: '2027-01-19T12:00:00Z',
                        requests: 3,
                        stale: false,
                    }),
                )
            }
            return Promise.resolve(reply(golden('year_report.json')))
        }),
    )
}

/** Clicks a cell in the graph. */
async function click(date: string) {
    const cell = document.querySelector(`[data-date="${date}"]`)
    expect(cell, `a cell for ${date}`).not.toBeNull()
    await userEvent.click(cell as Element)
}

beforeEach(() => {
    window.history.replaceState(null, '', '/')
})

afterEach(() => {
    vi.unstubAllGlobals()
})

describe('opening a day', () => {
    it('fetches that day and shows what it holds', async () => {
        stub()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        await click('2027-01-03')

        const drawer = await screen.findByRole('dialog')
        expect(dayCalls.at(-1)).toContain('/api/day/2027-01-03')
        expect(within(drawer).getByRole('heading', { name: '2027-01-03' })).toBeInTheDocument()
        expect(within(drawer).getByText('fix secret-handshake regression')).toBeInTheDocument()
    })

    it('closes on Escape and leaves the report on screen', async () => {
        stub()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        const cell = document.querySelector('[data-date="2027-01-03"]')
        await click('2027-01-03')
        await screen.findByRole('dialog')

        await userEvent.keyboard('{Escape}')

        expect(screen.queryByRole('dialog')).toBeNull()
        expect(screen.getByRole('heading', { name: 'contribmap' })).toBeInTheDocument()
        // Focus goes back to the cell it came from. That cell is an `SVGGElement`,
        // and a restore that only recognised `HTMLElement` left the reader at the
        // top of the page with no way to tell what had happened.
        expect(document.activeElement).toBe(cell)
    })

    it('shows a failed read inside the drawer, not as a broken page', async () => {
        stub(() => reply({ error: { code: 'not_found', message: 'no such day' } }, 404))
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        await click('2027-01-03')

        const drawer = await screen.findByRole('dialog')
        expect(within(drawer).getByRole('alert')).toHaveTextContent('no such day')
        expect(screen.getByRole('heading', { name: 'contribmap' })).toBeInTheDocument()
    })

    it('re-reads the open day after a refresh', async () => {
        stub()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        await click('2027-01-03')
        await screen.findByRole('dialog')
        const before = dayCalls.length

        await userEvent.click(screen.getByRole('button', { name: 'refresh from GitHub' }))

        // The drawer claims to show what the scan can see *now*: leaving it on
        // the pre-refresh evidence would break that in the one case that matters.
        await waitFor(() => {
            expect(dayCalls.length).toBeGreaterThan(before)
        })
        expect(dayCalls.at(-1)).toContain('/api/day/2027-01-03')
    })
})
