/**
 * The full-page states (U1): one card for no token, loading, expired and
 * failed — a heading, a body, an optional icon and an optional action.
 */

import { render, screen } from '@testing-library/react'
import { describe, expect, it } from 'vitest'

import { PageState, Spinner } from './PageState'

describe('PageState', () => {
    it('renders the heading, the body and the action', () => {
        render(
            <PageState
                title="The server did not answer"
                action={<button type="button">try again</button>}
            >
                <p>the server fell over</p>
            </PageState>,
        )

        expect(
            screen.getByRole('heading', { name: 'The server did not answer', level: 1 }),
        ).toBeInTheDocument()
        expect(screen.getByText('the server fell over')).toBeInTheDocument()
        expect(screen.getByRole('button', { name: 'try again' })).toBeInTheDocument()
    })

    it('shows the icon when given one', () => {
        const { container } = render(
            <PageState title="Session expired" icon={<Spinner />}>
                <p>restart</p>
            </PageState>,
        )

        expect(container.querySelector('main')).not.toBeNull()
        expect(container.querySelector('[aria-hidden="true"]')).not.toBeNull()
    })

    it('leaves the action out when there is none', () => {
        render(
            <PageState title="Loading">
                <p>Reading the year from the server…</p>
            </PageState>,
        )

        expect(screen.queryByRole('button')).toBeNull()
    })
})

describe('Spinner', () => {
    it('is hidden from assistive technology', () => {
        const { container } = render(<Spinner />)

        expect(container.firstElementChild).toHaveAttribute('aria-hidden', 'true')
    })
})
