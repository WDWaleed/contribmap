/**
 * The page once the data is in: what the year looks like, and what it cannot see.
 *
 * The shell owns nothing but presentation. Every number it shows arrives already
 * classified, so a projected count cannot be printed as if it were counted: the
 * badge is part of the component that prints it, not a decision made here.
 */

import type { DayDetail, EffectiveConfig, Health, YearReport } from '../api/types'
import { notesOf } from '../lib/notes'
import type { ViewState } from '../lib/view'
import { DataAgeBadge, Marker, ProjectedBadge, StatValue } from './Badge'
import { Controls } from './Controls'
import { DayDrawer } from './DayDrawer'
import { Graph } from './Graph'
import { Notice } from './Notice'

/** What the drawer is doing, if it is open at all. */
export type DayState =
    | { kind: 'closed' }
    | { kind: 'loading'; date: string }
    | { kind: 'ready'; date: string; detail: DayDetail }
    | { kind: 'failed'; date: string; message: string }

/** What the shell renders. */
export interface ShellProps {
    health: Health
    config: EffectiveConfig
    report: YearReport
    theme: 'dark' | 'light'
    view: ViewState
    refreshing: boolean
    rescanning: boolean
    /** The last refusal or failure, shown above the controls. */
    notice: string | null
    /** The day detail, open or closed. */
    day: DayState
    onToggleTheme: () => void
    onViewChange: (next: ViewState) => void
    onRefresh: () => void
    onRescan: () => void
    onOpenDay: (date: string) => void
    onCloseDay: () => void
}

/** The shell. */
export function Shell({
    health,
    config,
    report,
    theme,
    view,
    refreshing,
    rescanning,
    notice,
    day,
    onToggleTheme,
    onViewChange,
    onRefresh,
    onRescan,
    onOpenDay,
    onCloseDay,
}: ShellProps) {
    const notes = notesOf(report, health)
    const next = report.summary.next_text_day_needing_contributions

    return (
        <div className="mx-auto flex min-h-full max-w-5xl flex-col gap-5 p-6">
            <header className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex flex-col gap-1">
                    <h1 className="text-xl font-semibold tracking-tight">contribmap</h1>
                    <p className="text-sm text-muted">
                        {report.year} · target {String(report.target)} ·{' '}
                        {sourceLabel(report.source)}
                    </p>
                </div>
                <div className="flex flex-wrap items-center gap-2">
                    <DataAgeBadge fetchedAt={report.actual_fetched_at} stale={report.stale} />
                    <ProjectedBadge model={report.model} />
                    <button
                        type="button"
                        className="rounded border border-edge px-2 py-1 text-sm hover:bg-surface"
                        onClick={onToggleTheme}
                        aria-label={`Switch to ${theme === 'dark' ? 'light' : 'dark'} theme`}
                    >
                        {theme === 'dark' ? '☾' : '☀'}
                    </button>
                </div>
            </header>

            <Notice notes={notes} />

            {notice === null ? null : (
                <p
                    role="status"
                    className="rounded border border-amber-500/40 bg-amber-500/5 px-3 py-2 text-sm text-amber-300"
                >
                    {notice}
                </p>
            )}

            <Controls
                config={config}
                view={view}
                refreshing={refreshing}
                rescanning={rescanning}
                onChange={onViewChange}
                onRefresh={onRefresh}
                onRescan={onRescan}
            />

            <Graph
                report={report}
                palette={config.palette}
                mode={view.mode}
                showLetters={view.letters}
                onOpenDay={onOpenDay}
            />

            <p className="text-sm text-muted">
                {day.kind === 'closed' ? 'Pick a day to see what it contains.' : null}
            </p>

            {day.kind === 'closed' ? null : (
                <DayDrawer
                    key={day.date}
                    date={day.date}
                    entry={report.days.find((entry) => entry.date === day.date)}
                    detail={day.kind === 'ready' ? day.detail : null}
                    loading={day.kind === 'loading'}
                    error={day.kind === 'failed' ? day.message : null}
                    model={report.model}
                    onClose={onCloseDay}
                />
            )}

            <section aria-label="Progress" className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                <Figure
                    label="text days"
                    value={<StatValue stat={report.summary.text_days_total} />}
                />
                <Figure label="met" value={<StatValue stat={report.summary.text_days_met} />} />
                <Figure
                    label="short"
                    value={<StatValue stat={report.summary.text_days_short} />}
                />
                <Figure
                    label="still needed"
                    value={<StatValue stat={report.summary.shortfall} />}
                />
            </section>

            <section className="flex flex-wrap items-center gap-3 rounded border border-edge bg-surface px-3 py-2 text-sm">
                <span className="text-muted">first text day owed commits</span>
                <span className="font-medium tabular-nums">{next ?? 'none'}</span>
                {report.summary.stray_days.value > 0 ? (
                    <span className="flex items-center gap-1.5 text-muted">
                        <Marker kind="uncertain" />
                        {String(report.summary.stray_days.value)} unplanned days have activity
                    </span>
                ) : null}
            </section>

            <footer className="mt-auto flex flex-wrap gap-4 text-xs text-muted">
                <span>contribmap {health.version}</span>
                <span>schema {String(health.schema_version)}</span>
                <span>{report.viewer.login}</span>
                {config.redact ? <span>redacted</span> : null}
            </footer>
        </div>
    )
}

/** One number with its label. */
function Figure({ label, value }: { label: string; value: React.ReactNode }) {
    return (
        <div className="rounded border border-edge bg-surface px-3 py-2">
            <div className="text-xs uppercase tracking-wide text-muted">{label}</div>
            <div className="text-lg font-medium">{value}</div>
        </div>
    )
}

function sourceLabel(source: YearReport['source']): string {
    return source === 'both'
        ? 'GitHub + local clones'
        : source === 'github'
          ? 'GitHub only'
          : 'local only'
}
