/**
 * The page once the data is in: what the year looks like, and what it cannot see.
 *
 * The shell owns nothing but presentation. Every number it shows arrives already
 * classified, so a projected count cannot be printed as if it were counted: the
 * badge is part of the component that prints it, not a decision made here.
 */

import type { EffectiveConfig, Health, YearReport } from '../api/types'
import { notesOf } from '../lib/notes'
import { DataAgeBadge, Marker, ProjectedBadge, StatValue } from './Badge'
import { Notice } from './Notice'

/** What the shell renders. */
export interface ShellProps {
    health: Health
    config: EffectiveConfig
    report: YearReport
    theme: 'dark' | 'light'
    onToggleTheme: () => void
    onReload: () => void
    busy: boolean
}

/** The shell. */
export function Shell({
    health,
    config,
    report,
    theme,
    onToggleTheme,
    onReload,
    busy,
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
                        className="rounded border border-edge px-2 py-1 text-sm hover:bg-surface disabled:opacity-50"
                        onClick={onReload}
                        disabled={busy}
                    >
                        {busy ? 'refreshing…' : 'reload'}
                    </button>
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

            <section className="rounded border border-dashed border-edge p-6 text-sm text-muted">
                The contribution graph lands in M6.3. The data behind it is loaded:{' '}
                {String(report.days.length)} days, {String(report.grid.columns)} columns,
                palette {config.palette.l1}…{config.palette.l4}.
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
