import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

import { App } from './App'
import { consumeToken } from './api/token'
import './index.css'

const root = document.getElementById('root')
if (root === null) {
    throw new Error('#root is missing from index.html')
}

// Read once, before React mounts: the fragment is cleared here, so a re-render
// or a hot reload cannot find it again and quietly work with a stale token.
const token = consumeToken(window)

createRoot(root).render(
    <StrictMode>
        <App token={token} />
    </StrictMode>,
)
