/**
 * Dark by default (D12), light when asked, and never a crash when the browser
 * refuses to remember.
 *
 * The preference is kept in `sessionStorage` rather than `localStorage`: a
 * theme is a choice about this tab, and a shared machine should not keep it.
 * Every access is wrapped, because storage throws in private modes and inside
 * some embeds, and a theme is not worth a blank page.
 */

export type Theme = 'dark' | 'light'

/** The key the preference is kept under. */
export const THEME_KEY = 'contribmap.theme'

/** A storage, or something that throws the way one can. */
export interface PreferenceStore {
    getItem(key: string): string | null
    setItem(key: string, value: string): void
}

/**
 * Which theme to start in.
 *
 * The stored choice wins, then the operating system's, then dark — the last
 * because the tool is for looking at a contribution graph, and GitHub's dark
 * ramp is what the palette was chosen against.
 */
export function initialTheme(store: PreferenceStore | null, prefersLight: boolean): Theme {
    const stored = read(store)
    if (stored === 'dark' || stored === 'light') {
        return stored
    }
    return prefersLight ? 'light' : 'dark'
}

/** Remembers the choice, if the browser lets it. */
export function rememberTheme(store: PreferenceStore | null, theme: Theme): void {
    try {
        store?.setItem(THEME_KEY, theme)
    } catch {
        // A refused write is not a reason to lose the theme for this session.
    }
}

/** Reads the stored choice, or `null`. */
export function read(store: PreferenceStore | null): string | null {
    try {
        return store?.getItem(THEME_KEY) ?? null
    } catch {
        return null
    }
}

/** Puts the theme on the document, which is all the CSS watches. */
export function applyTheme(root: HTMLElement, theme: Theme): void {
    root.dataset['theme'] = theme
}

/** The browser's own preference. */
export function prefersLight(): boolean {
    return (
        typeof window !== 'undefined' &&
        typeof window.matchMedia === 'function' &&
        window.matchMedia('(prefers-color-scheme: light)').matches
    )
}
