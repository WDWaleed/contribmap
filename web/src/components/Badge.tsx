/**
 * The small marks that keep a number honest (D15, D9).
 *
 * A projected count and a counted one look the same in a table, and the
 * difference is the whole point of the tool. Every mark here answers "where did
 * this come from" in a word, with the long version in the tooltip.
 */

import type { Provenance, Stat } from '../api/types'
import { ageOf } from '../lib/age'

/** How each provenance class is described when hovered. */
const EXPLANATION: Record<Provenance, string> = {
    github: 'Counted by GitHub and returned as-is.',
    local: 'Found in a local clone.',
    projection: 'Estimated by the level model. Not a count.',
    derived: 'Computed from other numbers; as reliable as the weakest of them.',
    config: 'A setting you chose.',
    meta: 'A version, a count of warnings, an age or a duration.',
}

const TONE: Record<Provenance, string> = {
    github: 'border-edge text-muted',
    local: 'border-edge text-muted',
    projection: 'border-amber-500/60 text-amber-400',
    derived: 'border-sky-500/60 text-sky-400',
    config: 'border-edge text-muted',
    meta: 'border-edge text-muted',
}

/** The class of a value, as a badge. */
export function ProvenanceBadge({ provenance }: { provenance: Provenance }) {
    return (
        <span
            className={`inline-flex items-center rounded border px-1.5 py-px text-[10px] font-medium uppercase tracking-wide ${TONE[provenance]}`}
            title={EXPLANATION[provenance]}
        >
            {provenance}
        </span>
    )
}

/**
 * A number with its provenance.
 *
 * `quiet` hides the badge for the classes that need no explanation — a count
 * GitHub returned is the default reading of a table — but never for a projection
 * or a derived value, which is the rule D15 sets.
 */
export function StatValue({
    stat,
    format,
    quiet = true,
}: {
    stat: Stat<number>
    format?: (value: number) => string
    quiet?: boolean
}) {
    const shown = format ? format(stat.value) : String(stat.value)
    const needsBadge =
        !quiet || stat.provenance === 'projection' || stat.provenance === 'derived'
    return (
        <span className="inline-flex items-baseline gap-1.5">
            <span className="tabular-nums">{shown}</span>
            {needsBadge ? <ProvenanceBadge provenance={stat.provenance} /> : null}
        </span>
    )
}

/**
 * The projected-level badge: the model, its two fits, and the word itself.
 *
 * D11 asks for the model's name and both fits wherever a projected level is
 * shown, because a projection with an unknown fit reads as a measurement.
 */
export function ProjectedBadge({
    model,
}: {
    model: { name: string; historical_fit?: number; holdout_fit?: number; n_train: number }
}) {
    const fit = (value: number | undefined) => (value === undefined ? '—' : value.toFixed(2))
    return (
        <span
            className="inline-flex items-center gap-1.5 rounded border border-amber-500/60 px-1.5 py-px text-[11px] text-amber-400"
            title={
                `Projected by ${model.name}: historical fit ${fit(model.historical_fit)}, ` +
                `holdout fit ${fit(model.holdout_fit)} over ${String(model.n_train)} active days. ` +
                'An estimate, never a count.'
            }
        >
            projected
            <span className="text-muted">
                {model.name} · fit {fit(model.historical_fit)} / {fit(model.holdout_fit)}
            </span>
        </span>
    )
}

/** A count that is a floor rather than a total (D9). */
export function Marker({ kind }: { kind: 'uncertain' | 'incomplete' | 'commits-only' }) {
    const text =
        kind === 'uncertain'
            ? 'uncertain'
            : kind === 'incomplete'
              ? 'incomplete'
              : 'commit-only'
    const title =
        kind === 'uncertain'
            ? 'Some commits could not be attributed with certainty.'
            : kind === 'incomplete'
              ? 'A repository with activity that day could not be read completely.'
              : 'Counted from commits only; the API breakdown was not complete.'
    return (
        <span
            className="inline-flex items-center rounded border border-dashed border-edge px-1.5 py-px text-[10px] uppercase tracking-wide text-muted"
            title={title}
        >
            {text}
        </span>
    )
}

/** How old GitHub's figures are, and whether they are past their lifetime. */
export function DataAgeBadge({
    fetchedAt,
    stale,
}: {
    fetchedAt: string | undefined
    stale: boolean
}) {
    if (fetchedAt === undefined) {
        return (
            <span className="rounded border border-edge px-1.5 py-px text-[11px] text-muted">
                no GitHub figures
            </span>
        )
    }
    const age = ageOf(fetchedAt)
    return (
        <span
            className={`rounded border px-1.5 py-px text-[11px] ${
                stale ? 'border-red-500/60 text-red-400' : 'border-edge text-muted'
            }`}
            title={`GitHub's figures were fetched at ${fetchedAt}`}
        >
            {stale ? 'stale · ' : ''}
            {age}
        </span>
    )
}
