import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

import { App } from './App'
import { consumeToken, rememberToken, watchForToken } from './api/token'
import type { TokenStore } from './api/token'
import './index.css'

const root = document.getElementById('root')
if (root === null) {
    throw new Error('#root is missing from index.html')
}

/** The tab's storage, or `null` when the browser refuses to hand it over. */
function store(): TokenStore | null {
    try {
        return window.sessionStorage
    } catch {
        return null
    }
}

const kept = store()

// Read once, before React mounts: the fragment is cleared here, so a re-render
// or a hot reload cannot find it again and quietly work with a stale token. What
// it found is kept for the tab, so a reload does not need the URL again.
const token = consumeToken(window, kept)

// A tab already on this origin changes only its fragment when the printed URL is
// opened again, and the document does not reload — so the reader is left looking
// at "No token in this URL" while the server holds a perfectly good new one.
// Keep it and reload; the store carries it across.
watchForToken(window, (next) => {
    rememberToken(kept, next)
    window.location.reload()
})

createRoot(root).render(
    <StrictMode>
        <App token={token} />
    </StrictMode>,
)
