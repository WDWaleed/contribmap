/**
 * About and privacy (D27).
 *
 * The privacy statement is reproduced word for word from D27. The backticks in
 * the decision are Markdown; this surface prints the same words without them.
 */

/** D27's privacy statement, word for word. */
export const PRIVACY_STATEMENT =
    "With the GitHub layer enabled the tool sends the user's token and GraphQL queries " +
    '(account identity, date ranges, repository and contribution fields) to api.github.com ' +
    'and nothing else, nowhere else. Retrieved data is processed on this machine and cached ' +
    'locally (D17), including private repository names the token can see; the cache can be ' +
    'cleared with contribmap cache clear. The tool collects no analytics and makes no other ' +
    'external requests. With source = "local" it makes no network requests at all. The ' +
    'token is never stored or logged by the tool.'

/** The About section: what the tool sends, and where. */
export function About() {
    return (
        <details className="mt-auto w-full text-xs text-muted">
            <summary className="inline-flex cursor-pointer items-center gap-1.5 select-none hover:text-ink-2">
                About and privacy
            </summary>
            <p className="mt-1.5 max-w-3xl leading-5 text-ink-2">{PRIVACY_STATEMENT}</p>
        </details>
    )
}
