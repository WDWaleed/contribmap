import { describe, expect, it, vi } from 'vitest'

import { TOKEN_KEY, consumeToken, rememberedToken, tokenFromHash, watchForToken } from './token'
import type { TokenStore } from './token'

/** A storage that behaves, so a test can watch what is written to it. */
function fakeStore(initial: Record<string, string> = {}): TokenStore & {
    data: Map<string, string>
} {
    const data = new Map(Object.entries(initial))
    return {
        data,
        getItem: (key: string) => data.get(key) ?? null,
        setItem: (key: string, value: string) => {
            data.set(key, value)
        },
    }
}

describe('reading the token', () => {
    it('finds it in the fragment', () => {
        expect(tokenFromHash('#t=abc123')).toBe('abc123')
    })

    it('accepts a fragment without the hash', () => {
        expect(tokenFromHash('t=abc123')).toBe('abc123')
    })

    it('finds it among other pairs', () => {
        expect(tokenFromHash('#theme=dark&t=abc123&x=1')).toBe('abc123')
    })

    it('decodes an encoded token', () => {
        expect(tokenFromHash('#t=a%2Bb%3D')).toBe('a+b=')
    })

    it('is null when there is no fragment', () => {
        expect(tokenFromHash('')).toBeNull()
    })

    it('is null when the fragment has no token', () => {
        expect(tokenFromHash('#theme=dark')).toBeNull()
    })

    it('is null when the token is empty', () => {
        expect(tokenFromHash('#t=')).toBeNull()
        expect(tokenFromHash('#t=   ')).toBeNull()
    })
})

describe('consuming the token', () => {
    it('returns it and clears the fragment', () => {
        const replaceState = vi.fn()
        const token = consumeToken({
            location: { hash: '#t=abc123', pathname: '/', search: '' },
            history: { replaceState },
        })

        expect(token).toBe('abc123')
        expect(replaceState).toHaveBeenCalledWith(null, '', '/')
    })

    it('keeps the query string when clearing', () => {
        const replaceState = vi.fn()
        consumeToken({
            location: { hash: '#t=abc123', pathname: '/year', search: '?mode=plan' },
            history: { replaceState },
        })

        expect(replaceState).toHaveBeenCalledWith(null, '', '/year?mode=plan')
    })

    it('clears a fragment that carried no token', () => {
        // An old `#t=` from a previous run must not survive a reload and be sent to
        // a server that now has a different one.
        const replaceState = vi.fn()
        const token = consumeToken({
            location: { hash: '#t=', pathname: '/', search: '' },
            history: { replaceState },
        })

        expect(token).toBeNull()
        expect(replaceState).toHaveBeenCalled()
    })

    it('leaves an empty fragment alone', () => {
        const replaceState = vi.fn()
        consumeToken({
            location: { hash: '', pathname: '/', search: '' },
            history: { replaceState },
        })

        expect(replaceState).not.toHaveBeenCalled()
    })
})

describe('keeping the token for the tab', () => {
    it('keeps the token it read from the fragment', () => {
        const store = fakeStore()
        consumeToken(
            {
                location: { hash: '#t=abc123', pathname: '/', search: '' },
                history: { replaceState: vi.fn() },
            },
            store,
        )

        expect(store.data.get(TOKEN_KEY)).toBe('abc123')
    })

    it('finds it again on a reload, when the fragment is already gone', () => {
        // Regression: the fragment is cleared as soon as it is read, so a second
        // load of the same document had nothing left to find and said "No token".
        const store = fakeStore()
        consumeToken(
            {
                location: { hash: '#t=abc123', pathname: '/', search: '' },
                history: { replaceState: vi.fn() },
            },
            store,
        )

        const reloaded = consumeToken(
            {
                location: { hash: '', pathname: '/', search: '' },
                history: { replaceState: vi.fn() },
            },
            store,
        )

        expect(reloaded).toBe('abc123')
    })

    it('prefers a fresh fragment over the one already kept', () => {
        const store = fakeStore({ [TOKEN_KEY]: 'old' })
        const token = consumeToken(
            {
                location: { hash: '#t=new', pathname: '/', search: '' },
                history: { replaceState: vi.fn() },
            },
            store,
        )

        expect(token).toBe('new')
        expect(store.data.get(TOKEN_KEY)).toBe('new')
    })

    it('is null when the tab has kept nothing', () => {
        expect(rememberedToken(fakeStore())).toBeNull()
        expect(rememberedToken(null)).toBeNull()
    })

    it('treats a blank kept token as none', () => {
        expect(rememberedToken(fakeStore({ [TOKEN_KEY]: '  ' }))).toBeNull()
    })

    it('survives a storage that throws', () => {
        const angry: TokenStore = {
            getItem: () => {
                throw new Error('denied')
            },
            setItem: () => {
                throw new Error('denied')
            },
        }
        const token = consumeToken(
            {
                location: { hash: '#t=abc123', pathname: '/', search: '' },
                history: { replaceState: vi.fn() },
            },
            angry,
        )

        // The token in hand still works for this document.
        expect(token).toBe('abc123')
        expect(rememberedToken(angry)).toBeNull()
    })
})

describe('watching for a token that arrives late', () => {
    it('adopts a token set on the fragment after load', () => {
        // A tab already on this origin changes only its fragment, so the document
        // never reloads and nothing re-reads the URL by itself.
        const listeners: Array<() => void> = []
        const source = {
            location: { hash: '' },
            addEventListener: (_type: 'hashchange', listener: () => void) => {
                listeners.push(listener)
            },
            removeEventListener: vi.fn(),
        }
        const adopt = vi.fn()

        watchForToken(source, adopt)
        source.location.hash = '#t=late'
        for (const listener of listeners) {
            listener()
        }

        expect(adopt).toHaveBeenCalledWith('late')
    })

    it('says nothing when the fragment has no token', () => {
        const listeners: Array<() => void> = []
        const source = {
            location: { hash: '#theme=dark' },
            addEventListener: (_type: 'hashchange', listener: () => void) => {
                listeners.push(listener)
            },
            removeEventListener: vi.fn(),
        }
        const adopt = vi.fn()

        watchForToken(source, adopt)
        for (const listener of listeners) {
            listener()
        }

        expect(adopt).not.toHaveBeenCalled()
    })

    it('stops listening when the returned function is called', () => {
        const removeEventListener = vi.fn()
        const source = {
            location: { hash: '' },
            addEventListener: vi.fn(),
            removeEventListener,
        }

        const stop = watchForToken(source, vi.fn())
        stop()

        expect(removeEventListener).toHaveBeenCalledWith('hashchange', expect.any(Function))
    })
})
