/**
 * The controls: what the page is showing, and what it is asking the server for.
 *
 * The two halves are visually distinct because they behave differently. View
 * mode and the letter overlay change the drawing and nothing else. Target,
 * source, includes, merges, model and year are *requests*: the server holds one
 * pipeline built at start-up, so it checks them against what it loaded and
 * refuses a different value (D19). The refusal is shown, never swallowed — a
 * control that silently does nothing is worse than one that explains itself.
 */

import type { EffectiveConfig } from '../api/types'
import {
    INCLUDE_TERMS,
    SOURCE_MODES,
    VIEW_MODES,
    effective,
    type IncludeTerm,
    type Overrides,
    type ViewMode,
    type ViewState,
} from '../lib/view'

/** What the controls need. */
export interface ControlsProps {
    config: EffectiveConfig
    view: ViewState
    refreshing: boolean
    rescanning: boolean
    onChange: (next: ViewState) => void
    onRefresh: () => void
    onRescan: () => void
}

/** The level models the command line accepts. */
const MODELS = ['active_day_quartiles', 'quarters_of_max'] as const

const FIELD = 'rounded border border-edge bg-surface px-2 py-1 text-sm'
const LABEL = 'text-xs uppercase tracking-wide text-muted'

/** The controls. */
export function Controls({
    config,
    view,
    refreshing,
    rescanning,
    onChange,
    onRefresh,
    onRescan,
}: ControlsProps) {
    const shown = effective(view, config)
    const fit = config.projection.fit

    /** Requests a different answer from the server. */
    function override(patch: Partial<Overrides>) {
        onChange({ ...view, overrides: { ...view.overrides, ...patch } })
    }

    function toggleTerm(term: IncludeTerm, on: boolean) {
        const current = shown.include.filter((entry) => entry !== term)
        override({ include: on ? [...current, term] : current })
    }

    return (
        <section
            aria-label="Controls"
            className="flex flex-wrap items-end gap-x-5 gap-y-3 rounded border border-edge bg-surface/60 px-3 py-2"
        >
            <div className="flex flex-col gap-1">
                <span className={LABEL}>View</span>
                <div className="flex overflow-hidden rounded border border-edge" role="group">
                    {VIEW_MODES.map((mode: ViewMode) => (
                        <button
                            key={mode}
                            type="button"
                            aria-pressed={view.mode === mode}
                            className={`px-2 py-1 text-sm ${
                                view.mode === mode ? 'bg-accent text-white' : 'hover:bg-surface'
                            }`}
                            onClick={() => {
                                onChange({ ...view, mode })
                            }}
                        >
                            {mode}
                        </button>
                    ))}
                </div>
            </div>

            <label className="flex flex-col gap-1">
                <span className={LABEL}>target contributions per text day</span>
                <span className="flex items-center gap-1">
                    <input
                        className={`${FIELD} w-16`}
                        type="number"
                        min={1}
                        value={shown.target}
                        onChange={(event) => {
                            const next = Number(event.target.value)
                            if (Number.isFinite(next) && next >= 1) {
                                override({ target: Math.round(next) })
                            }
                        }}
                    />
                    {[7, 12].map((preset) => (
                        <button
                            key={preset}
                            type="button"
                            aria-pressed={shown.target === preset}
                            className={`rounded border border-edge px-2 py-1 text-sm ${
                                shown.target === preset
                                    ? 'bg-accent text-white'
                                    : 'hover:bg-surface'
                            }`}
                            onClick={() => {
                                override({ target: preset })
                            }}
                        >
                            {preset}
                        </button>
                    ))}
                </span>
            </label>

            <label className="flex flex-col gap-1">
                <span className={LABEL}>layers</span>
                <select
                    className={FIELD}
                    value={shown.source}
                    onChange={(event) => {
                        const source = SOURCE_MODES.find((mode) => mode === event.target.value)
                        if (source !== undefined) {
                            override({ source })
                        }
                    }}
                >
                    {SOURCE_MODES.map((source) => (
                        <option key={source} value={source}>
                            {source === 'both'
                                ? 'GitHub + local'
                                : source === 'github'
                                  ? 'GitHub only'
                                  : 'local only'}
                        </option>
                    ))}
                </select>
            </label>

            <fieldset className="flex flex-col gap-1 border-0 p-0">
                <legend className={LABEL}>projection includes</legend>
                <span className="flex flex-wrap gap-3 text-sm">
                    {INCLUDE_TERMS.map((term) => (
                        <label key={term} className="flex items-center gap-1">
                            <input
                                type="checkbox"
                                checked={shown.include.includes(term)}
                                onChange={(event) => {
                                    toggleTerm(term, event.target.checked)
                                }}
                            />
                            {term.replace('_', ' ')}
                        </label>
                    ))}
                </span>
            </fieldset>

            <label className="flex flex-col gap-1">
                <span className={LABEL}>level model</span>
                <select
                    className={FIELD}
                    value={shown.model}
                    onChange={(event) => {
                        override({ model: event.target.value })
                    }}
                >
                    {MODELS.map((model) => (
                        <option key={model} value={model}>
                            {model}
                        </option>
                    ))}
                </select>
                <span className="text-xs text-muted">
                    {fit?.historical_fit === undefined
                        ? 'no calibration'
                        : `fit ${fit.historical_fit.toFixed(2)} historical · ${
                              fit.holdout_fit === undefined ? '—' : fit.holdout_fit.toFixed(2)
                          } holdout (${String(fit.n_historical)} days)`}
                </span>
            </label>

            <label className="flex flex-col gap-1">
                <span className={LABEL}>year</span>
                <input
                    className={`${FIELD} w-20`}
                    type="number"
                    value={shown.year}
                    onChange={(event) => {
                        const next = Number(event.target.value)
                        if (Number.isFinite(next) && next > 1970) {
                            override({ year: Math.round(next) })
                        }
                    }}
                />
            </label>

            <label className="flex items-center gap-1 text-sm">
                <input
                    type="checkbox"
                    checked={shown.merges}
                    onChange={(event) => {
                        override({ merges: event.target.checked })
                    }}
                />
                count merges
            </label>

            <label className="flex items-center gap-1 text-sm">
                <input
                    type="checkbox"
                    checked={view.letters}
                    onChange={(event) => {
                        onChange({ ...view, letters: event.target.checked })
                    }}
                />
                letters on text days
            </label>

            <div className="ml-auto flex items-center gap-2">
                <button
                    type="button"
                    className="rounded border border-edge px-2 py-1 text-sm hover:bg-surface disabled:opacity-50"
                    onClick={onRefresh}
                    disabled={refreshing || rescanning}
                >
                    {refreshing ? 'refreshing…' : 'refresh from GitHub'}
                </button>
                <button
                    type="button"
                    className="rounded border border-edge px-2 py-1 text-sm hover:bg-surface disabled:opacity-50"
                    onClick={onRescan}
                    disabled={refreshing || rescanning}
                >
                    {rescanning ? 'rescanning…' : 'rescan'}
                </button>
            </div>
        </section>
    )
}
