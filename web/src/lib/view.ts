/**
 * What the page is showing, and how it is said in the URL.
 *
 * Two kinds of state live here and they are not the same thing:
 *
 * - `mode` and `letters` change only how the same payload is drawn, so they
 *   never leave the browser.
 * - the `overrides` ask the server for a different answer. The server holds one
 *   pipeline built at start-up, so it **checks** an override against what it
 *   loaded rather than applying it (D19): a value that differs comes back as
 *   `unsupported_override` with the setting named. The page shows that refusal
 *   instead of pretending the control worked.
 *
 * The token is never part of this: it lives in the fragment, and the query
 * string is what gets copied into a shared link.
 */

import type { EffectiveConfig } from '../api/types'

/** The four readings of the year. */
export type ViewMode = 'actual' | 'projected' | 'plan' | 'diff'

/** Which of them the control offers, in order. */
export const VIEW_MODES: readonly ViewMode[] = ['actual', 'projected', 'plan', 'diff']

/** Which layers to combine. */
export type SourceMode = 'both' | 'github' | 'local'

/** The sources, in the order the control offers them. */
export const SOURCE_MODES: readonly SourceMode[] = ['both', 'github', 'local']

/** The local-only terms a projection may add. */
export type IncludeTerm = 'unpushed' | 'pending' | 'unreflected_future'

/** The terms, in the order the control offers them. */
export const INCLUDE_TERMS: readonly IncludeTerm[] = [
    'unpushed',
    'pending',
    'unreflected_future',
]

/** Settings the user asked for that the server may or may not be able to give. */
export interface Overrides {
    target?: number
    source?: SourceMode
    include?: IncludeTerm[]
    merges?: boolean
    model?: string
    year?: number
}

/** Everything the page needs to draw itself. */
export interface ViewState {
    mode: ViewMode
    letters: boolean
    overrides: Overrides
}

/** The state before the URL says otherwise. */
export const DEFAULT_VIEW: ViewState = {
    mode: 'projected',
    letters: false,
    overrides: {},
}

function asMode(value: string | null): ViewMode | null {
    return VIEW_MODES.find((mode) => mode === value) ?? null
}

function asSource(value: string | null): SourceMode | null {
    return SOURCE_MODES.find((source) => source === value) ?? null
}

function asTerm(value: string): IncludeTerm | null {
    return INCLUDE_TERMS.find((term) => term === value) ?? null
}

function asNumber(value: string | null): number | null {
    if (value === null || !/^\d+$/.test(value)) {
        return null
    }
    return Number(value)
}

/** Reads the state out of a query string, ignoring anything it cannot use. */
export function parseView(search: string): ViewState {
    const params = new URLSearchParams(search)
    const overrides: Overrides = {}

    const target = asNumber(params.get('target'))
    if (target !== null && target >= 1) {
        overrides.target = target
    }
    const source = asSource(params.get('source'))
    if (source !== null) {
        overrides.source = source
    }
    const include = params.get('include')
    if (include !== null) {
        overrides.include = include
            .split(',')
            .map((term) => term.trim())
            .map(asTerm)
            .filter((term): term is IncludeTerm => term !== null)
    }
    const merges = params.get('merges')
    if (merges === '1' || merges === '0') {
        overrides.merges = merges === '1'
    }
    const model = params.get('model')
    if (model !== null && model !== '') {
        overrides.model = model
    }
    const year = asNumber(params.get('year'))
    if (year !== null && year > 1970 && year < 3000) {
        overrides.year = year
    }

    return {
        mode: asMode(params.get('mode')) ?? DEFAULT_VIEW.mode,
        letters: params.get('letters') === '1',
        overrides,
    }
}

/** Writes the state as a query string, leaving out anything at its default. */
export function viewQuery(view: ViewState): string {
    const params = new URLSearchParams()
    if (view.mode !== DEFAULT_VIEW.mode) {
        params.set('mode', view.mode)
    }
    if (view.letters) {
        params.set('letters', '1')
    }
    const { overrides } = view
    if (overrides.target !== undefined) {
        params.set('target', String(overrides.target))
    }
    if (overrides.source !== undefined) {
        params.set('source', overrides.source)
    }
    if (overrides.include !== undefined && overrides.include.length > 0) {
        params.set('include', overrides.include.join(','))
    }
    if (overrides.merges !== undefined) {
        params.set('merges', overrides.merges ? '1' : '0')
    }
    if (overrides.model !== undefined) {
        params.set('model', overrides.model)
    }
    if (overrides.year !== undefined) {
        params.set('year', String(overrides.year))
    }
    const text = params.toString()
    return text === '' ? '' : `?${text}`
}

/** The same overrides, spelled the way the API reads them. */
export function apiQuery(overrides: Overrides): Record<string, string> {
    const query: Record<string, string> = {}
    if (overrides.target !== undefined) {
        query.target = String(overrides.target)
    }
    if (overrides.source !== undefined) {
        query.source = overrides.source
    }
    if (overrides.include !== undefined) {
        query.include = overrides.include.join(',')
    }
    if (overrides.merges !== undefined) {
        query.merges = overrides.merges ? 'true' : 'false'
    }
    if (overrides.model !== undefined) {
        query.model = overrides.model
    }
    if (overrides.year !== undefined) {
        query.year = String(overrides.year)
    }
    return query
}

/** What the controls should show: the override if there is one, else the server's value. */
export function effective(view: ViewState, config: EffectiveConfig) {
    return {
        target: view.overrides.target ?? config.target,
        source: view.overrides.source ?? config.source,
        include: view.overrides.include ?? (config.projection.include as IncludeTerm[]),
        merges: view.overrides.merges ?? config.projection.count_merge_commits,
        model: view.overrides.model ?? config.projection.model,
        year: view.overrides.year ?? config.year,
    }
}
