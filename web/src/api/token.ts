/**
 * The token handshake (D18).
 *
 * `contribmap serve` prints one URL with the token in the **fragment**, so the
 * browser never sends it anywhere: not in a request line, not in a `Referer`,
 * not in a server log. The page reads it once, keeps it in memory and replaces
 * the fragment so a screenshot of the address bar, a shared link or a back
 * button cannot leak it.
 */

/** The token in a fragment, if there is one. */
export function tokenFromHash(hash: string): string | null {
    const body = hash.startsWith('#') ? hash.slice(1) : hash
    if (body === '') {
        return null
    }
    for (const pair of body.split('&')) {
        const [name, value] = pair.split('=')
        if (name === 't') {
            const token = decodeURIComponent(value ?? '').trim()
            return token === '' ? null : token
        }
    }
    return null
}

/** What `consumeToken` needs from the browser, so a test can supply it. */
export interface TokenSource {
    location: { hash: string; pathname: string; search: string }
    history: { replaceState(data: unknown, unused: string, url?: string): void }
}

/**
 * Reads the token and clears the fragment.
 *
 * Clearing happens whether or not a token was found: a stray `#t=` from an old
 * run should not survive a reload and then be sent to a server that has a new
 * one.
 */
export function consumeToken(source: TokenSource): string | null {
    const token = tokenFromHash(source.location.hash)
    if (source.location.hash !== '') {
        source.history.replaceState(
            null,
            '',
            `${source.location.pathname}${source.location.search}`,
        )
    }
    return token
}
