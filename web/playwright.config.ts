/**
 * The end-to-end run (M6.7).
 *
 * One worker, no parallelism: the tests share three servers started against one
 * fixture, and a test that rescans or refreshes would otherwise be racing the
 * one beside it. The run is a smoke test of the whole stack — real binary, real
 * git, real HTTP, real browser — not a suite that needs speed.
 *
 * `globalSetup` builds the binary with the test-only endpoint override, builds
 * the fixture, starts the fake GitHub and the three servers, and writes their
 * URLs to a file the tests read.
 */

import { defineConfig, devices } from '@playwright/test'

export default defineConfig({
    testDir: './e2e',
    testMatch: '**/*.spec.ts',
    timeout: 60_000,
    expect: { timeout: 10_000 },
    fullyParallel: false,
    workers: 1,
    forbidOnly: Boolean(process.env['CI']),
    retries: 0,
    reporter: [['list']],
    globalSetup: './e2e/global-setup.ts',
    use: {
        trace: 'retain-on-failure',
        screenshot: 'only-on-failure',
    },
    projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
})
