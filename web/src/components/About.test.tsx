import { render, screen } from '@testing-library/react'
import { describe, expect, it } from 'vitest'

import { About, PRIVACY_STATEMENT } from './About'

describe('About', () => {
    it('shows the privacy statement behind its summary', () => {
        render(<About />)
        expect(screen.getByText('About and privacy')).toBeInTheDocument()
        expect(screen.getByText(PRIVACY_STATEMENT)).toBeInTheDocument()
    })

    it('keeps the four promises D27 makes', () => {
        expect(PRIVACY_STATEMENT).toContain('to api.github.com and nothing else, nowhere else')
        expect(PRIVACY_STATEMENT).toContain(
            'collects no analytics and makes no other external requests',
        )
        expect(PRIVACY_STATEMENT).toContain(
            'With source = "local" it makes no network requests at all',
        )
        expect(PRIVACY_STATEMENT).toContain('token is never stored or logged by the tool')
    })
})
