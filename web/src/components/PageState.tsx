/**
 * A full-page state (style_guide.md §6.12): the four ways the page is not the
 * report — no token, loading, expired, failed.
 *
 * One card with an icon, a title, the body and an optional action, so all four
 * read as the same kind of moment. The heading stays an `h1` with the same text
 * the tests and the e2e suite look for.
 */

import type { ReactNode } from 'react'

import { Card } from './ui/Card'

/** Props for {@link PageState}. */
export interface PageStateProps {
    /** An icon shown beside the title. */
    icon?: ReactNode
    /** The heading. */
    title: string
    /** The body. */
    children: ReactNode
    /** A button or other action under the body. */
    action?: ReactNode
}

/** A full-page card for a state that is not the report. */
export function PageState({ icon, title, children, action }: PageStateProps) {
    return (
        <main className="flex min-h-full items-center justify-center p-6">
            <Card className="flex w-full max-w-xl flex-col gap-3 p-6 sm:p-8">
                <div className="flex items-center gap-3">
                    {icon === undefined ? null : (
                        <span className="flex h-9 w-9 shrink-0 items-center justify-center rounded-control border border-edge bg-surface-2 text-ink-2">
                            {icon}
                        </span>
                    )}
                    <h1 className="text-xl leading-7 font-semibold tracking-tight">{title}</h1>
                </div>
                <div className="flex flex-col gap-2 text-sm text-ink-2">{children}</div>
                {action === undefined ? null : <div className="mt-1 flex">{action}</div>}
            </Card>
        </main>
    )
}

/** The small spinner the loading state shows. */
export function Spinner() {
    return (
        <span
            aria-hidden="true"
            className="inline-block h-4 w-4 animate-spin rounded-full border-2 border-edge border-t-accent"
        />
    )
}
