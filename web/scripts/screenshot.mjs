/**
 * Captures the README screenshots from the fixture, with `--redact` on.
 *
 * The screenshots must not carry real repository names, logins or commit
 * subjects, so the server is started with `--redact`: every identifier is
 * replaced by the same stable salted pseudonym the command line uses (D24).
 *
 * It reuses the end-to-end harness's fixture builder (`make_fixture`), which is
 * the only program that builds the repositories, the plan, the configuration
 * and the fake GitHub the server reads. Run from the repository root:
 *
 *   node web/scripts/screenshot.mjs
 *
 * The images land in `docs/site/src/images/`.
 */

import { execFileSync, spawn } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

import { chromium } from '@playwright/test'

/** The workspace root, two levels above `web/scripts`. */
const REPO = resolve(import.meta.dirname, '..', '..')
const BIN = join(REPO, 'target', 'debug')
const EXE = process.platform === 'win32' ? '.exe' : ''
const OUT = join(REPO, 'docs', 'site', 'src', 'images')
const START_TIMEOUT_MS = 180_000

/** The first line a child writes to stdout, trimmed. */
function firstLine(child, what) {
    return new Promise((settle, fail) => {
        let buffer = ''
        const timer = setTimeout(() => {
            fail(new Error(`${what} said nothing within ${String(START_TIMEOUT_MS)} ms`))
        }, START_TIMEOUT_MS)
        child.stdout?.on('data', (chunk) => {
            buffer += chunk.toString('utf8')
            const end = buffer.indexOf('\n')
            if (end >= 0) {
                clearTimeout(timer)
                settle(buffer.slice(0, end).trim())
            }
        })
        child.once('exit', (code) => {
            clearTimeout(timer)
            fail(new Error(`${what} exited with ${String(code)} before it said anything`))
        })
    })
}

function run(program, args) {
    execFileSync(program, args, { cwd: REPO, stdio: 'inherit' })
}

async function main() {
    run('cargo', ['build', '-p', 'contribmap-cli', '--features', 'test-support'])
    run('cargo', ['build', '-p', 'contribmap-testkit', '--example', 'make_fixture'])

    const dir = mkdtempSync(join(tmpdir(), 'contribmap-shots-'))
    const children = []

    try {
        const harness = spawn(
            join(BIN, 'examples', `make_fixture${EXE}`),
            ['--dir', dir, '--serve-github'],
            { stdio: ['ignore', 'pipe', 'inherit'] },
        )
        children.push(harness)
        const info = JSON.parse(await firstLine(harness, 'make_fixture'))

        // `server.open` defaults to true and the fixture's configuration does
        // not set it; a screenshot run must not pop browser windows.
        const config = readFileSync(join(dir, 'contribmap.toml'), 'utf8')
        const shotConfig = join(dir, 'contribmap-shots.toml')
        writeFileSync(shotConfig, `${config}\n[server]\nopen = false\nport = 0\n`)

        const server = spawn(
            join(BIN, `contribmap${EXE}`),
            ['serve', '--config', shotConfig, '--port', '0', '--redact'],
            {
                cwd: REPO,
                env: {
                    ...process.env,
                    CONTRIBMAP_GITHUB_TOKEN: info.token,
                    CONTRIBMAP_TEST_GRAPHQL_URL: info.github,
                    CONTRIBMAP_CACHE_DIR: join(dir, 'cache'),
                    NO_COLOR: '1',
                },
                stdio: ['ignore', 'pipe', 'inherit'],
            },
        )
        children.push(server)
        const url = await firstLine(server, 'contribmap serve')

        mkdirSync(OUT, { recursive: true })
        const browser = await chromium.launch()
        try {
            const page = await browser.newPage({ viewport: { width: 1280, height: 900 } })
            await page.goto(url)
            await page.getByRole('group', { name: 'Contribution graph' }).waitFor()
            await page.screenshot({ path: join(OUT, 'graph.png'), fullPage: true })

            await page.locator('[data-date="2027-01-10"]').click()
            await page.getByRole('heading', { name: '2027-01-10' }).waitFor()
            await page.screenshot({ path: join(OUT, 'day.png'), fullPage: true })
        } finally {
            await browser.close()
        }
    } finally {
        for (const child of children.reverse()) {
            child.kill()
        }
        rmSync(dir, { recursive: true, force: true })
    }
}

await main()
