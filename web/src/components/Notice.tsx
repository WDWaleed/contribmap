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

/** The notice. */
export function Notice({ notes }: { notes: Note[] }) {
    const [open, setOpen] = useState(false)
    if (notes.length === 0) {
        return null
    }
    return (
        <section className="rounded border border-amber-500/40 bg-amber-500/5">
            <button
                type="button"
                className="flex w-full items-center justify-between gap-3 px-3 py-2 text-left text-sm text-amber-300"
                aria-expanded={open}
                onClick={() => {
                    setOpen((value) => !value)
                }}
            >
                <span>
                    {notes.length === 1
                        ? '1 thing this report cannot see'
                        : `${String(notes.length)} things this report cannot see`}
                </span>
                <span aria-hidden="true">{open ? '−' : '+'}</span>
            </button>
            {open ? (
                <ul className="space-y-1 border-t border-amber-500/30 px-3 py-2 text-sm text-muted">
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
