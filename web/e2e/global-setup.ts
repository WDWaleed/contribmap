/**
 * Starts the whole stack for the end-to-end run (M6.7).
 *
 * Four processes, in the order they depend on each other:
 *
 * 1. `cargo build --features test-support` — the endpoint override
 *    (`CONTRIBMAP_TEST_GRAPHQL_URL`, D21) only exists in a test build, and an
 *    installed binary has no such variable.
 * 2. `make_fixture --serve-github` — builds the repositories, the plan and the
 *    configuration, then serves the fake GitHub. It stays alive because the
 *    servers fetch from it at startup, on refresh and on rescan.
 * 3. Three `contribmap serve` processes on one fixture: the configured target,
 *    a target-7 one, and one with no GitHub layer at all. Each prints its URL
 *    with the token in the fragment, which is what the browser is given.
 *
 * Everything is torn down in the returned function, including the fixture
 * directory, so a run leaves the machine as it found it.
 */

import { execFileSync, spawn, type ChildProcess } from 'node:child_process'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

import { STATE_PATH, type Fixture } from './state'

/** The workspace root, two levels above `web/e2e`. */
const REPO = resolve(import.meta.dirname, '..', '..')
/** Where cargo puts the binaries this run needs. */
const BIN = join(REPO, 'target', 'debug')
const EXE = process.platform === 'win32' ? '.exe' : ''
/** A port nothing listens on: a refused connection fails at once. */
const DEAD_ENDPOINT = 'http://127.0.0.1:1/graphql'
/** How long a process may take to say its first line. */
const START_TIMEOUT_MS = 180_000

/** The first line a child writes to stdout, trimmed. */
function firstLine(child: ChildProcess, what: string): Promise<string> {
    return new Promise((settle, fail) => {
        let buffer = ''
        const timer = setTimeout(() => {
            fail(new Error(`${what} said nothing within ${String(START_TIMEOUT_MS)} ms`))
        }, START_TIMEOUT_MS)
        child.stdout?.on('data', (chunk: Buffer) => {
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

/** Runs a program to completion, failing the setup if it does. */
function run(program: string, args: string[]): void {
    execFileSync(program, args, { cwd: REPO, stdio: 'inherit' })
}

export default async function globalSetup(): Promise<() => void> {
    run('cargo', ['build', '-p', 'contribmap-cli', '--features', 'test-support'])
    run('cargo', ['build', '-p', 'contribmap-testkit', '--example', 'make_fixture'])

    const dir = mkdtempSync(join(tmpdir(), 'contribmap-e2e-'))
    const children: ChildProcess[] = []

    const harness = spawn(
        join(BIN, 'examples', `make_fixture${EXE}`),
        ['--dir', dir, '--serve-github'],
        { stdio: ['ignore', 'pipe', 'inherit'] },
    )
    children.push(harness)
    const info = JSON.parse(await firstLine(harness, 'make_fixture')) as {
        dir: string
        github: string
        token: string
    }

    /** One server, on the fixture, with whatever makes it different. */
    const serve = async (
        name: string,
        args: string[],
        endpoint: string,
        config: string,
    ): Promise<string> => {
        const child = spawn(
            join(BIN, `contribmap${EXE}`),
            ['serve', '--config', join(dir, config), '--port', '0', ...args],
            {
                cwd: REPO,
                env: {
                    ...process.env,
                    CONTRIBMAP_GITHUB_TOKEN: info.token,
                    CONTRIBMAP_TEST_GRAPHQL_URL: endpoint,
                    CONTRIBMAP_CACHE_DIR: join(dir, `cache-${name}`),
                    NO_COLOR: '1',
                },
                stdio: ['ignore', 'pipe', 'inherit'],
            },
        )
        children.push(child)
        return firstLine(child, `contribmap serve (${name})`)
    }

    const url = await serve('configured', [], info.github, 'contribmap.toml')
    const target7 = await serve('target7', ['--target', '7'], info.github, 'contribmap.toml')
    // The degraded server has its own configuration: `allow_local_fallback` is
    // what turns an unreachable GitHub into a report that says so, rather than
    // into an exit code (D16).
    const degraded = await serve('degraded', [], DEAD_ENDPOINT, 'contribmap-degraded.toml')

    const fixture: Fixture = { url, target7, degraded, dir, github: info.github }
    mkdirSync(join(STATE_PATH, '..'), { recursive: true })
    writeFileSync(STATE_PATH, JSON.stringify(fixture, null, 2))

    return () => {
        for (const child of children.reverse()) {
            child.kill()
        }
        rmSync(dir, { recursive: true, force: true })
    }
}
