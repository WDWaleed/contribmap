/**
 * The one control style every native input shares (style_guide.md §6.5).
 *
 * Selects, number inputs and text inputs get the same height, radius, surface
 * and border so a form row reads as one row; checkboxes keep the native box and
 * take the accent colour instead.
 */

/** Classes for a native `<input>` or `<select>` that is not a checkbox. */
export const CONTROL_CLASS =
    'h-8 rounded-control border border-edge bg-surface-2 px-2.5 text-sm text-ink ' +
    'transition-colors duration-150 hover:border-edge-strong ' +
    'disabled:pointer-events-none disabled:opacity-45'
