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
 *
 * U4 of the web UI overhaul (style_guide.md §6.10): rounded bars on a
 * surface-2 track, the repository and share row, and API/local as small chips.
 */

import type { YearReport } from '../api/types'
import { distribution, distributionTotal } from '../lib/panels'
import { StatValue } from './Badge'
import { Card } from './ui/Card'
import { SectionHeader } from './ui/SectionHeader'

/** The panel. */
export function Distribution({ report }: { report: YearReport }) {
    const rows = distribution(report)
    const total = distributionTotal(report)

    return (
        <section aria-labelledby="distribution-heading" className="flex flex-col gap-2">
            <SectionHeader
                id="distribution-heading"
                title="Commit contributions on the text days"
                meta="commit-only — issues, reviews and pull requests are not attributed to a repository"
            />

            {rows.length === 0 ? (
                <Card className="px-4 py-3 text-sm text-muted">
                    No commit contributions found on text days.
                </Card>
            ) : (
                <Card className="px-4 py-3">
                    <ul className="flex flex-col gap-2.5 text-sm">
                        {rows.map((row) => (
                            <li key={row.repo} className="flex flex-col gap-1.5">
                                <div className="flex flex-wrap items-baseline justify-between gap-2">
                                    <span className="min-w-0 text-[13px] font-medium break-words">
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
                                    className="h-2 w-full overflow-hidden rounded-full bg-surface-2"
                                    role="img"
                                    aria-label={`${row.repo}: ${String(row.record.commit_contributions.value)} commit contributions, ${row.percent} of the total`}
                                >
                                    <div
                                        className="h-full rounded-full bg-l3"
                                        style={{
                                            width: `${String(row.width * 100)}%`,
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
                                            <span className="flex items-center gap-1.5">
                                                <span className="rounded border border-edge px-1 py-px text-[10px] tracking-wide uppercase">
                                                    API
                                                </span>
                                                <StatValue stat={row.record.api} />
                                            </span>
                                        )}
                                        {row.record.local === undefined ? null : (
                                            <span className="flex items-center gap-1.5">
                                                <span className="rounded border border-edge px-1 py-px text-[10px] tracking-wide uppercase">
                                                    local
                                                </span>
                                                <StatValue stat={row.record.local} />
                                            </span>
                                        )}
                                    </div>
                                )}
                            </li>
                        ))}
                    </ul>
                    <p className="mt-3 border-t border-edge pt-2 text-xs text-muted">
                        {String(total)} commit contributions across {String(rows.length)}{' '}
                        {rows.length === 1 ? 'repository' : 'repositories'}. The two layers are
                        shown side by side and never added together: a commit on the remote
                        default branch appears in both.
                    </p>
                </Card>
            )}
        </section>
    )
}
