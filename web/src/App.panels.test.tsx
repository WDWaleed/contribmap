/**
 * The panels, driven through the whole app.
 *
 * The component tests prove each panel renders a report. This one proves the one
 * thing that only works once they are on the page together: a warning names a
 * day, and clicking it puts the reader on that day's square in the graph — the
 * cursor moved, focus moved, and the roving tabindex following it, so the next
 * Tab continues from there rather than from wherever the page happened to be.
 */

import { render, screen } from '@testing-library/react'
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

function stub() {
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
                return Promise.resolve(reply(golden('day_detail.json')))
            }
            return Promise.resolve(reply(golden('year_report.json')))
        }),
    )
}

beforeEach(() => {
    window.history.replaceState(null, '', '/')
})

afterEach(() => {
    vi.unstubAllGlobals()
})

describe('a warning that names a day', () => {
    it('puts the reader on that day’s square', async () => {
        stub()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        const cell = document.querySelector<SVGGElement>('[data-date="2027-01-20"]')
        expect(cell).not.toBeNull()
        expect(document.activeElement).not.toBe(cell)

        await userEvent.click(
            screen.getAllByRole('button', {
                name: 'Show 2027-01-20 in the graph',
            })[0] as HTMLElement,
        )

        expect(document.activeElement).toBe(cell)
        // The roving tabindex follows the cursor, so Tab continues from here.
        expect(cell?.getAttribute('tabindex')).toBe('0')
    })

    it('moves the cursor, so the arrow keys start from the warning’s day', async () => {
        stub()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        await userEvent.click(
            screen.getAllByRole('button', {
                name: 'Show 2027-01-20 in the graph',
            })[0] as HTMLElement,
        )
        await userEvent.keyboard('{ArrowLeft}')

        expect(document.activeElement?.getAttribute('data-date')).toBe('2027-01-19')
    })
})

describe('the report below the graph', () => {
    it('shows where the year stands', async () => {
        stub()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        expect(screen.getByText('Where the year stands')).toBeInTheDocument()
        expect(screen.getByText('Commit contributions on the text days')).toBeInTheDocument()
    })

    it('keeps the summary when the server refuses an override', async () => {
        // A refusal is about the request, not the page: the panels must still
        // describe the report the server did send.
        vi.stubGlobal(
            'fetch',
            vi.fn((input: string) => {
                if (input.includes('/api/health')) {
                    return Promise.resolve(reply(health))
                }
                if (input.includes('/api/config')) {
                    return Promise.resolve(reply(config))
                }
                if (input.includes('target=')) {
                    return Promise.resolve(
                        reply(
                            {
                                error: {
                                    code: 'unsupported_override',
                                    message: 'this server was started with target 12',
                                },
                            },
                            400,
                        ),
                    )
                }
                return Promise.resolve(reply(golden('year_report.json')))
            }),
        )
        window.history.replaceState(null, '', '/?target=7')

        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        expect(screen.getByRole('status')).toHaveTextContent(
            'this server was started with target 12',
        )
        expect(screen.getByText('Where the year stands')).toBeInTheDocument()
    })
})
