import { render, screen } from '@testing-library/react'
import { describe, expect, it } from 'vitest'

import { App } from './App'

describe('the scaffold', () => {
    it('renders something rather than nothing', () => {
        render(<App />)
        expect(screen.getByRole('heading', { name: 'contribmap' })).toBeInTheDocument()
    })
})
