/**
 * The two lists a reader needs when a number looks wrong.
 *
 * Both are about commits that exist and do not count. One is a filter the user
 * chose (`local.emails`), the other is data the local layer has never had (a
 * clone). Neither is an error, and neither may be silently dropped — D6 says the
 * ignored bucket is listed with counts per repository, and the not-cloned list
 * is what stops "GitHub counted 30, I see 28" from being a mystery.
 */

import type { YearReport } from '../api/types'
import { ignoredEmail } from '../lib/panels'

/** The lists, or nothing at all when both are empty. */
export function Notices({ report }: { report: YearReport }) {
    const ignored = ignoredEmail(report)
    const notCloned = report.not_cloned

    if (ignored.length === 0 && notCloned.length === 0) {
        return null
    }

    return (
        <div className="grid gap-3 sm:grid-cols-2">
            {ignored.length === 0 ? null : (
                <section
                    aria-labelledby="ignored-heading"
                    className="rounded border border-edge bg-surface px-3 py-2"
                >
                    <h2
                        id="ignored-heading"
                        className="mb-1 text-xs font-semibold uppercase tracking-wide text-muted"
                    >
                        Commits ignored by e-mail
                    </h2>
                    <p className="mb-2 text-xs text-muted">
                        Their author address is not one of the addresses you listed for this
                        account, so they are not counted. The scan totals{' '}
                        {String(ignored.reduce((sum, row) => sum + row.count, 0))}.
                    </p>
                    <ul className="flex flex-col gap-1 text-sm">
                        {ignored.map((row) => (
                            <li
                                key={row.repo}
                                className="flex items-baseline justify-between gap-2"
                            >
                                <span className="min-w-0 break-words">{row.repo}</span>
                                <span className="tabular-nums text-muted">
                                    {String(row.count)}
                                </span>
                            </li>
                        ))}
                    </ul>
                </section>
            )}

            {notCloned.length === 0 ? null : (
                <section
                    aria-labelledby="not-cloned-heading"
                    className="rounded border border-edge bg-surface px-3 py-2"
                >
                    <h2
                        id="not-cloned-heading"
                        className="mb-1 text-xs font-semibold uppercase tracking-wide text-muted"
                    >
                        Repositories without a local clone
                    </h2>
                    <p className="mb-2 text-xs text-muted">
                        GitHub counts their commits; the local layer cannot see them, so they
                        are absent from every local and projected figure.
                    </p>
                    <ul className="flex flex-col gap-1 text-sm">
                        {notCloned.map((repo) => (
                            <li key={repo} className="break-words">
                                {repo}
                            </li>
                        ))}
                    </ul>
                </section>
            )}
        </div>
    )
}
