/**
 * The page once the data is in: what the year looks like, and what it cannot see.
 *
 * The shell owns nothing but presentation. Every number it shows arrives already
 * classified, so a projected count cannot be printed as if it were counted: the
 * badge is part of the component that prints it, not a decision made here.
 *
 * The only state it keeps is the graph's ref, because the warnings list needs to
 * move the graph's cursor to a day. That is one component asking another for a
 * thing only it can do, and the ref is how the two say so out loud.
 */

import { useRef } from 'react'

import type { DayDetail, EffectiveConfig, Health, YearReport } from '../api/types'
import { notesOf } from '../lib/notes'
import type { ViewState } from '../lib/view'
import { About } from './About'
import { DataAgeBadge, ProjectedBadge } from './Badge'
import { Controls } from './Controls'
import { DayDrawer } from './DayDrawer'
import { Distribution } from './Distribution'
import { Graph, type GraphHandle } from './Graph'
import { MoonIcon, SunIcon } from './icons'
import { Notice } from './Notice'
import { Notices } from './Notices'
import { Summary } from './Summary'
import { IconButton } from './ui/IconButton'
import { Warnings } from './Warnings'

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
    const graph = useRef<GraphHandle | null>(null)

    return (
        <div className="mx-auto flex min-h-full max-w-5xl flex-col gap-5 p-6">
            <header className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-3">
                    <BrandMark />
                    <div className="flex flex-col gap-0.5">
                        <h1 className="text-xl leading-7 font-semibold tracking-tight">
                            contribmap
                        </h1>
                        <p className="text-[13px] text-muted">
                            {report.year} · target {String(report.target)} ·{' '}
                            {sourceLabel(report.source)}
                        </p>
                    </div>
                </div>
                <div className="flex flex-wrap items-center gap-2">
                    <DataAgeBadge fetchedAt={report.actual_fetched_at} stale={report.stale} />
                    <ProjectedBadge model={report.model} />
                    <IconButton
                        aria-label={`Switch to ${theme === 'dark' ? 'light' : 'dark'} theme`}
                        onClick={onToggleTheme}
                    >
                        {theme === 'dark' ? <MoonIcon /> : <SunIcon />}
                    </IconButton>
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
                ref={graph}
                report={report}
                palette={config.palette}
                theme={theme}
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

            <Summary report={report} onOpenDay={onOpenDay} />

            <Warnings
                warnings={report.warnings}
                onFocusDay={(date) => {
                    graph.current?.focus(date)
                }}
            />

            <Distribution report={report} />

            <Notices report={report} />

            <footer className="mt-auto flex flex-wrap items-center gap-x-4 gap-y-1 border-t border-edge pt-4 text-xs text-muted">
                <span>contribmap {health.version}</span>
                <span>schema {String(health.schema_version)}</span>
                <span>{report.viewer.login}</span>
                {config.redact ? <span>redacted</span> : null}
                <About />
            </footer>
        </div>
    )
}

/** A tiny contribution grid: the product's mark. */
function BrandMark() {
    const levels = [1, 0, 2, 0, 3, 1, 2, 1, 4]
    return (
        <svg
            width="28"
            height="28"
            viewBox="0 0 28 28"
            aria-hidden="true"
            focusable="false"
            className="shrink-0"
        >
            {levels.map((level, index) => (
                <rect
                    key={index}
                    x={2 + (index % 3) * 8}
                    y={2 + Math.floor(index / 3) * 8}
                    width="6"
                    height="6"
                    rx="1.5"
                    fill={`var(--l${String(level)})`}
                />
            ))}
        </svg>
    )
}

function sourceLabel(source: YearReport['source']): string {
    return source === 'both'
        ? 'GitHub + local clones'
        : source === 'github'
          ? 'GitHub only'
          : 'local only'
}
