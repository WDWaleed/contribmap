/**
 * The year as GitHub draws it, with every guess made visible as one.
 *
 * The rule this component exists to keep is §0 rule 11: a counted cell and a
 * projected cell must never look alike. Colour cannot carry that on its own —
 * both are painted from the same ramp — so a projected cell is hatched, and the
 * hatch is what a reader who cannot separate two greens can still see.
 *
 * Cells are painted from the **level** GitHub returned, through this theme's
 * ramp, not from the colour string it sent beside it. That string is always the
 * light palette, which in dark mode made a quiet day near-white and a busy day
 * dark green (see `lib/palette.ts`).
 *
 * Marking is likewise never colour alone: a text day is ringed, a day the plan
 * has lost or is about to lose is ringed in a different stroke, and a future day
 * carries a corner dot.
 */

import { useEffect, useImperativeHandle, useMemo, useRef, useState } from 'react'

import type { DayReport, YearReport } from '../api/types'
import { inkOn } from '../lib/contrast'
import { ROWS, WEEKDAYS, cellOf, monthLabels, shift } from '../lib/grid'
import { LEVEL_INDEX } from '../lib/levels'
import { colourOf, rampFor } from '../lib/palette'
import type { Palette } from '../lib/palette'
import type { Theme } from '../theme'
import type { ViewMode } from '../lib/view'

/** One cell's geometry, in user units. */
const CELL = 12
const GAP = 3
const STEP = CELL + GAP
const LEFT = 30
const TOP = 18

/** Strokes for the two states that must not be missed. */
const LOST = '#f85149'
const AT_RISK = '#d29922'
const MISMATCH = '#a371f7'

/**
 * What the shell can ask the graph to do.
 *
 * One method, because there is one thing the page needs from outside: the
 * warnings list names a day, and the reader should land on that day's square.
 * Reaching into the DOM from the panel instead would mean two components sharing
 * a `data-date` attribute as if it were an API.
 */
export interface GraphHandle {
    /** Puts the roving cursor on a date and moves focus there. */
    focus: (date: string) => void
}

/** What the graph needs. */
export interface GraphProps {
    report: YearReport
    /** The dark ramp, from the configuration. The light one is fixed. */
    palette: Palette
    /** Which ramp to paint with. */
    theme: Theme
    mode: ViewMode
    /** Draw a `T` on text days, for readers who cannot see the ring. */
    showLetters: boolean
    onOpenDay?: (date: string) => void
    ref?: React.Ref<GraphHandle>
}

/** How one cell is painted. */
interface Paint {
    fill: string
    hatched: boolean
    glyph?: string | undefined
}

/** The colour of a counted day: its level, through the ramp. */
function countedFill(day: DayReport, ramp: Palette): string {
    return day.actual === undefined ? ramp.l0 : colourOf(ramp, LEVEL_INDEX[day.actual.level])
}

/** `diff` mode's three marks, as the command line draws them. */
function diffGlyph(day: DayReport): string | undefined {
    if (day.warnings.includes('mismatch_past')) {
        return '~'
    }
    if (day.role === 'text' && day.target_status !== 'met') {
        return '!'
    }
    if (day.role !== 'text' && (day.actual?.count ?? 0) > 0) {
        return '+'
    }
    return undefined
}

/** How a day is filled in a given reading. */
function paintOf(day: DayReport, mode: ViewMode, ramp: Palette): Paint {
    if (mode === 'diff') {
        return { fill: ramp.l0, hatched: false, glyph: diffGlyph(day) }
    }
    if (mode === 'plan') {
        // The plan names text days, not counts; the intended level of a text day
        // is the top one, because the target is what earns it.
        return {
            fill: day.role === 'text' ? ramp.l4 : ramp.l0,
            hatched: false,
        }
    }
    if (mode === 'actual') {
        return { fill: countedFill(day, ramp), hatched: false }
    }
    // projected: a day where the projection agrees with GitHub keeps the colour
    // its counted level earns, so a projection can never repaint a counted day
    // (D9) — only the hatch can tell the two readings apart.
    if (day.actual && day.projected.count === day.actual.count) {
        return { fill: countedFill(day, ramp), hatched: false }
    }
    return { fill: colourOf(ramp, day.projected.level), hatched: true }
}

/** The stroke a day earns, if any. */
function strokeOf(day: DayReport, fill: string): { color: string; dash?: string } | null {
    if (day.warnings.includes('mismatch_past')) {
        return { color: MISMATCH }
    }
    if (day.warnings.includes('text_level_lost')) {
        return { color: LOST }
    }
    if (day.warnings.includes('text_level_at_risk')) {
        return { color: AT_RISK, dash: '3 2' }
    }
    if (day.role === 'text') {
        return { color: inkOn(fill) }
    }
    return null
}

/** The sentence a cell says, to a screen reader and to a hover. */
function labelOf(day: DayReport, model: string): string {
    const parts = [day.date]
    if (day.actual) {
        parts.push(`${String(day.actual.count)} contributions (GitHub)`)
        parts.push(`level ${String(LEVEL_INDEX[day.actual.level])}`)
    } else {
        parts.push('no GitHub figures')
    }
    if (day.role === 'text') {
        parts.push(`text day ${day.target_status ?? 'not yet due'}`)
    }
    const actual = day.actual?.count ?? 0
    if (day.projected.count !== actual) {
        parts.push(
            `${String(day.projected.count)} projected ` +
                `(actual ${String(actual)} + unpushed ${String(day.local.unpushed)} ` +
                `+ pending ${String(day.local.pending)} ` +
                `+ unreflected ${String(day.local.unreflected?.value ?? 0)})`,
        )
        parts.push(`level ${String(day.projected.level)} (projected, ${model})`)
    }
    for (const warning of day.warnings) {
        parts.push(warning)
    }
    return parts.join(' · ')
}

/** The year graph. */
export function Graph({
    report,
    palette,
    theme,
    mode,
    showLetters,
    onOpenDay,
    ref,
}: GraphProps) {
    const ramp = rampFor(theme, palette)
    const dates = useMemo(() => report.days.map((day) => day.date), [report.days])
    const byDate = useMemo(
        () => new Map(report.days.map((day) => [day.date, day])),
        [report.days],
    )
    const labels = useMemo(() => monthLabels(dates, report.grid), [dates, report.grid])
    const width = LEFT + report.grid.columns * STEP
    const height = TOP + ROWS * STEP

    // Roving tabindex: one cell is reachable by Tab, the arrows move between
    // them. Starting on the first text day means a keyboard user lands on the
    // part of the year that is actually being worked.
    const [focused, setFocused] = useState(
        () => report.days.find((day) => day.role === 'text')?.date ?? dates[0] ?? '',
    )
    const wantFocus = useRef(false)
    const svgRef = useRef<SVGSVGElement | null>(null)

    useEffect(() => {
        if (!wantFocus.current) {
            return
        }
        wantFocus.current = false
        svgRef.current?.querySelector<SVGGElement>(`[data-date="${focused}"]`)?.focus()
    }, [focused])

    // Moving the cursor from outside: focus immediately, then let the roving
    // state follow, so a second click on the same warning still moves focus.
    useImperativeHandle(
        ref,
        () => ({
            focus: (date: string) => {
                if (!byDate.has(date)) {
                    return
                }
                setFocused(date)
                svgRef.current?.querySelector<SVGGElement>(`[data-date="${date}"]`)?.focus()
            },
        }),
        [byDate],
    )

    /** Moves the roving cursor, if the destination is inside the year. */
    function moveTo(date: string) {
        if (!byDate.has(date)) {
            return
        }
        wantFocus.current = true
        setFocused(date)
    }

    function onKeyDown(event: React.KeyboardEvent<SVGGElement>, date: string) {
        const steps: Record<string, number> = {
            ArrowRight: 1,
            ArrowLeft: -1,
            ArrowDown: ROWS,
            ArrowUp: -ROWS,
        }
        const step = steps[event.key]
        if (step !== undefined) {
            event.preventDefault()
            moveTo(shift(date, step))
            return
        }
        if (event.key === 'Home') {
            event.preventDefault()
            moveTo(dates[0] ?? date)
            return
        }
        if (event.key === 'End') {
            event.preventDefault()
            moveTo(dates[dates.length - 1] ?? date)
            return
        }
        if (event.key === 'Enter' || event.key === ' ') {
            event.preventDefault()
            onOpenDay?.(date)
        }
    }

    return (
        <figure className="m-0 flex flex-col gap-2">
            <figcaption className="sr-only">
                Contribution graph for {String(report.year)}: {String(report.days.length)} days,
                counted cells painted from GitHub&rsquo;s level in this theme&rsquo;s palette,
                projected cells hatched.
            </figcaption>
            <div className="overflow-x-auto">
                <svg
                    ref={svgRef}
                    viewBox={`0 0 ${String(width)} ${String(height)}`}
                    className="min-w-[640px]"
                    role="group"
                    aria-label="Contribution graph"
                >
                    {labels.map((label) => (
                        <text
                            key={`${label.label}-${String(label.column)}`}
                            x={LEFT + label.column * STEP}
                            y={TOP - 6}
                            className="fill-muted"
                            fontSize={9}
                        >
                            {label.label}
                        </text>
                    ))}
                    {WEEKDAYS.map((weekday) => (
                        <text
                            key={weekday.label}
                            x={0}
                            y={TOP + weekday.row * STEP + CELL - 2}
                            className="fill-muted"
                            fontSize={9}
                        >
                            {weekday.label}
                        </text>
                    ))}
                    {report.days.map((day) => {
                        const { column, row } = cellOf(day.date, report.grid)
                        const x = LEFT + column * STEP
                        const y = TOP + row * STEP
                        const paint = paintOf(day, mode, ramp)
                        const stroke = strokeOf(day, paint.fill)
                        // A commit dated in the future — what GitHub has not
                        // counted yet. Marking every day after today would put a
                        // dot on all 365 cells of a plan year that is entirely
                        // ahead, which says nothing.
                        const future = day.local.future > 0
                        const label = labelOf(day, report.model.name)
                        return (
                            <g
                                key={day.date}
                                data-date={day.date}
                                role="button"
                                tabIndex={day.date === focused ? 0 : -1}
                                aria-label={label}
                                onClick={() => {
                                    onOpenDay?.(day.date)
                                }}
                                onKeyDown={(event) => {
                                    onKeyDown(event, day.date)
                                }}
                                className="cursor-pointer focus:outline-none focus-visible:opacity-100"
                            >
                                <title>{label}</title>
                                <rect
                                    x={x}
                                    y={y}
                                    width={CELL}
                                    height={CELL}
                                    rx={2}
                                    fill={paint.fill}
                                    stroke={stroke?.color}
                                    strokeWidth={stroke ? 2 : 0}
                                    strokeDasharray={stroke?.dash}
                                />
                                {paint.hatched ? (
                                    <path
                                        data-hatch="true"
                                        d={`M ${String(x + 1)} ${String(y + 9)} l 8 -8 M ${String(x + 3)} ${String(y + 11)} l 8 -8`}
                                        stroke={inkOn(paint.fill)}
                                        strokeWidth={1.2}
                                        opacity={0.75}
                                        fill="none"
                                        pointerEvents="none"
                                    />
                                ) : null}
                                {future ? (
                                    <circle
                                        data-future="true"
                                        cx={x + CELL - 2.5}
                                        cy={y + 2.5}
                                        r={1.5}
                                        fill={inkOn(paint.fill)}
                                        pointerEvents="none"
                                    />
                                ) : null}
                                {showLetters && day.role === 'text' ? (
                                    <text
                                        x={x + CELL / 2}
                                        y={y + CELL - 3}
                                        textAnchor="middle"
                                        fontSize={9}
                                        fontWeight={600}
                                        fill={inkOn(paint.fill)}
                                        pointerEvents="none"
                                    >
                                        T
                                    </text>
                                ) : null}
                                {paint.glyph !== undefined ? (
                                    <text
                                        x={x + CELL / 2}
                                        y={y + CELL - 3}
                                        textAnchor="middle"
                                        fontSize={10}
                                        fill="var(--ink)"
                                        pointerEvents="none"
                                    >
                                        {paint.glyph}
                                    </text>
                                ) : null}
                            </g>
                        )
                    })}
                </svg>
            </div>
            <Legend palette={ramp} mode={mode} />
        </figure>
    )
}

/** Less → More, and what the hatch means. */
function Legend({ palette, mode }: { palette: Palette; mode: ViewMode }) {
    const keys: (keyof Palette)[] = ['l0', 'l1', 'l2', 'l3', 'l4']
    return (
        <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted">
            <span className="flex items-center gap-1">
                Less
                {keys.map((key) => (
                    <span
                        key={key}
                        aria-hidden="true"
                        className="size-3 rounded-sm"
                        style={{ backgroundColor: palette[key] }}
                    />
                ))}
                More
            </span>
            {mode === 'projected' ? (
                <span className="flex items-center gap-1">
                    <svg width={12} height={12} aria-hidden="true">
                        <rect width={12} height={12} rx={2} fill={palette.l3} />
                        <path
                            d="M 1 9 l 8 -8 M 3 11 l 8 -8"
                            stroke={inkOn(palette.l3)}
                            strokeWidth={1.2}
                            opacity={0.75}
                            fill="none"
                        />
                    </svg>
                    projected (hatched, not counted)
                </span>
            ) : null}
            {mode === 'diff' ? (
                <span className="flex items-center gap-2">
                    <span>
                        <strong>!</strong> short
                    </span>
                    <span>
                        <strong>+</strong> stray
                    </span>
                    <span>
                        <strong>~</strong> mismatch
                    </span>
                </span>
            ) : null}
            <span className="flex items-center gap-1">
                <svg width={12} height={12} aria-hidden="true">
                    <rect
                        x={1}
                        y={1}
                        width={10}
                        height={10}
                        rx={2}
                        fill={palette.l2}
                        stroke="var(--ink)"
                        strokeWidth={2}
                    />
                </svg>
                text day
            </span>
        </div>
    )
}
