/**
 * The app: authenticate, load, and say what happened when either fails.
 *
 * The token is a prop rather than something read here, so it is consumed exactly
 * once — in `main.tsx`, before React mounts — and a re-render cannot lose it. The
 * fragment is already cleared by then; what survives is the token itself, kept in
 * the tab's storage, so a reload still finds it with nothing in the address bar.
 *
 * Two kinds of state meet here. `phase` is what the server said. `view` is what
 * the reader asked to look at, and it lives in the query string so a reload — or
 * a link — reproduces the page. The query string never carries the token.
 */

import { useEffect, useMemo, useRef, useState } from 'react'
import type { ReactNode } from 'react'

import { ApiClient, SessionExpiredError, isSchemaMismatch } from './api/client'
import type { EffectiveConfig, Health, YearReport } from './api/types'
import { Shell, type DayState } from './components/Shell'
import {
    applyTheme,
    initialTheme,
    prefersLight,
    rememberTheme,
    type PreferenceStore,
    type Theme,
} from './theme'
import {
    DEFAULT_VIEW,
    apiQuery,
    parseView,
    viewQuery,
    type Overrides,
    type ViewState,
} from './lib/view'

/** What the page is showing. */
type Phase =
    | { kind: 'no-token' }
    | { kind: 'loading' }
    | { kind: 'expired' }
    | { kind: 'failed'; message: string }
    | { kind: 'ready'; health: Health; config: EffectiveConfig; report: YearReport }

/** The storage, or `null` when the browser refuses to hand it over. */
function store(): PreferenceStore | null {
    try {
        return window.sessionStorage
    } catch {
        return null
    }
}

/**
 * Reads the three documents the shell needs.
 *
 * It returns the next phase instead of setting it, so failure and success leave
 * through the same door: a caller cannot forget to render the error. It also
 * means the state write happens at the call site's promise callback, never in an
 * effect body.
 */
async function readAll(
    client: ApiClient,
    query: Record<string, string>,
    signal?: AbortSignal,
): Promise<Phase> {
    try {
        const [health, config, report] = await Promise.all([
            client.health(),
            client.config(),
            client.year(query, signal),
        ])
        return { kind: 'ready', health, config, report }
    } catch (error) {
        if (error instanceof SessionExpiredError) {
            return { kind: 'expired' }
        }
        if (isSchemaMismatch(error)) {
            return { kind: 'failed', message: error.message }
        }
        return {
            kind: 'failed',
            message: error instanceof Error ? error.message : 'the request failed',
        }
    }
}

/** Whether two override sets would ask the server for the same thing. */
function sameOverrides(one: Overrides, two: Overrides): boolean {
    return JSON.stringify(one) === JSON.stringify(two)
}

/** A message for a failure the page can show without leaving the report. */
function messageOf(error: unknown): string {
    return error instanceof Error ? error.message : 'the request failed'
}

/** The app. */
export function App({ token }: { token: string | null }) {
    const client = useMemo(() => (token === null ? null : new ApiClient('', token)), [token])
    const [phase, setPhase] = useState<Phase>(() =>
        token === null ? { kind: 'no-token' } : { kind: 'loading' },
    )
    const [theme, setTheme] = useState<Theme>(() => initialTheme(store(), prefersLight()))
    const [view, setView] = useState<ViewState>(() =>
        typeof window === 'undefined' ? DEFAULT_VIEW : parseView(window.location.search),
    )
    const [refreshing, setRefreshing] = useState(false)
    const [rescanning, setRescanning] = useState(false)
    const [notice, setNotice] = useState<string | null>(null)
    const [day, setDay] = useState<DayState>({ kind: 'closed' })
    const inFlight = useRef<AbortController | null>(null)
    // Which day request is the current one. A reader who clicks three cells in a
    // row wants the third, and an answer to the first must not overwrite it.
    const dayTicket = useRef(0)
    // The first load is the only one that may run without a reader's overrides;
    // capturing them once keeps the effect from re-running on every keystroke.
    const firstOverrides = useRef(view.overrides)

    useEffect(() => {
        applyTheme(document.documentElement, theme)
        rememberTheme(store(), theme)
    }, [theme])

    // The first load. `phase` already starts at `loading`, so there is nothing to
    // set before the request goes out; `live` keeps a response that arrives after
    // the client changed from overwriting the newer state.
    useEffect(() => {
        if (client === null) {
            return
        }
        let live = true
        const overrides = firstOverrides.current
        void (async () => {
            const asked = await readAll(client, apiQuery(overrides))
            if (!live) {
                return
            }
            // A shared link may name a setting this server was not started with.
            // That is a refusal about the *request*, not a broken page: load the
            // server's own answer and say what it could not do.
            if (asked.kind === 'failed' && Object.keys(overrides).length > 0) {
                const plain = await readAll(client, {})
                if (!live) {
                    return
                }
                setNotice(asked.message)
                setPhase(plain)
                return
            }
            setPhase(asked)
        })()
        return () => {
            live = false
        }
    }, [client])

    // The configured palette is what projected, plan and diff cells use (D12).
    // Actual cells carry GitHub's own colour, so overriding these variables cannot
    // change a counted cell.
    const palette = phase.kind === 'ready' ? phase.config.palette : null
    useEffect(() => {
        if (palette === null) {
            return
        }
        const root = document.documentElement
        for (const level of ['l0', 'l1', 'l2', 'l3', 'l4'] as const) {
            root.style.setProperty(`--${level}`, palette[level])
        }
    }, [palette])

    /** Asks the server for a different answer, cancelling the one in flight. */
    async function refetch(overrides: Overrides) {
        if (client === null) {
            return
        }
        inFlight.current?.abort()
        const controller = new AbortController()
        inFlight.current = controller
        setNotice(null)
        try {
            const report = await client.year(apiQuery(overrides), controller.signal)
            setPhase((current) => (current.kind === 'ready' ? { ...current, report } : current))
        } catch (error) {
            if (controller.signal.aborted) {
                return
            }
            if (error instanceof SessionExpiredError) {
                setPhase({ kind: 'expired' })
                return
            }
            // `unsupported_override` lands here: the server names the setting it
            // could not change, which is the whole message the reader needs.
            setNotice(messageOf(error))
        }
    }

    /** Applies a view change, mirrors it in the URL, and refetches if it asks for one. */
    function changeView(next: ViewState) {
        setView(next)
        window.history.replaceState(null, '', `${window.location.pathname}${viewQuery(next)}`)
        if (!sameOverrides(next.overrides, view.overrides)) {
            void refetch(next.overrides)
        }
    }

    /** Refreshes GitHub's figures, then re-reads the year. */
    async function refresh() {
        if (client === null) {
            return
        }
        setRefreshing(true)
        setNotice(null)
        try {
            await client.refresh()
            await refetch(view.overrides)
            await rereadOpenDay()
        } catch (error) {
            setNotice(messageOf(error))
        } finally {
            setRefreshing(false)
        }
    }

    /** Rescans the clones, then re-reads the year. */
    async function rescan() {
        if (client === null) {
            return
        }
        setRescanning(true)
        setNotice(null)
        try {
            await client.rescan()
            await refetch(view.overrides)
            await rereadOpenDay()
        } catch (error) {
            setNotice(messageOf(error))
        } finally {
            setRescanning(false)
        }
    }

    /**
     * Re-reads the open day, because a refresh or a rescan changed its evidence.
     *
     * The drawer's whole claim is that it shows what the tool can currently see;
     * leaving it on screen with yesterday's scan behind it would break that in
     * exactly the case the tool exists for.
     */
    async function rereadOpenDay() {
        if (day.kind !== 'closed') {
            await openDay(day.date)
        }
    }

    /**
     * Opens a day's drawer.
     *
     * The detail is fetched rather than derived: the year report carries the
     * day's totals, and the drawer's whole job is to show the evidence behind
     * them. `dayTicket` is what makes a fast clicker see the day they stopped on.
     */
    async function openDay(date: string) {
        if (client === null) {
            return
        }
        const ticket = dayTicket.current + 1
        dayTicket.current = ticket
        setDay({ kind: 'loading', date })
        try {
            const detail = await client.day(date)
            if (dayTicket.current === ticket) {
                setDay({ kind: 'ready', date, detail })
            }
        } catch (error) {
            if (dayTicket.current !== ticket) {
                return
            }
            if (error instanceof SessionExpiredError) {
                setDay({ kind: 'closed' })
                setPhase({ kind: 'expired' })
                return
            }
            setDay({ kind: 'failed', date, message: messageOf(error) })
        }
    }

    /** Closes the drawer, and stops an answer that is still in flight from opening it. */
    function closeDay() {
        dayTicket.current += 1
        setDay({ kind: 'closed' })
    }

    if (phase.kind === 'no-token') {
        return (
            <Message title="No token in this URL">
                <p>
                    The page needs the URL <code>contribmap serve</code> printed, which carries
                    a per-run token in its fragment.
                </p>
                <pre className="mt-3 overflow-x-auto rounded bg-surface p-3 text-xs">
                    contribmap serve{'\n'}open http://127.0.0.1:&lt;port&gt;/#t=&lt;token&gt;
                </pre>
            </Message>
        )
    }

    if (phase.kind === 'loading') {
        return (
            <Message title="Loading">
                <p>Reading the year from the server…</p>
            </Message>
        )
    }

    if (phase.kind === 'expired') {
        return (
            <Message title="Session expired">
                <p>
                    The server did not accept this page’s token. It is issued once per run, so a
                    restarted server has a new one.
                </p>
                <p className="mt-2">
                    Restart <code>contribmap serve</code> and open the URL it prints.
                </p>
            </Message>
        )
    }

    if (phase.kind === 'failed') {
        return (
            <Message title="The server did not answer">
                <p>{phase.message}</p>
                <button
                    type="button"
                    className="mt-3 rounded border border-edge px-3 py-1 text-sm hover:bg-surface"
                    onClick={() => {
                        setPhase({ kind: 'loading' })
                        void (async () => {
                            if (client === null) {
                                return
                            }
                            setPhase(await readAll(client, apiQuery(view.overrides)))
                        })()
                    }}
                >
                    try again
                </button>
            </Message>
        )
    }

    return (
        <Shell
            health={phase.health}
            config={phase.config}
            report={phase.report}
            theme={theme}
            view={view}
            refreshing={refreshing}
            rescanning={rescanning}
            notice={notice}
            day={day}
            onToggleTheme={() => {
                setTheme((current) => (current === 'dark' ? 'light' : 'dark'))
            }}
            onViewChange={changeView}
            onRefresh={() => {
                void refresh()
            }}
            onRescan={() => {
                void rescan()
            }}
            onOpenDay={(date) => {
                void openDay(date)
            }}
            onCloseDay={closeDay}
        />
    )
}

/** A full-page state, for the four ways the page is not the report. */
function Message({ title, children }: { title: string; children: ReactNode }) {
    return (
        <main className="mx-auto flex min-h-full max-w-2xl flex-col justify-center gap-3 p-8">
            <h1 className="text-xl font-semibold">{title}</h1>
            <div className="text-sm text-muted">{children}</div>
        </main>
    )
}
