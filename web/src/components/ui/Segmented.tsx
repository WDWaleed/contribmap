/**
 * The segmented control (style_guide.md §6.4): a row of toggle buttons where
 * exactly one is pressed.
 *
 * Each segment keeps `aria-pressed`, so the control is the same kind of thing to
 * a screen reader as the plain toggle buttons elsewhere — and a test can ask
 * which one is selected without reading a class name.
 */

import { cx } from '../../lib/cx'

/** One option of a segmented control. */
export interface SegmentedOption<T extends string> {
    value: T
    label: string
}

/** Props for {@link Segmented}. */
export interface SegmentedProps<T extends string> {
    options: readonly SegmentedOption<T>[]
    value: T
    onChange: (value: T) => void
    /** Accessible name of the group. */
    label?: string | undefined
    className?: string | undefined
}

/** A row of toggle buttons where exactly one is pressed. */
export function Segmented<T extends string>({
    options,
    value,
    onChange,
    label,
    className,
}: SegmentedProps<T>) {
    return (
        <div
            role="group"
            aria-label={label}
            className={cx(
                'inline-flex rounded-control border border-edge bg-surface-2 p-0.5',
                className,
            )}
        >
            {options.map((option) => {
                const selected = option.value === value
                return (
                    <button
                        key={option.value}
                        type="button"
                        aria-pressed={selected}
                        onClick={() => {
                            onChange(option.value)
                        }}
                        className={cx(
                            'inline-flex h-7 items-center rounded-md px-2.5 text-sm transition-colors duration-150',
                            selected
                                ? 'bg-surface text-ink shadow-sm'
                                : 'text-ink-2 hover:text-ink',
                        )}
                    >
                        {option.label}
                    </button>
                )
            })}
        </div>
    )
}
