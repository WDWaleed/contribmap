/**
 * What `globalSetup` learned, for the tests to read.
 *
 * A file rather than an environment variable: Playwright runs the setup in one
 * process and the tests in another, and a variable set in the first is not
 * visible in the second.
 *
 * Read on demand, never at import: Playwright imports every spec file *before*
 * it runs `globalSetup`, so a top-level `readFileSync` here would look for a
 * file that has not been written yet. The setup itself imports `STATE_PATH` and
 * the type, neither of which touches the disk.
 *
 * It lives under `node_modules/.tmp`, which is already ignored, so a run leaves
 * nothing behind that git could pick up — the fixture itself is removed when the
 * run ends.
 */

import { readFileSync } from 'node:fs'
import { join } from 'node:path'

/** The three servers and the fixture they share. */
export interface Fixture {
    /** Started with the configuration's own target, 12. */
    url: string
    /** The same fixture, started with `--target 7`. */
    target7: string
    /** The same fixture with no GitHub layer, which must degrade visibly. */
    degraded: string
    /** The directory the repositories and the plan live in. */
    dir: string
    /** The fake GitHub's endpoint. */
    github: string
}

/** Where the setup wrote what it learned. */
export const STATE_PATH = join(
    import.meta.dirname,
    '..',
    'node_modules',
    '.tmp',
    'e2e-state.json',
)

/** The fixture, as the setup left it. */
export function fixture(): Fixture {
    return JSON.parse(readFileSync(STATE_PATH, 'utf8')) as Fixture
}

/** The loopback origin, without the token fragment. */
export function origin(): string {
    return new URL(fixture().url).origin
}
