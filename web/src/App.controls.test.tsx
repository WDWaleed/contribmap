/**
 * The controls, driven through the whole app.
 *
 * The distinction being tested is the one the design rests on: `mode` is a
 * drawing hint that costs no request, and an override is a *request* the server
 * may refuse. A control that looked like it worked when it had been refused
 * would be worse than no control at all.
 */

import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { App } from './App'
import type { EffectiveConfig, Health } from './api/types'

function reply(body: unknown, status = 200): Response {
    return {
        ok: status >= 200 && status < 300,
        status,
        text: () => Promise.resolve(JSON.stringify(body)),
    } as unknown as Response
}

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
        include: ['unpushed', 'pending', 'unreflected_future'],
        min_fit: 0.6,
        count_merge_commits: true,
    },
    palette: { l0: '#161b22', l1: '#033a16', l2: '#196c2e', l3: '#2ea043', l4: '#56d364' },
    server: { port: 43117 },
}

const REFUSAL = {
    error: {
        code: 'unsupported_override',
        message:
            '`target=7` differs from the configuration this server loaded; ' +
            'start it again with the setting you want',
    },
}

/** One recorded request. */
interface Call {
    url: string
    signal: AbortSignal | null
}

let calls: Call[] = []
let releaseRefresh: () => void = () => {}

/** Stubs `fetch`, letting a test decide what the year route does. */
function stub(yearRoute?: (url: string) => Promise<Response>) {
    calls = []
    vi.stubGlobal(
        'fetch',
        vi.fn((input: string, init?: RequestInit) => {
            calls.push({ url: input, signal: init?.signal ?? null })
            if (input.includes('/api/health')) {
                return Promise.resolve(reply(health))
            }
            if (input.includes('/api/config')) {
                return Promise.resolve(reply(config))
            }
            if (input.includes('/api/refresh')) {
                return new Promise<Response>((resolveRefresh) => {
                    releaseRefresh = () => {
                        resolveRefresh(
                            reply({
                                schema_version: 1,
                                fetched_at: '2027-01-19T12:00:00Z',
                                requests: 4,
                                stale: false,
                            }),
                        )
                    }
                })
            }
            if (input.includes('/api/rescan')) {
                return Promise.resolve(
                    reply({ schema_version: 1, scanned: 3, errors: 0, duration_ms: 12 }),
                )
            }
            return yearRoute === undefined ? Promise.resolve(reply(report())) : yearRoute(input)
        }),
    )
}

function yearCalls(): Call[] {
    return calls.filter((call) => call.url.includes('/api/year'))
}

beforeEach(() => {
    window.history.replaceState(null, '', '/')
})

afterEach(() => {
    vi.unstubAllGlobals()
})

describe('view mode', () => {
    it('changes the drawing without asking the server again', async () => {
        stub()
        const { container } = render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        // The golden has one day where the projection disagrees with GitHub.
        expect(container.querySelectorAll('[data-hatch]').length).toBeGreaterThan(0)
        const before = yearCalls().length

        await userEvent.click(screen.getByRole('button', { name: 'actual' }))

        expect(container.querySelectorAll('[data-hatch]')).toHaveLength(0)
        expect(yearCalls()).toHaveLength(before)
        expect(window.location.search).toContain('mode=actual')
    })

    it('survives a reload, because it is in the URL', async () => {
        window.history.replaceState(null, '', '/?mode=plan')
        stub()
        render(<App token="good" />)

        const button = await screen.findByRole('button', { name: 'plan' })
        expect(button.getAttribute('aria-pressed')).toBe('true')
    })
})

describe('overrides', () => {
    it('asks the server for the new target', async () => {
        stub()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        await userEvent.click(screen.getByRole('button', { name: '7' }))

        await waitFor(() => {
            expect(yearCalls().at(-1)?.url).toContain('target=7')
        })
        expect(window.location.search).toContain('target=7')
    })

    it('says so when the server refuses, and keeps the report', async () => {
        stub((url) =>
            url.includes('target=7')
                ? Promise.resolve(reply(REFUSAL, 400))
                : Promise.resolve(reply(report())),
        )
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        await userEvent.click(screen.getByRole('button', { name: '7' }))

        expect(await screen.findByRole('status')).toHaveTextContent(
            'differs from the configuration this server loaded',
        )
        // The page is still the page: a refused request is not a broken one.
        expect(screen.getByRole('heading', { name: 'contribmap' })).toBeInTheDocument()
    })

    it('cancels the request it superseded', async () => {
        stub((url) =>
            url.includes('target=7')
                ? new Promise<Response>(() => {
                      /* never settles: superseded before it could */
                  })
                : Promise.resolve(reply(report())),
        )
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        await userEvent.click(screen.getByRole('button', { name: '7' }))
        const first = yearCalls().at(-1)
        await userEvent.click(screen.getByRole('button', { name: '12' }))

        await waitFor(() => {
            expect(first?.signal?.aborted).toBe(true)
        })
    })

    it('honours an override a shared link carries', async () => {
        window.history.replaceState(null, '', '/?target=7')
        stub()
        render(<App token="good" />)

        await screen.findByRole('heading', { name: 'contribmap' })
        expect(yearCalls()[0]?.url).toContain('target=7')
    })

    it('still renders a link the server will not honour', async () => {
        // A link is not a reason to show a broken page: load the server's own
        // answer and say what it could not do.
        window.history.replaceState(null, '', '/?target=7')
        stub((url) =>
            url.includes('target=7')
                ? Promise.resolve(reply(REFUSAL, 400))
                : Promise.resolve(reply(report())),
        )
        render(<App token="good" />)

        expect(await screen.findByRole('heading', { name: 'contribmap' })).toBeInTheDocument()
        expect(await screen.findByRole('status')).toHaveTextContent('differs')
        expect(yearCalls().at(-1)?.url).not.toContain('target=7')
    })
})

describe('refresh and rescan', () => {
    it('disables the button while the refresh is in flight', async () => {
        stub()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        await userEvent.click(screen.getByRole('button', { name: 'refresh from GitHub' }))

        const busy = screen.getByRole('button', { name: 'refreshing…' })
        expect(busy).toBeDisabled()
        // Neither write may run on top of the other.
        expect(screen.getByRole('button', { name: 'rescan' })).toBeDisabled()

        releaseRefresh()
        expect(await screen.findByRole('button', { name: 'refresh from GitHub' })).toBeEnabled()
    })

    it('re-reads the year after a refresh', async () => {
        stub()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })
        const before = yearCalls().length

        await userEvent.click(screen.getByRole('button', { name: 'refresh from GitHub' }))
        // Release only once the request is actually on the wire.
        await waitFor(() => {
            expect(calls.some((call) => call.url.includes('/api/refresh'))).toBe(true)
        })
        releaseRefresh()

        await waitFor(() => {
            expect(yearCalls().length).toBeGreaterThan(before)
        })
    })

    it('shows a failure without losing the report', async () => {
        stub()
        render(<App token="good" />)
        await screen.findByRole('heading', { name: 'contribmap' })

        vi.stubGlobal(
            'fetch',
            vi.fn((input: string) => {
                if (input.includes('/api/refresh')) {
                    return Promise.resolve(
                        reply(
                            {
                                error: {
                                    code: 'github_unreachable',
                                    message: 'GitHub is unreachable',
                                },
                            },
                            502,
                        ),
                    )
                }
                return Promise.resolve(reply(report()))
            }),
        )

        await userEvent.click(screen.getByRole('button', { name: 'refresh from GitHub' }))

        expect(await screen.findByRole('status')).toHaveTextContent('GitHub is unreachable')
        expect(screen.getByRole('heading', { name: 'contribmap' })).toBeInTheDocument()
    })
})
