/**
 * The whole stack, in a browser (M6.7).
 *
 * Every earlier test in this project stops at a boundary it controls: the Rust
 * suite stops at the HTTP client, the component tests stop at `fetch`. This file
 * crosses all of them at once — a real `contribmap serve` process, real git
 * clones, a fake GitHub speaking the four queries, and Chromium rendering what
 * comes out.
 *
 * The fixture is described in `crates/contribmap-testkit/examples/make_fixture.rs`.
 * In short: 2027-01-03 has twelve counted contributions (met), 2027-01-10 has
 * five counted and three unpushed (short, projected, hatched), 2027-01-05 has
 * two on a day the plan does not use, and 2027-01-17 and 24 have nothing.
 *
 * What is asserted here is what only a browser can show: that the page loads
 * with the token in the fragment and does not keep it there, that a counted cell
 * and a projected cell are drawn differently, that a click opens the day it
 * names, that the keyboard reaches the same things the mouse does, and that a
 * report built without GitHub says so instead of looking merely empty.
 */

import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'

import { fixture, origin } from './state'

/** A cell, by the date it carries. */
function cell(page: Page, date: string) {
    return page.locator(`[data-date="${date}"]`)
}

/** The drawer, once it is open. */
function drawer(page: Page) {
    return page.getByRole('dialog')
}

/** Fails the test if the page logged an error while it ran. */
function watchConsole(page: Page): string[] {
    const errors: string[] = []
    page.on('console', (message) => {
        if (message.type() === 'error') {
            errors.push(message.text())
        }
    })
    page.on('pageerror', (error) => {
        errors.push(error.message)
    })
    return errors
}

test('the page loads and the token does not stay in the address bar', async ({ page }) => {
    const errors = watchConsole(page)

    await page.goto(fixture().url)

    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()
    // The fragment was consumed before React mounted: a screenshot of the
    // address bar, a shared link or a back button cannot carry the token (D18).
    await expect(page).toHaveURL(`${origin()}/`)
    await expect(page.getByText('2027 · target 12')).toBeVisible()
    expect(errors).toEqual([])
})

test('the graph draws a counted day and a projected day differently', async ({ page }) => {
    await page.goto(fixture().url)
    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()

    // Counted, no hatch. This run is in the light theme (Playwright's default),
    // where the light ramp's top level happens to equal the colour GitHub sends,
    // so this line says nothing about the ramp — the dark test below does.
    const counted = cell(page, '2027-01-03').locator('rect')
    await expect(counted).toHaveAttribute('fill', '#216e39')
    await expect(cell(page, '2027-01-03').locator('[data-hatch="true"]')).toHaveCount(0)
    await expect(cell(page, '2027-01-03')).toHaveAttribute(
        'aria-label',
        /12 contributions \(GitHub\).*text day met/,
    )

    // Projected: five counted plus three unpushed. Hatched, and labelled with
    // the arithmetic rather than with a single number that looks counted.
    await expect(cell(page, '2027-01-10').locator('[data-hatch="true"]')).toHaveCount(1)
    await expect(cell(page, '2027-01-10')).toHaveAttribute(
        'aria-label',
        /8 projected \(actual 5 \+ unpushed 3/,
    )

    // A day the plan does not use, with activity on it.
    await expect(cell(page, '2027-01-05')).toHaveAttribute(
        'aria-label',
        /2 contributions \(GitHub\)/,
    )
})

test('clicking a text day opens the day it names', async ({ page }) => {
    await page.goto(fixture().url)
    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()

    await cell(page, '2027-01-03').click()

    const open = drawer(page)
    await expect(open.getByRole('heading', { name: '2027-01-03' })).toBeVisible()
    // The evidence behind the count: the repository, and a commit from the clone.
    // Named twice on purpose: once in GitHub's per-repository table, once in the
    // local section. Both are the same repository, so the first is enough here.
    await expect(open.getByText('octocat/alpha').first()).toBeVisible()
    await expect(open.getByText('draw the letter 0')).toBeVisible()
    // GitHub's figure and the clone's agree on this day, which is the whole
    // point of the like-for-like section.
    await expect(open.getByText(/local 12 · API 12/)).toBeVisible()
})

test('the keyboard reaches the graph and opens a day', async ({ page }) => {
    await page.goto(fixture().url)
    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()

    await cell(page, '2027-01-03').focus()
    await page.keyboard.press('ArrowRight')
    await expect(cell(page, '2027-01-04')).toBeFocused()

    await page.keyboard.press('ArrowDown')
    await expect(cell(page, '2027-01-11')).toBeFocused()

    await page.keyboard.press('Enter')
    await expect(drawer(page).getByRole('heading', { name: '2027-01-11' })).toBeVisible()

    await page.keyboard.press('Escape')
    await expect(drawer(page)).toHaveCount(0)
    // Focus goes back to the cell it came from, not to the top of the page.
    await expect(cell(page, '2027-01-11')).toBeFocused()
})

test('a warning takes the reader to the day it names', async ({ page }) => {
    await page.goto(fixture().url)
    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()

    // Two warnings name this day — one about the level, one about the commits
    // GitHub has not counted — so the first button is the first of the two.
    const warning = page.getByRole('button', { name: 'Show 2027-01-10 in the graph' })
    await expect(warning.first()).toBeVisible()
    await warning.first().click()

    await expect(cell(page, '2027-01-10')).toBeFocused()
})

test('the target changes the projection and repaints no counted cell', async ({ page }) => {
    // The server builds one pipeline at start-up and checks overrides rather
    // than applying them (D19), so the way to see a different target is a server
    // started with one. Two pages, one fixture, two answers.
    await page.goto(fixture().url)
    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()
    await expect(page.locator('[data-figure="met"]')).toContainText('1')
    const countedAtTwelve = await cell(page, '2027-01-03').locator('rect').getAttribute('fill')

    const other = await page.context().newPage()
    await other.goto(fixture().target7)
    await expect(other.getByRole('heading', { name: 'contribmap' })).toBeVisible()

    // Eight projected contributions meet a target of seven and not one of twelve.
    await expect(other.locator('[data-figure="met"]')).toContainText('2')
    // And GitHub's own cell is still GitHub's own colour: a target is not a
    // measurement, and it cannot repaint one (D13).
    expect(await cell(other, '2027-01-03').locator('rect').getAttribute('fill')).toBe(
        countedAtTwelve,
    )
    await other.close()
})

test('an override the server will not apply is refused, and the report stays', async ({
    page,
}) => {
    await page.goto(fixture().url)
    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()

    await page.getByRole('button', { name: '7', exact: true }).click()

    // The refusal names the setting. The report below it is untouched, because
    // the refusal is about the request and not about the data.
    await expect(page.getByRole('status')).toContainText('target')
    await expect(cell(page, '2027-01-03')).toHaveAttribute(
        'aria-label',
        /12 contributions \(GitHub\)/,
    )
})

test('a report with no GitHub layer says so', async ({ page }) => {
    await page.goto(fixture().degraded)
    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()

    // The badge, the notice and the source line all have to agree, or the page
    // reads like a report of a quiet year rather than a report of a failed fetch.
    await expect(page.getByText('no GitHub figures').first()).toBeVisible()
    await expect(page.getByText(/things? this report cannot see/)).toBeVisible()
})

test('a request without the token is refused', async ({ request }) => {
    const response = await request.get(`${origin()}/api/year`)
    expect(response.status()).toBe(401)

    const health = await request.get(`${origin()}/api/health`)
    expect(health.status()).toBe(401)
})

test('a request with the token is answered', async ({ request }) => {
    const token = new URL(fixture().url).hash.replace('#t=', '')
    const response = await request.get(`${origin()}/api/health`, {
        headers: { Authorization: `Bearer ${token}` },
    })
    expect(response.status()).toBe(200)
    const body = (await response.json()) as { version: string; year: number }
    expect(body.year).toBe(2027)
    expect(body.version).toMatch(/^\d+\.\d+\.\d+$/)
})

/**
 * The two ways a browser could hold a token and still be told there was none.
 *
 * Both were real: the fragment was read once and cleared, so a reload found
 * nothing, and a tab already on this origin never reloads when only the fragment
 * changes, so a second `serve --open` reached no code that reads the URL. The
 * token is now kept for the tab, which is what these two tests pin.
 */

test('a reload keeps the report, with nothing in the address bar', async ({ page }) => {
    await page.goto(fixture().url)
    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()

    await page.reload()

    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()
    await expect(page.getByRole('heading', { name: 'No token in this URL' })).toHaveCount(0)
    // Still nothing for a screenshot or a copied link to carry (D18).
    await expect(page).toHaveURL(`${origin()}/`)
})

test('a token arriving in the fragment of an open tab is adopted', async ({ page }) => {
    const token = new URL(fixture().url).hash.replace('#t=', '')

    // The page a reader is left with after the previous run's tab was reused.
    await page.goto(`${origin()}/`)
    await expect(page.getByRole('heading', { name: 'No token in this URL' })).toBeVisible()

    // Only the fragment differs, so the browser does not reload the document.
    await page.goto(`${origin()}/#t=${token}`)

    await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()
    await expect(page).toHaveURL(`${origin()}/`)
})

test.describe('in the dark theme', () => {
    // The app defaults to dark unless the system asks for light, so this is the
    // reading most readers get — and the one GitHub's returned colour string
    // gets wrong, because that string is always the light palette.
    test.use({ colorScheme: 'dark' })

    test('an empty day is dark and a busy day is bright', async ({ page }) => {
        await page.goto(fixture().url)
        await expect(page.getByRole('heading', { name: 'contribmap' })).toBeVisible()

        // Nothing on 2027-01-17. GitHub sends #ebedf0 here, which on a dark page
        // read as a white square; the ramp's bottom is what it should be.
        await expect(cell(page, '2027-01-17').locator('rect')).toHaveAttribute(
            'fill',
            '#151b23',
        )

        // Twelve on 2027-01-03. GitHub sends #216e39 — its *light* top level,
        // which on a dark page was barely distinguishable from the quiet days.
        await expect(cell(page, '2027-01-03').locator('rect')).toHaveAttribute(
            'fill',
            '#56d364',
        )

        // And the ramp is still a ramp: the light-theme colours are gone.
        await expect(cell(page, '2027-01-17').locator('rect')).not.toHaveAttribute(
            'fill',
            '#ebedf0',
        )
    })
})
