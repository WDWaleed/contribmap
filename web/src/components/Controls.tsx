/**
 * The controls: what the page is showing, and what it is asking the server for.
 *
 * The two halves are visually distinct because they behave differently. View
 * mode and the letter overlay change the drawing and nothing else — they never
 * leave the browser. Target, source, includes, merges, model and year are
 * *requests*: the server holds one pipeline built at start-up, so it checks
 * them against what it loaded and refuses a different value (D19). The refusal
 * is shown, never swallowed — a control that silently does nothing is worse
 * than one that explains itself.
 *
 * U3 of the web UI overhaul (style_guide.md §6.3–6.5): one card, a View row on
 * top and a Data group below a hairline, a four-column grid for the fields, and
 * the two write actions on their own row.
 */

import type { ReactNode } from 'react'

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
import { ChevronDownIcon, RefreshIcon, RescanIcon } from './icons'
import { Button } from './ui/Button'
import { CONTROL_CLASS } from './ui/control'
import { Field } from './ui/Field'
import { Segmented, type SegmentedOption } from './ui/Segmented'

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

const LABEL = 'text-[11px] font-semibold tracking-[0.08em] text-muted uppercase'

const CHECKBOX = 'size-4 accent-accent'

const MODE_OPTIONS: readonly SegmentedOption<ViewMode>[] = VIEW_MODES.map((mode) => ({
    value: mode,
    label: mode,
}))

/** A select with the chevron drawn the same way in every theme. */
function Select({
    value,
    onChange,
    children,
}: {
    value: string | number
    onChange: (value: string) => void
    children: ReactNode
}) {
    return (
        <span className="relative flex items-center">
            <select
                className={`${CONTROL_CLASS} w-full appearance-none pr-8`}
                value={value}
                onChange={(event) => {
                    onChange(event.target.value)
                }}
            >
                {children}
            </select>
            <ChevronDownIcon
                size={14}
                className="pointer-events-none absolute right-2.5 text-muted"
            />
        </span>
    )
}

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

    const fitHint =
        fit?.historical_fit === undefined
            ? 'no calibration'
            : `fit ${fit.historical_fit.toFixed(2)} historical · ${
                  fit.holdout_fit === undefined ? '—' : fit.holdout_fit.toFixed(2)
              } holdout (${String(fit.n_historical)} days)`

    return (
        <section
            aria-label="Controls"
            className="flex flex-col rounded-card border border-edge bg-surface p-4 shadow-card"
        >
            <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
                <span className={LABEL}>view</span>
                <Segmented
                    label="view mode"
                    options={MODE_OPTIONS}
                    value={view.mode}
                    onChange={(mode) => {
                        onChange({ ...view, mode })
                    }}
                />
                <label className="flex items-center gap-2 text-sm text-ink-2">
                    <input
                        type="checkbox"
                        className={CHECKBOX}
                        checked={view.letters}
                        onChange={(event) => {
                            onChange({ ...view, letters: event.target.checked })
                        }}
                    />
                    letters on text days
                </label>
                <span className="ml-auto text-xs text-muted">
                    drawn in the browser, no request
                </span>
            </div>

            <div className="mt-3 flex flex-col gap-3 border-t border-edge pt-3">
                <p className="flex flex-wrap items-baseline gap-x-2 text-xs text-muted">
                    <span className={LABEL}>data</span>
                    changing these asks the server; it answers or refuses
                </p>

                <div className="grid gap-x-4 gap-y-3 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label="target contributions per text day">
                        <span className="flex items-center gap-1.5">
                            <input
                                className={`${CONTROL_CLASS} w-16 tabular-nums`}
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
                                <Button
                                    key={preset}
                                    size="sm"
                                    aria-pressed={shown.target === preset}
                                    onClick={() => {
                                        override({ target: preset })
                                    }}
                                >
                                    {preset}
                                </Button>
                            ))}
                        </span>
                    </Field>

                    <Field label="layers">
                        <Select
                            value={shown.source}
                            onChange={(value) => {
                                const source = SOURCE_MODES.find((mode) => mode === value)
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
                        </Select>
                    </Field>

                    <fieldset className="flex flex-col gap-1 border-0 p-0">
                        <legend className={LABEL}>projection includes</legend>
                        <span className="flex min-h-8 flex-wrap items-center gap-x-3 gap-y-1 text-sm text-ink-2">
                            {INCLUDE_TERMS.map((term) => (
                                <label key={term} className="flex items-center gap-1.5">
                                    <input
                                        type="checkbox"
                                        className={CHECKBOX}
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

                    <Field label="level model" hint={fitHint}>
                        <Select
                            value={shown.model}
                            onChange={(value) => {
                                override({ model: value })
                            }}
                        >
                            {MODELS.map((model) => (
                                <option key={model} value={model}>
                                    {model}
                                </option>
                            ))}
                        </Select>
                    </Field>

                    <Field label="year">
                        <input
                            className={`${CONTROL_CLASS} w-24 tabular-nums`}
                            type="number"
                            value={shown.year}
                            onChange={(event) => {
                                const next = Number(event.target.value)
                                if (Number.isFinite(next) && next > 1970) {
                                    override({ year: Math.round(next) })
                                }
                            }}
                        />
                    </Field>

                    <label className="flex h-8 items-center gap-2 self-end text-sm text-ink-2">
                        <input
                            type="checkbox"
                            className={CHECKBOX}
                            checked={shown.merges}
                            onChange={(event) => {
                                override({ merges: event.target.checked })
                            }}
                        />
                        count merges
                    </label>
                </div>

                <div className="flex flex-wrap items-center justify-end gap-2 border-t border-edge pt-3">
                    <Button onClick={onRefresh} disabled={refreshing || rescanning}>
                        <RefreshIcon size={14} />
                        {refreshing ? 'refreshing…' : 'refresh from GitHub'}
                    </Button>
                    <Button onClick={onRescan} disabled={refreshing || rescanning}>
                        <RescanIcon size={14} />
                        {rescanning ? 'rescanning…' : 'rescan'}
                    </Button>
                </div>
            </div>
        </section>
    )
}
