/**
 * Where the commits on the text days came from, by repository.
 *
 * Commit-only by construction (D14): neither layer attributes an issue, a review
 * or a pull request to a repository, so the title says "commit contributions"
 * and the footnote says what is missing from it. A bar that silently dropped a
 * third of the year's contributions would be worse than no bar.
 *
 * The width is the report's own `share`, not a rescaled maximum, so the bars are
 * proportional to the total and to each other.
 */

import type { YearReport } from '../api/types'
import { distribution, distributionTotal } from '../lib/panels'
import { StatValue } from './Badge'

/** The panel. */
export function Distribution({ report }: { report: YearReport }) {
    const rows = distribution(report)
    const total = distributionTotal(report)

    return (
        <section aria-labelledby="distribution-heading" className="flex flex-col gap-2">
            <div className="flex flex-wrap items-baseline gap-2">
                <h2
                    id="distribution-heading"
                    className="text-sm font-semibold uppercase tracking-wide"
                >
                    Commit contributions on the text days
                </h2>
                <span className="text-xs text-muted">
                    commit-only — issues, reviews and pull requests are not attributed to a
                    repository
                </span>
            </div>

            {rows.length === 0 ? (
                <p className="rounded border border-edge bg-surface px-3 py-2 text-sm text-muted">
                    No commit contributions found on text days.
                </p>
            ) : (
                <div className="rounded border border-edge bg-surface px-3 py-2">
                    <ul className="flex flex-col gap-1.5 text-sm">
                        {rows.map((row) => (
                            <li key={row.repo} className="flex flex-col gap-1">
                                <div className="flex flex-wrap items-baseline justify-between gap-2">
                                    <span className="min-w-0 break-words font-medium">
                                        {row.repo}
                                    </span>
                                    <span className="flex shrink-0 items-baseline gap-3 text-xs">
                                        <span className="tabular-nums">
                                            <StatValue stat={row.record.commit_contributions} />
                                        </span>
                                        <span className="w-14 text-right tabular-nums text-muted">
                                            {row.percent}
                                        </span>
                                    </span>
                                </div>
                                <div
                                    className="h-2 w-full overflow-hidden rounded-sm bg-black/20"
                                    role="img"
                                    aria-label={`${row.repo}: ${String(row.record.commit_contributions.value)} commit contributions, ${row.percent} of the total`}
                                >
                                    <div
                                        className="h-full rounded-sm"
                                        style={{
                                            width: `${String(row.width * 100)}%`,
                                            backgroundColor: 'var(--l3)',
                                        }}
                                    />
                                </div>
                                {/* Each layer is omitted, not zeroed, when it does
                                    not cover this repository. A layer that is
                                    simply missing must not print as a `0`. */}
                                {row.record.api === undefined &&
                                row.record.local === undefined ? null : (
                                    <div className="flex flex-wrap items-center gap-3 text-xs text-muted">
                                        {row.record.api === undefined ? null : (
                                            <span className="flex items-center gap-1">
                                                API <StatValue stat={row.record.api} />
                                            </span>
                                        )}
                                        {row.record.local === undefined ? null : (
                                            <span className="flex items-center gap-1">
                                                local <StatValue stat={row.record.local} />
                                            </span>
                                        )}
                                    </div>
                                )}
                            </li>
                        ))}
                    </ul>
                    <p className="mt-2 border-t border-edge pt-2 text-xs text-muted">
                        {String(total)} commit contributions across {String(rows.length)}{' '}
                        {rows.length === 1 ? 'repository' : 'repositories'}. The two layers are
                        shown side by side and never added together: a commit on the remote
                        default branch appears in both.
                    </p>
                </div>
            )}
        </section>
    )
}
