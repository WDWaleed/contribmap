import { describe, expect, it } from 'vitest'

import { THEME_KEY, applyTheme, initialTheme, read, rememberTheme } from './theme'

/** A storage that keeps what it is given. */
function memory(): { getItem(k: string): string | null; setItem(k: string, v: string): void } {
    const map = new Map<string, string>()
    return {
        getItem: (key) => map.get(key) ?? null,
        setItem: (key, value) => {
            map.set(key, value)
        },
    }
}

/** A storage that refuses everything, as a private-mode browser does. */
const hostile = {
    getItem(): string | null {
        throw new Error('denied')
    },
    setItem(): void {
        throw new Error('denied')
    },
}

describe('the initial theme', () => {
    it('is dark when nothing is stored and the system has no preference', () => {
        expect(initialTheme(memory(), false)).toBe('dark')
    })

    it('follows the system when nothing is stored', () => {
        expect(initialTheme(memory(), true)).toBe('light')
    })

    it('prefers the stored choice over the system', () => {
        const store = memory()
        store.setItem(THEME_KEY, 'light')
        expect(initialTheme(store, false)).toBe('light')
    })

    it('ignores a stored value it does not understand', () => {
        const store = memory()
        store.setItem(THEME_KEY, 'neon')
        expect(initialTheme(store, true)).toBe('light')
    })

    it('is dark when the storage throws', () => {
        expect(initialTheme(hostile, false)).toBe('dark')
    })

    it('is dark when there is no storage at all', () => {
        expect(initialTheme(null, false)).toBe('dark')
    })
})

describe('remembering the theme', () => {
    it('writes the choice', () => {
        const store = memory()
        rememberTheme(store, 'light')
        expect(store.getItem(THEME_KEY)).toBe('light')
    })

    it('does not throw when the storage refuses the write', () => {
        expect(() => {
            rememberTheme(hostile, 'light')
        }).not.toThrow()
    })

    it('reads null when the storage refuses', () => {
        expect(read(hostile)).toBeNull()
    })
})

describe('applying the theme', () => {
    it('sets the attribute the CSS watches', () => {
        const root = document.createElement('div')
        applyTheme(root, 'light')
        expect(root.dataset['theme']).toBe('light')
        applyTheme(root, 'dark')
        expect(root.dataset['theme']).toBe('dark')
    })
})
