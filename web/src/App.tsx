/**
 * The app: authenticate, load, and say what happened when either fails.
 *
 * The token is a prop rather than something read here, so it is consumed exactly
 * once — in `main.tsx`, before React mounts — and a re-render cannot lose it. The
 * fragment is already cleared by then, which is why a reload asks for a new URL
 * rather than quietly working with a token the address bar no longer shows.
 */

import { useEffect, useMemo, useState } from 'react'
import type { ReactNode } from 'react'

import { ApiClient, SessionExpiredError, isSchemaMismatch } from './api/client'
import type { EffectiveConfig, Health, YearReport } from './api/types'
import { Shell } from './components/Shell'
import {
    applyTheme,
    initialTheme,
    prefersLight,
    rememberTheme,
    type PreferenceStore,
    type Theme,
} from './theme'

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
async function readAll(client: ApiClient): Promise<Phase> {
    try {
        const [health, config, report] = await Promise.all([
            client.health(),
            client.config(),
            client.year(),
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

/** The app. */
export function App({ token }: { token: string | null }) {
    const client = useMemo(() => (token === null ? null : new ApiClient('', token)), [token])
    const [phase, setPhase] = useState<Phase>(() =>
        token === null ? { kind: 'no-token' } : { kind: 'loading' },
    )
    const [busy, setBusy] = useState(false)
    const [theme, setTheme] = useState<Theme>(() => initialTheme(store(), prefersLight()))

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
        void readAll(client).then((next) => {
            if (live) {
                setPhase(next)
            }
        })
        return () => {
            live = false
        }
    }, [client])

    /** Reload from the button: the report stays readable while the request is in flight. */
    const reload = () => {
        if (client === null) {
            return
        }
        setBusy(true)
        void readAll(client)
            .then(setPhase)
            .finally(() => {
                setBusy(false)
            })
    }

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
                        reload()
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
            busy={busy}
            onToggleTheme={() => {
                setTheme((current) => (current === 'dark' ? 'light' : 'dark'))
            }}
            onReload={reload}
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
