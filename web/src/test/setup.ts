import '@testing-library/jest-dom/vitest'

import { cleanup } from '@testing-library/react'
import { afterEach } from 'vitest'

// Without `globals: true` Testing Library cannot register its own cleanup, so a
// render from one test would still be in the document during the next one — and
// a duplicate heading would look like a component bug.
afterEach(() => {
    cleanup()
})
