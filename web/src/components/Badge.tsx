/**
 * The small marks that keep a number honest (D15, D9).
 *
 * A projected count and a counted one look the same in a table, and the
 * difference is the whole point of the tool. Every mark here answers "where did
 * this come from" in a word, with the long version in the tooltip.
 *
 * Colours come from the semantic tokens (style_guide.md §2.2): a projection is
 * the warn tone, a derived value the info tone, everything counted or configured
 * stays neutral.
 */

import type { Provenance, Stat } from '../api/types'
import { ageOf } from '../lib/age'
import { ClockIcon, SparklineIcon } from './icons'
import { Chip, type ChipTone } from './ui/Chip'

/** How each provenance class is described when hovered. */
const EXPLANATION: Record<Provenance, string> = {
    github: 'Counted by GitHub and returned as-is.',
    local: 'Found in a local clone.',
    projection: 'Estimated by the level model. Not a count.',
    derived: 'Computed from other numbers; as reliable as the weakest of them.',
    config: 'A setting you chose.',
    meta: 'A version, a count of warnings, an age or a duration.',
}

const TONE: Record<Provenance, ChipTone> = {
    github: 'neutral',
    local: 'neutral',
    projection: 'warn',
    derived: 'info',
    config: 'neutral',
    meta: 'neutral',
}

/** The class of a value, as a badge. */
export function ProvenanceBadge({ provenance }: { provenance: Provenance }) {
    return (
        <Chip tone={TONE[provenance]} title={EXPLANATION[provenance]}>
            {provenance}
        </Chip>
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
            className="inline-flex items-center gap-1.5 rounded-full border border-warn/40 bg-warn-soft px-2 py-0.5 text-[11px] font-medium text-warn"
            title={
                `Projected by ${model.name}: historical fit ${fit(model.historical_fit)}, ` +
                `holdout fit ${fit(model.holdout_fit)} over ${String(model.n_train)} active days. ` +
                'An estimate, never a count.'
            }
        >
            <SparklineIcon size={12} />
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
            className="inline-flex items-center rounded-full border border-dashed border-edge px-2 py-0.5 text-[11px] font-semibold tracking-[0.06em] text-muted uppercase"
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
            <span className="inline-flex items-center gap-1.5 rounded-full border border-edge bg-surface-2 px-2 py-0.5 text-[11px] text-muted">
                <ClockIcon size={12} />
                no GitHub figures
            </span>
        )
    }
    const age = ageOf(fetchedAt)
    return (
        <span
            className={`inline-flex items-center gap-1.5 rounded-full border px-2 py-0.5 text-[11px] ${
                stale
                    ? 'border-crit/40 bg-crit-soft text-crit'
                    : 'border-edge bg-surface-2 text-muted'
            }`}
            title={`GitHub's figures were fetched at ${fetchedAt}`}
        >
            <ClockIcon size={12} />
            {stale ? 'stale · ' : ''}
            {age}
        </span>
    )
}
