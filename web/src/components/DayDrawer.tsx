/**
 * One day, in full: what GitHub counted, what the clones hold, what the model
 * expects, and whether the first two agree.
 *
 * The four sections are separate on purpose. A reader who wants to know "did I
 * hit the target" reads the first; a reader who wants to know "did my commit
 * count" reads the second; the third is the only one that is an estimate, and it
 * is labelled as one and hidden when it has nothing to add; the fourth is where
 * the tool admits what it could not compare.
 *
 * The drawer is a dialog: Escape closes it, focus is trapped inside while it is
 * open, and focus returns to the cell it came from. It is fetched per day rather
 * than derived from the year report, because the year report carries a day's
 * totals and the drawer needs its evidence.
 *
 * U5 of the web UI overhaul (style_guide.md §6.11): a 540px panel with a fixed
 * header (date, role, icon close), the four sections as cards with
 * SectionHeaders, and commit rows with mono time, chips and a copy button.
 */

import { useEffect, useRef, useState } from 'react'
import type { KeyboardEvent as ReactKeyboardEvent, ReactNode } from 'react'

import type {
    DayByType,
    DayDetail,
    DayReport,
    LocalCommit,
    ModelReport,
    RepoDay,
    TypeItem,
} from '../api/types'
import {
    ELIGIBILITY_LABEL,
    STATE_LABEL,
    STATE_TONE,
    clockOf,
    eligibilityTitle,
    hintOf,
    reconciliationLine,
    shortSha,
} from '../lib/day'
import { LEVEL_INDEX } from '../lib/levels'
import { levelVariable } from '../lib/palette'
import { Marker, ProvenanceBadge } from './Badge'
import { CloseIcon } from './icons'
import { Card } from './ui/Card'
import { IconButton } from './ui/IconButton'
import { SectionHeader } from './ui/SectionHeader'

/** Everything inside the dialog that a Tab may land on. */
const FOCUSABLE = 'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])'

/** What the drawer needs. */
export interface DayDrawerProps {
    /** The day being shown. */
    date: string
    /** The day's line from the year report, for the projection's terms. */
    entry: DayReport | undefined
    /** The detail payload, once it has arrived. */
    detail: DayDetail | null
    loading: boolean
    error: string | null
    model: ModelReport
    onClose: () => void
}

/** The drawer. */
export function DayDrawer({
    date,
    entry,
    detail,
    loading,
    error,
    model,
    onClose,
}: DayDrawerProps) {
    const panel = useRef<HTMLDivElement | null>(null)
    // The cell that opened the drawer, so closing it puts the reader back where
    // they were rather than at the top of the page.
    const opener = useRef<Element | null>(null)

    useEffect(() => {
        opener.current = document.activeElement
        panel.current?.focus()
        return () => {
            const node = opener.current
            // `instanceof HTMLElement` is not enough: a cell in the graph is an
            // `SVGGElement`, and the narrow check silently dropped it, so closing
            // the drawer from a cell left focus on the body and the reader had to
            // Tab in from the top of the page to get back.
            if (node instanceof HTMLElement || node instanceof SVGElement) {
                node.focus()
            }
        }
    }, [])

    function onKeyDown(event: ReactKeyboardEvent<HTMLDivElement>) {
        if (event.key === 'Escape') {
            event.preventDefault()
            onClose()
            return
        }
        if (event.key !== 'Tab') {
            return
        }
        const inside = panel.current?.querySelectorAll<HTMLElement>(FOCUSABLE)
        if (inside === undefined || inside.length === 0) {
            return
        }
        const first = inside[0]
        const last = inside[inside.length - 1]
        if (first === undefined || last === undefined) {
            return
        }
        const leavingBackwards = event.shiftKey && document.activeElement === first
        const leavingForwards = !event.shiftKey && document.activeElement === last
        if (leavingBackwards || leavingForwards) {
            event.preventDefault()
            ;(leavingBackwards ? last : first).focus()
        }
    }

    return (
        <div
            className="fixed inset-0 z-30 flex justify-end bg-black/60 backdrop-blur-[2px]"
            onKeyDown={onKeyDown}
            onClick={onClose}
        >
            <div
                ref={panel}
                role="dialog"
                aria-modal="true"
                aria-labelledby="day-drawer-title"
                tabIndex={-1}
                className="flex h-full w-full max-w-[540px] flex-col overflow-hidden border-l border-edge bg-canvas shadow-drawer focus:outline-none"
                onClick={(event) => {
                    event.stopPropagation()
                }}
            >
                <header className="flex items-start justify-between gap-3 border-b border-edge px-5 py-4">
                    <div className="flex flex-col gap-0.5">
                        <h2
                            id="day-drawer-title"
                            className="text-xl leading-7 font-semibold tabular-nums"
                        >
                            {date}
                        </h2>
                        <p className="text-xs text-muted">{roleOf(entry?.role)}</p>
                    </div>
                    <IconButton aria-label="close the day detail" onClick={onClose}>
                        <CloseIcon />
                    </IconButton>
                </header>

                <div className="flex flex-1 flex-col gap-3 overflow-y-auto px-5 py-4">
                    {error === null ? null : (
                        <p
                            role="alert"
                            className="rounded-control border border-crit/40 bg-crit-soft px-3 py-2 text-sm text-crit"
                        >
                            {error}
                        </p>
                    )}

                    {loading ? (
                        <p role="status" className="text-sm text-muted">
                            Reading {date} from the server…
                        </p>
                    ) : null}

                    {detail === null ? null : (
                        <>
                            <Actual detail={detail} />
                            <Local detail={detail} />
                            <Projection detail={detail} entry={entry} model={model} />
                            <Reconciliation detail={detail} />
                        </>
                    )}
                </div>
            </div>
        </div>
    )
}

/** What GitHub counted. */
function Actual({ detail }: { detail: DayDetail }) {
    return (
        <Section title="GitHub (actual)">
            {detail.actual === undefined ? (
                <p className="text-sm text-muted">
                    GitHub has no figures for this day in this report.
                </p>
            ) : (
                <>
                    <p className="flex flex-wrap items-baseline gap-2 text-sm">
                        <span className="text-lg font-medium tabular-nums">
                            {detail.actual.count}
                        </span>
                        <span className="text-muted">
                            contributions · level {LEVEL_INDEX[detail.actual.level]}
                        </span>
                        <span
                            aria-hidden="true"
                            className="size-3 rounded-[3px] border border-edge"
                            // The theme's own ramp, so the swatch matches the cell
                            // in the graph. GitHub's returned string is printed
                            // beside it, but it is always the light palette and is
                            // not what the cell is painted with.
                            style={{
                                backgroundColor: levelVariable(
                                    LEVEL_INDEX[detail.actual.level],
                                ),
                            }}
                        />
                        <code
                            className="font-mono text-xs text-muted"
                            title="the colour GitHub returned"
                        >
                            {detail.actual.color}
                        </code>
                        <ProvenanceBadge provenance={detail.actual.provenance} />
                    </p>
                    {detail.repos_api.length === 0 ? null : (
                        <table className="mt-2 w-full text-sm">
                            <thead>
                                <tr className="text-left text-xs tracking-wide text-muted uppercase">
                                    <th scope="col" className="pb-1 font-normal">
                                        repository
                                    </th>
                                    <th scope="col" className="pb-1 text-right font-normal">
                                        commits
                                    </th>
                                </tr>
                            </thead>
                            <tbody>
                                {detail.repos_api.map((repo) => (
                                    <tr key={repo.repo} className="border-t border-edge/60">
                                        <td className="py-1 break-all">{repo.repo}</td>
                                        <td className="py-1 text-right tabular-nums">
                                            {repo.commit_count}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    )}
                    {detail.not_itemised === undefined ? null : (
                        <p className="mt-2 flex items-center gap-2 text-xs text-muted">
                            <span className="tabular-nums">{detail.not_itemised}</span>
                            contributions no repository explains
                            <Marker kind="uncertain" />
                        </p>
                    )}
                    {detail.by_type === undefined ? null : <ByType byType={detail.by_type} />}
                </>
            )}
        </Section>
    )
}

/**
 * What the day's non-commit contributions were, type by type (M7.3).
 *
 * Each count is printed with its own completeness, because a type that could
 * not be read in full yields a floor and a floor read as a total is the mistake
 * the model exists to prevent. The remainder appears only when the itemisation
 * can speak for the whole day; when it cannot, the drawer says nothing rather
 * than printing a zero that would mean something else.
 */
function ByType({ byType }: { byType: DayByType }) {
    return (
        <div className="mt-3">
            <table className="w-full text-sm">
                <thead>
                    <tr className="text-left text-xs tracking-wide text-muted uppercase">
                        <th scope="col" className="pb-1 font-normal">
                            type
                        </th>
                        <th scope="col" className="pb-1 text-right font-normal">
                            count
                        </th>
                        <th scope="col" className="pb-1 text-right font-normal">
                            completeness
                        </th>
                    </tr>
                </thead>
                <tbody>
                    {byType.counts.map((row) => (
                        <tr key={row.kind} className="border-t border-edge/60">
                            <td className="py-1">{row.label}</td>
                            <td className="py-1 text-right tabular-nums">{row.count}</td>
                            <td
                                className={`py-1 text-right text-xs ${
                                    row.completeness === 'complete' ? 'text-muted' : 'text-warn'
                                }`}
                            >
                                {row.completeness}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
            {byType.unattributed === undefined ? null : (
                <p className="mt-1 flex items-center gap-2 text-xs text-muted">
                    <span className="tabular-nums">{byType.unattributed}</span>
                    contributions no type explains
                    <Marker kind="uncertain" />
                </p>
            )}
            {byType.items.length === 0 ? null : (
                <ul className="mt-2 space-y-1">
                    {byType.items.map((item) => (
                        <li key={`${item.kind}-${item.url}`} className="text-xs break-words">
                            <TypeItemTitle item={item} />
                            <span className="text-muted"> · {item.repo}</span>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    )
}

/**
 * A contribution's title, linked when the server gave an http(s) url.
 *
 * The scheme is checked rather than trusted: the url is whatever GitHub
 * returned, and `javascript:` in an `href` is a script the drawer would run.
 */
function TypeItemTitle({ item }: { item: TypeItem }) {
    const linkable = item.url.startsWith('https://') || item.url.startsWith('http://')
    if (!linkable) {
        return <span>{item.title}</span>
    }
    return (
        <a
            href={item.url}
            target="_blank"
            rel="noreferrer"
            className="text-accent hover:underline"
        >
            {item.title}
        </a>
    )
}

/** What the clones hold, commit by commit. */
function Local({ detail }: { detail: DayDetail }) {
    const [copied, setCopied] = useState<string | null>(null)
    const last = detail.local.last_commit?.sha

    function copy(sha: string) {
        const clipboard: Clipboard | undefined = navigator.clipboard
        if (clipboard === undefined) {
            return
        }
        void clipboard
            .writeText(sha)
            .then(() => {
                setCopied(sha)
            })
            .catch(() => {
                setCopied(null)
            })
    }

    return (
        <Section title="Local clones">
            {detail.local.repos.length === 0 ? (
                <p className="text-sm text-muted">
                    No clone in the scan holds a commit on this day.
                </p>
            ) : (
                detail.local.repos.map((repo) => (
                    <div key={repo.repo} className="mt-3 first:mt-0">
                        <h4 className="text-[13px] font-medium break-all">{repo.repo}</h4>
                        <ul className="mt-1.5 space-y-2">
                            {repo.commits.map((commit) => (
                                <li
                                    key={commit.sha}
                                    data-last={commit.sha === last ? 'true' : undefined}
                                    className={`rounded-control border px-3 py-2 text-sm transition-colors duration-150 ${
                                        commit.sha === last
                                            ? 'border-accent/50 bg-accent-soft'
                                            : 'border-edge/70 hover:bg-surface-2'
                                    }`}
                                >
                                    <div className="flex flex-wrap items-center gap-2 text-xs">
                                        <CommitClock authoredAt={commit.authored_at} />
                                        <span
                                            className={`rounded-full border px-1.5 py-px ${STATE_TONE[commit.state]}`}
                                            title={stateTitle(commit)}
                                        >
                                            {STATE_LABEL[commit.state]}
                                        </span>
                                        <EligibilityMark commit={commit} />
                                        {commit.future ? (
                                            <span
                                                className="rounded-full border border-dashed border-edge px-1.5 py-px text-muted"
                                                title="Authored after today: GitHub cannot have counted it."
                                            >
                                                future
                                            </span>
                                        ) : null}
                                        {commit.is_merge ? (
                                            <span className="text-muted" title="a merge commit">
                                                merge
                                            </span>
                                        ) : null}
                                        <span className="text-muted break-all">
                                            on {commit.source_ref}
                                        </span>
                                    </div>
                                    <p className="mt-1 break-words">{commit.subject}</p>
                                    <div className="mt-1 flex items-center gap-2 text-xs text-muted">
                                        <code className="font-mono">
                                            {shortSha(commit.sha)}
                                        </code>
                                        <button
                                            type="button"
                                            className="rounded-control border border-edge px-1.5 py-0.5 hover:bg-surface-3"
                                            onClick={() => {
                                                copy(commit.sha)
                                            }}
                                            aria-label={`copy the full SHA of ${shortSha(commit.sha)}`}
                                        >
                                            {copied === commit.sha ? 'copied' : 'copy'}
                                        </button>
                                        {commit.sha === last ? (
                                            <span>last commit of the day</span>
                                        ) : null}
                                    </div>
                                </li>
                            ))}
                        </ul>
                    </div>
                ))
            )}
        </Section>
    )
}

/** The time a commit was authored at, with the offset it was written in. */
function CommitClock({ authoredAt }: { authoredAt: string }) {
    const { time, offset } = clockOf(authoredAt)
    return (
        <span className="font-mono tabular-nums" title={authoredAt}>
            <span>{time}</span> <span className="text-muted">{offset}</span>
        </span>
    )
}

/** Why a commit does or does not count. */
function EligibilityMark({ commit }: { commit: LocalCommit }) {
    const tone =
        commit.eligibility === 'eligible'
            ? 'border-edge text-muted'
            : commit.eligibility === 'ineligible'
              ? 'border-crit/40 bg-crit-soft text-crit'
              : 'border-warn/40 bg-warn-soft text-warn'
    return (
        <span
            className={`rounded-full border px-1.5 py-px ${tone}`}
            title={eligibilityTitle(commit)}
        >
            {ELIGIBILITY_LABEL[commit.eligibility]}
        </span>
    )
}

/**
 * What the model expects, when that differs from what GitHub counted.
 *
 * Hidden when the two agree: a projection that repeats a count teaches the
 * reader to treat projections as counts.
 */
function Projection({
    detail,
    entry,
    model,
}: {
    detail: DayDetail
    entry: DayReport | undefined
    model: ModelReport
}) {
    const counted = detail.actual?.count ?? 0
    if (detail.projected.count === counted) {
        return null
    }
    const terms = [
        `actual ${counted}`,
        `unpushed ${entry?.local.unpushed ?? 0}`,
        `pending ${entry?.local.pending ?? 0}`,
        `unreflected ${entry?.local.unreflected?.value ?? 0}`,
    ]
    return (
        <Section title="Projection">
            <p className="flex flex-wrap items-baseline gap-2 text-sm">
                <span className="text-lg font-medium tabular-nums">
                    {detail.projected.count}
                </span>
                <span className="text-muted">projected · level {detail.projected.level}</span>
                <ProvenanceBadge provenance={detail.projected.provenance} />
            </p>
            <p className="mt-1 font-mono text-xs text-muted">{terms.join(' + ')}</p>
            <p className="mt-1 text-xs text-muted">
                projected by {model.name} · fit {fitOf(model.historical_fit)} historical /{' '}
                {fitOf(model.holdout_fit)} holdout over {model.n_train} active days
            </p>
            <p className="mt-1 flex flex-wrap items-center gap-2 text-xs text-muted">
                {/* A commit-only run has no GitHub layer, so "incomplete" would
                    describe a failure that did not happen; the commit-only
                    marker below says the true reason. */}
                {detail.projected.incomplete && !detail.projected.commits_only ? (
                    <Marker kind="incomplete" />
                ) : null}
                {detail.projected.commits_only ? <Marker kind="commits-only" /> : null}
                {detail.projected.uncertain > 0 ? (
                    <span className="tabular-nums">
                        {detail.projected.uncertain} counted as uncertain
                    </span>
                ) : null}
            </p>
        </Section>
    )
}

/** Whether the two layers agree, repository by repository. */
function Reconciliation({ detail }: { detail: DayDetail }) {
    return (
        <Section title="Reconciliation">
            {detail.reconciliation.repos.length === 0 ? (
                <p className="text-sm text-muted">
                    No clone holds this day, so there is nothing to compare.
                </p>
            ) : (
                <ul className="space-y-2">
                    {detail.reconciliation.repos.map((repo) => (
                        <li key={`${repo.repo}-${repo.date}`}>
                            <RepoComparison repo={repo} />
                        </li>
                    ))}
                </ul>
            )}
        </Section>
    )
}

/** One repository's comparison, with what it could not see. */
function RepoComparison({ repo }: { repo: RepoDay }) {
    return (
        <div className="text-sm">
            <p className="break-all">{repo.repo}</p>
            <p className="font-mono text-xs text-muted tabular-nums">
                {reconciliationLine(repo)}
            </p>
            {repo.reason_hint.length === 0 ? null : (
                <ul className="mt-1 list-disc pl-4 text-xs text-muted">
                    {repo.reason_hint.map((token) => (
                        <li key={token}>{hintOf(token)}</li>
                    ))}
                </ul>
            )}
        </div>
    )
}

/** A titled block of the drawer. */
function Section({ title, children }: { title: string; children: ReactNode }) {
    // A `<section>` is a landmark only once it has a name, and these four are
    // exactly the landmarks a screen-reader user wants to jump between.
    const id = `day-${title.toLowerCase().replaceAll(/[^a-z0-9]+/g, '-')}`
    return (
        <section aria-labelledby={id}>
            <Card className="p-4">
                <SectionHeader id={id} title={title} as="h3" />
                <div className="mt-2">{children}</div>
            </Card>
        </section>
    )
}

/** The state badge's tooltip: where the commit was found and how it stands. */
function stateTitle(commit: LocalCommit): string {
    const base =
        commit.state === 'on_remote_default_branch'
            ? 'Reachable from the remote default branch: GitHub counts it.'
            : commit.state === 'unpushed'
              ? 'Committed locally but not pushed: GitHub cannot count it yet.'
              : 'Committed on a branch that is not merged into the default branch.'
    return commit.future ? `${base} Dated after today.` : base
}

/** A fit, or an honest dash. */
function fitOf(value: number | undefined): string {
    return value === undefined ? '—' : value.toFixed(2)
}

/** The plan's word for a day. */
function roleOf(role: DayReport['role'] | undefined): string {
    if (role === 'text') {
        return 'a text day in the plan'
    }
    if (role === 'background') {
        return 'a background day in the plan'
    }
    if (role === 'unplanned') {
        return 'not in the plan'
    }
    return 'not part of this year'
}
