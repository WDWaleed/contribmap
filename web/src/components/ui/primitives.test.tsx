/**
 * The UI primitives (docs/ui_overhaul/ui_overhaul_implementation.md U0.4).
 *
 * What is asserted here is the contract a caller relies on: the role and name a
 * control exposes, the `aria-*` attributes it forwards, the `data-figure`
 * handle the e2e suite holds a stat card by, and that a pressed toggle is drawn
 * differently from an unpressed one.
 */

import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'

import { CloseIcon, SunIcon } from '../icons'
import { Button } from './Button'
import { Card } from './Card'
import { Chip } from './Chip'
import { Field } from './Field'
import { IconButton } from './IconButton'
import { SectionHeader } from './SectionHeader'
import { Segmented } from './Segmented'
import { StatCard } from './StatCard'

describe('Button', () => {
    it('is a button of type button that reports clicks', async () => {
        const onClick = vi.fn()
        render(<Button onClick={onClick}>refresh</Button>)

        const button = screen.getByRole('button', { name: 'refresh' })
        expect(button).toHaveAttribute('type', 'button')
        await userEvent.click(button)
        expect(onClick).toHaveBeenCalledOnce()
    })

    it('draws a pressed toggle differently from an unpressed one', () => {
        const { rerender } = render(<Button aria-pressed={false}>letters</Button>)
        const off = screen.getByRole('button', { name: 'letters' }).className

        rerender(<Button aria-pressed={true}>letters</Button>)
        const on = screen.getByRole('button', { name: 'letters' }).className

        expect(on).not.toBe(off)
        expect(on).toContain('bg-accent-soft')
    })

    it('does not fire when disabled', async () => {
        const onClick = vi.fn()
        render(
            <Button disabled onClick={onClick}>
                refresh
            </Button>,
        )

        await userEvent.click(screen.getByRole('button', { name: 'refresh' }))
        expect(onClick).not.toHaveBeenCalled()
    })
})

describe('IconButton', () => {
    it('takes its name from aria-label and hides the icon from the reader', async () => {
        const onClick = vi.fn()
        render(
            <IconButton aria-label="Switch to light theme" onClick={onClick}>
                <SunIcon />
            </IconButton>,
        )

        const button = screen.getByRole('button', { name: 'Switch to light theme' })
        await userEvent.click(button)
        expect(onClick).toHaveBeenCalledOnce()
        expect(button.querySelector('svg')).toHaveAttribute('aria-hidden', 'true')
    })
})

describe('Chip', () => {
    it('draws its tone from the tokens', () => {
        render(<Chip tone="warn">projected</Chip>)

        const chip = screen.getByText('projected')
        expect(chip.className).toContain('border-warn/60')
        expect(chip.className).toContain('text-warn')
    })
})

describe('Card', () => {
    it('is a panel that keeps its children and the extra classes', () => {
        render(<Card className="p-5">inside</Card>)

        const card = screen.getByText('inside')
        expect(card.className).toContain('rounded-card')
        expect(card.className).toContain('p-5')
    })
})

describe('SectionHeader', () => {
    it('is a heading with an id, a meta line and an action', () => {
        render(
            <SectionHeader
                id="warnings-heading"
                title="Warnings"
                meta="2 critical"
                action={<button type="button">focus</button>}
            />,
        )

        const heading = screen.getByRole('heading', { name: 'Warnings' })
        expect(heading.tagName).toBe('H2')
        expect(heading).toHaveAttribute('id', 'warnings-heading')
        expect(screen.getByText('2 critical')).toBeInTheDocument()
        expect(screen.getByRole('button', { name: 'focus' })).toBeInTheDocument()
    })

    it('can be a sub-heading', () => {
        render(<SectionHeader as="h3" title="Commits" />)

        expect(screen.getByRole('heading', { name: 'Commits', level: 3 })).toBeInTheDocument()
    })
})

describe('Segmented', () => {
    const options = [
        { value: 'actual', label: 'actual' },
        { value: 'projected', label: 'projected' },
    ] as const

    it('presses exactly the selected option and reports a change', async () => {
        const onChange = vi.fn()
        render(<Segmented label="view" options={options} value="actual" onChange={onChange} />)

        expect(screen.getByRole('group', { name: 'view' })).toBeInTheDocument()
        expect(screen.getByRole('button', { name: 'actual' })).toHaveAttribute(
            'aria-pressed',
            'true',
        )
        expect(screen.getByRole('button', { name: 'projected' })).toHaveAttribute(
            'aria-pressed',
            'false',
        )

        await userEvent.click(screen.getByRole('button', { name: 'projected' }))
        expect(onChange).toHaveBeenCalledWith('projected')
    })
})

describe('Field', () => {
    it('names its control through the wrapping label', () => {
        render(
            <Field label="year">
                <input type="number" />
            </Field>,
        )

        expect(screen.getByLabelText('year')).toBeInTheDocument()
    })

    it('shows the hint under the control', () => {
        render(
            <Field label="model" hint="fit 0.91 historical">
                <input type="text" />
            </Field>,
        )

        expect(screen.getByText('fit 0.91 historical')).toBeInTheDocument()
    })
})

describe('StatCard', () => {
    it('carries the figure handle, the value, the badge and the bar', () => {
        const { container } = render(
            <StatCard
                name="met"
                label="text days met"
                value="9"
                badge={<span>projection</span>}
                progress={0.5}
                tone="ok"
            />,
        )

        const card = container.querySelector('[data-figure="met"]')
        expect(card).not.toBeNull()
        expect(screen.getByText('text days met')).toBeInTheDocument()
        expect(screen.getByText('9')).toBeInTheDocument()
        expect(screen.getByText('projection')).toBeInTheDocument()
        expect((card as HTMLElement).querySelector('[style]')).toHaveStyle({ width: '50%' })
    })

    it('leaves the bar out when no progress is given', () => {
        const { container } = render(<StatCard name="stray" label="stray days" value="0" />)

        expect(container.querySelector('[style]')).toBeNull()
    })
})

describe('the icon set', () => {
    it('is hidden from assistive technology and sized by the prop', () => {
        const { container } = render(<SunIcon size={20} />)

        const svg = container.querySelector('svg')
        expect(svg).toHaveAttribute('aria-hidden', 'true')
        expect(svg).toHaveAttribute('width', '20')
        expect(svg).toHaveAttribute('height', '20')
    })

    it('defaults to 16 and strokes with currentColor', () => {
        const { container } = render(<CloseIcon />)

        const svg = container.querySelector('svg')
        expect(svg).toHaveAttribute('width', '16')
        expect(svg).toHaveAttribute('stroke', 'currentColor')
    })
})
