import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { afterEach, describe, expect, it, vi } from 'vitest'

import { App } from './App'
import type { EffectiveConfig, Health } from './api/types'

/** A response with just the parts the client reads. */
function reply(body: unknown, status = 200): Response {
    return {
        ok: status >= 200 && status < 300,
        status,
        text: () => Promise.resolve(JSON.stringify(body)),
    } as unknown as Response
}

/** The golden year report, which is a valid payload by construction. */
function report(): unknown {
    const path = resolve(
        process.cwd(),
        '..',
        'crates/contribmap-core/tests/golden/year_report.json',
    )
    return JSON.parse(readFileSync(path, 'utf8')) as unknown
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
        include: ['unpushed', 'pending'],
        min_fit: 0.6,
        count_merge_commits: true,
    },
    palette: { l0: '#161b22', l1: '#033a16', l2: '#196c2e', l3: '#2ea043', l4: '#56d364' },
    server: { port: 43117 },
}

/** Routes each request to the fixture it belongs to. */
function serveWith(status = 200): void {
    vi.stubGlobal(
        'fetch',
        vi.fn((input: string) => {
            if (input.endsWith('/api/health')) {
                return Promise.resolve(reply(health, status))
            }
            if (input.endsWith('/api/config')) {
                return Promise.resolve(reply(config, status))
            }
            return Promise.resolve(reply(report(), status))
        }),
    )
}

afterEach(() => {
    vi.unstubAllGlobals()
})

describe('without a token', () => {
    it('says where the URL comes from rather than asking for a password', () => {
        render(<App token={null} />)
        expect(
            screen.getByRole('heading', { name: 'No token in this URL' }),
        ).toBeInTheDocument()
        expect(screen.getAllByText(/contribmap serve/).length).toBeGreaterThan(0)
    })

    it('makes no request', () => {
        const fetchMock = vi.fn()
        vi.stubGlobal('fetch', fetchMock)
        render(<App token={null} />)
        expect(fetchMock).not.toHaveBeenCalled()
    })
})

describe('when the server refuses the token', () => {
    it('shows the session-expired screen', async () => {
        serveWith(401)
        render(<App token="stale" />)

        expect(
            await screen.findByRole('heading', { name: 'Session expired' }),
        ).toBeInTheDocument()
        expect(screen.getByText(/Restart/)).toBeInTheDocument()
    })

    it('does not show a report', async () => {
        serveWith(401)
        render(<App token="stale" />)

        await screen.findByRole('heading', { name: 'Session expired' })
        expect(screen.queryByText('still needed')).not.toBeInTheDocument()
    })
})

describe('when the data arrives', () => {
    it('renders the year and the model behind its projections', async () => {
        serveWith()
        render(<App token="good" />)

        expect(await screen.findByRole('heading', { name: 'contribmap' })).toBeInTheDocument()
        expect(screen.getByText('still needed')).toBeInTheDocument()
        // The badge names the model, and says it is an estimate.
        expect(screen.getByTitle(/Projected by .*: historical fit/)).toBeInTheDocument()
    })

    it('sends the token as a bearer header', async () => {
        serveWith()
        const fetchMock = vi.mocked(fetch)
        render(<App token="good" />)

        await screen.findByRole('heading', { name: 'contribmap' })
        const init = fetchMock.mock.calls[0]?.[1]
        const headers = init?.headers as Record<string, string>
        expect(headers['Authorization']).toBe('Bearer good')
    })

    it('switches the theme when asked and remembers it', async () => {
        serveWith()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        const before = document.documentElement.dataset['theme']
        await userEvent.click(screen.getByRole('button', { name: /Switch to/ }))

        await waitFor(() => {
            expect(document.documentElement.dataset['theme']).not.toBe(before)
        })
        expect(window.sessionStorage.getItem('contribmap.theme')).toBe(
            document.documentElement.dataset['theme'],
        )
    })

    it('names the theme toggle by the theme it switches to', async () => {
        serveWith()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        const current = document.documentElement.dataset['theme'] === 'light' ? 'light' : 'dark'
        const next = current === 'dark' ? 'light' : 'dark'
        expect(
            screen.getByRole('button', { name: `Switch to ${next} theme` }),
        ).toHaveAccessibleName(`Switch to ${next} theme`)
    })
})

describe('when the request fails', () => {
    it('shows the message and offers to try again', async () => {
        vi.stubGlobal(
            'fetch',
            vi.fn(() =>
                Promise.resolve(
                    reply(
                        { error: { code: 'internal', message: 'the server fell over' } },
                        500,
                    ),
                ),
            ),
        )
        render(<App token="good" />)

        expect(
            await screen.findByRole('heading', { name: 'The server did not answer' }),
        ).toBeInTheDocument()
        expect(screen.getByText('the server fell over')).toBeInTheDocument()
        expect(screen.getByRole('button', { name: 'try again' })).toBeInTheDocument()
    })

    it('refuses a schema version it does not know', async () => {
        vi.stubGlobal(
            'fetch',
            vi.fn(() => Promise.resolve(reply({ ...health, schema_version: 99 }))),
        )
        render(<App token="good" />)

        expect(
            await screen.findByRole('heading', { name: 'The server did not answer' }),
        ).toBeInTheDocument()
        expect(screen.getByText(/schema_version 99/)).toBeInTheDocument()
    })
})
