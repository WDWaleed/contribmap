/**
 * What the run could not see, in one collapsed line.
 *
 * A report built from an incomplete scan or a missing GitHub layer looks exactly
 * like a report built from complete data until you read the numbers. The notice
 * is collapsed by default — it is not an error — but it says how many things are
 * inside, so it cannot be mistaken for decoration.
 */

import { useState } from 'react'

import type { Note } from '../lib/notes'
import { AlertTriangleIcon, ChevronDownIcon } from './icons'

/** The notice. */
export function Notice({ notes }: { notes: Note[] }) {
    const [open, setOpen] = useState(false)
    if (notes.length === 0) {
        return null
    }
    return (
        <section className="overflow-hidden rounded-control border border-warn/40 bg-warn-soft">
            <button
                type="button"
                className="flex w-full items-center justify-between gap-3 px-3 py-2 text-left text-sm font-medium text-warn"
                aria-expanded={open}
                onClick={() => {
                    setOpen((value) => !value)
                }}
            >
                <span className="flex items-center gap-2">
                    <AlertTriangleIcon size={14} />
                    {notes.length === 1
                        ? '1 thing this report cannot see'
                        : `${String(notes.length)} things this report cannot see`}
                </span>
                <ChevronDownIcon
                    size={14}
                    className={
                        open
                            ? 'rotate-180 transition-transform duration-150'
                            : 'transition-transform duration-150'
                    }
                />
            </button>
            {open ? (
                <ul className="space-y-1 border-t border-warn/25 px-3 py-2 text-sm text-ink-2">
                    {notes.map((note) => (
                        <li key={note.id} className="break-words">
                            {note.text}
                        </li>
                    ))}
                </ul>
            ) : null}
        </section>
    )
}
