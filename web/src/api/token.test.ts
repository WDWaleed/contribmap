import { describe, expect, it, vi } from 'vitest'

import { consumeToken, tokenFromHash } from './token'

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
