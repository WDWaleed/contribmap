/**
 * The inline icon set (docs/ui_overhaul/style_guide.md §6).
 *
 * Every icon is a 24-grid stroke drawing in `currentColor`, 16px unless asked
 * otherwise, and `aria-hidden`: an icon never carries the name of the control it
 * sits in — the button's `aria-label` or text does. Inline SVG only: the server
 * sends `Content-Security-Policy: default-src 'self'` (D18), and a sprite or an
 * icon font would be one more asset to load for a dozen paths.
 */

import type { ReactNode, SVGProps } from 'react'

/** Props every icon accepts. */
export interface IconProps extends SVGProps<SVGSVGElement> {
    /** Rendered width and height in pixels. */
    size?: number
}

/** The shared frame: the grid, the stroke and the hidden state. */
function Glyph({ size = 16, children, ...rest }: IconProps & { children: ReactNode }) {
    return (
        <svg
            width={size}
            height={size}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={1.75}
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
            focusable="false"
            {...rest}
        >
            {children}
        </svg>
    )
}

/** Sun: switch to the light theme. */
export function SunIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <circle cx="12" cy="12" r="4" />
            <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" />
        </Glyph>
    )
}

/** Moon: switch to the dark theme. */
export function MoonIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
        </Glyph>
    )
}

/** Refresh: refetch from GitHub. */
export function RefreshIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <path d="M23 4v6h-6" />
            <path d="M1 20v-6h6" />
            <path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15" />
        </Glyph>
    )
}

/** Rescan: read the local clones again. */
export function RescanIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <path d="M3 7V5a2 2 0 0 1 2-2h2" />
            <path d="M17 3h2a2 2 0 0 1 2 2v2" />
            <path d="M21 17v2a2 2 0 0 1-2 2h-2" />
            <path d="M7 21H5a2 2 0 0 1-2-2v-2" />
            <path d="M7 12h10" />
        </Glyph>
    )
}

/** Close: dismiss the drawer. */
export function CloseIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <path d="M18 6 6 18M6 6l12 12" />
        </Glyph>
    )
}

/** Copy: put a SHA on the clipboard. */
export function CopyIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <rect x="9" y="9" width="13" height="13" rx="2" />
            <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
        </Glyph>
    )
}

/** Check: done, or nothing to report. */
export function CheckIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <path d="M20 6 9 17l-5-5" />
        </Glyph>
    )
}

/** Chevron: the marker of a select or a disclosure. */
export function ChevronDownIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <path d="m6 9 6 6 6-6" />
        </Glyph>
    )
}

/** Clock: how old GitHub's figures are. */
export function ClockIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <circle cx="12" cy="12" r="9" />
            <path d="M12 7v5l3 2" />
        </Glyph>
    )
}

/** Sparkline: the projected badge's model. */
export function SparklineIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <path d="m3 17 5-6 4 3 5-8 4 4" />
        </Glyph>
    )
}

/** Alert triangle: a warning or a critical finding. */
export function AlertTriangleIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" />
            <path d="M12 9v4" />
            <path d="M12 17h.01" />
        </Glyph>
    )
}

/** Info: a note or an informational warning. */
export function InfoIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <circle cx="12" cy="12" r="9" />
            <path d="M12 11v5" />
            <path d="M12 8h.01" />
        </Glyph>
    )
}

/** External: a link that leaves the page. */
export function ExternalIcon(props: IconProps) {
    return (
        <Glyph {...props}>
            <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
            <path d="M15 3h6v6" />
            <path d="M10 14 21 3" />
        </Glyph>
    )
}
