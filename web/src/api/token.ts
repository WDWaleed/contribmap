/**
 * The token handshake (D18).
 *
 * `contribmap serve` prints one URL with the token in the **fragment**, so the
 * browser never sends it anywhere: not in a request line, not in a `Referer`,
 * not in a server log. The page reads it once, keeps it for the tab and replaces
 * the fragment so a screenshot of the address bar, a shared link or a back
 * button cannot leak it.
 *
 * The fragment is single-use, which cost this page two ways of arriving with a
 * token and still saying "no token":
 *
 * - **A reload.** The fragment is cleared as soon as it is read, so the second
 *   load of the same document had nothing to find.
 * - **A fragment-only navigation.** Opening the printed URL when a tab is
 *   already on that origin changes the fragment without reloading the document,
 *   so nothing re-read it. Windows hands the same ephemeral port to the next
 *   `serve`, so this is what a second `--open` in a row looks like.
 *
 * Both are fixed by keeping the token in `sessionStorage` for the tab. That is
 * not a weaker secret: it is per-tab and per-origin, it is never put in a URL, a
 * request line or a log, and it is gone when the tab closes. What it buys is
 * that the token outlives a document, which is the whole of what was missing.
 */

/** The key the token is kept under. */
export const TOKEN_KEY = 'contribmap.token'

/** A storage, or something that throws the way one can. */
export interface TokenStore {
    getItem(key: string): string | null
    setItem(key: string, value: string): void
}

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

/** Reads the token kept for this tab, or `null`. */
export function rememberedToken(store: TokenStore | null): string | null {
    try {
        const token = store?.getItem(TOKEN_KEY) ?? null
        return token === null || token.trim() === '' ? null : token
    } catch {
        return null
    }
}

/** Keeps a token for this tab, if the browser lets it. */
export function rememberToken(store: TokenStore | null, token: string): void {
    try {
        store?.setItem(TOKEN_KEY, token)
    } catch {
        // A refused write costs a reload, not the page: the fragment token in
        // hand still works for this document.
    }
}

/**
 * Reads the token and clears the fragment.
 *
 * A token in the fragment wins and is kept for the tab; with none there, the one
 * kept by an earlier load of this tab is used instead.
 *
 * Clearing happens whether or not a token was found: a stray `#t=` from an old
 * run should not survive in the address bar, where a screenshot or a copied link
 * would carry it.
 */
export function consumeToken(
    source: TokenSource,
    store: TokenStore | null = null,
): string | null {
    const fromFragment = tokenFromHash(source.location.hash)
    if (fromFragment !== null) {
        rememberToken(store, fromFragment)
    }
    const token = fromFragment ?? rememberedToken(store)

    if (source.location.hash !== '') {
        source.history.replaceState(
            null,
            '',
            `${source.location.pathname}${source.location.search}`,
        )
    }
    return token
}

/** What `watchForToken` needs from the browser. */
export interface HashSource {
    location: { hash: string }
    addEventListener(type: 'hashchange', listener: () => void): void
    removeEventListener(type: 'hashchange', listener: () => void): void
}

/**
 * Calls `adopt` when the fragment gains a token after the page has loaded.
 *
 * The mounted page cannot take a new token — it was a prop, read once — so the
 * caller is expected to keep it and reload. Returns the way to stop watching.
 */
export function watchForToken(source: HashSource, adopt: (token: string) => void): () => void {
    const listener = () => {
        const token = tokenFromHash(source.location.hash)
        if (token !== null) {
            adopt(token)
        }
    }
    source.addEventListener('hashchange', listener)
    return () => source.removeEventListener('hashchange', listener)
}
