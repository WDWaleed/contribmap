/**
 * The parts of the contract that are checked at runtime.
 *
 * TypeScript disappears at build time, so a payload from a server built from a
 * different commit would type-check and then fail somewhere deep in a component.
 * These helpers fail at the boundary instead, with a message that names the
 * document and the field.
 */

/** The contract version this build understands. */
export const SCHEMA_VERSION = 1

/** A payload whose `schema_version` this build does not know. */
export class SchemaVersionError extends Error {
    readonly document: string
    readonly found: unknown

    constructor(document: string, found: unknown) {
        super(
            `${document} is schema_version ${String(found)}, but this build understands ` +
                `${SCHEMA_VERSION}. Rebuild the binary so the page and the API agree.`,
        )
        this.name = 'SchemaVersionError'
        this.document = document
        this.found = found
    }
}

/** A payload whose shape does not match what this build expects. */
export class ShapeError extends Error {
    readonly document: string
    readonly problem: string

    constructor(document: string, problem: string) {
        super(`${document}: ${problem}`)
        this.name = 'ShapeError'
        this.document = document
        this.problem = problem
    }
}

/**
 * Fails when a document's version is not the one this build knows.
 *
 * Called by the client on every payload, so a stale binary cannot quietly feed
 * the page numbers it will misinterpret.
 */
export function assertSchemaVersion(document: string, payload: unknown): void {
    if (typeof payload !== 'object' || payload === null) {
        throw new ShapeError(document, 'expected an object')
    }
    const version = (payload as { schema_version?: unknown }).schema_version
    if (version !== SCHEMA_VERSION) {
        throw new SchemaVersionError(document, version)
    }
}

/**
 * Fails when a payload carries a key the contract does not have, or lacks one it
 * must have.
 *
 * `allowed` is the full set — a field the server added without updating this
 * build is a drift this test is meant to catch — and `required` is the subset
 * that is never omitted. Optional fields appear in `allowed` and not in
 * `required`, because the report omits what it does not know rather than writing
 * `null`.
 */
export function assertKeys(
    document: string,
    payload: object,
    allowed: readonly string[],
    required: readonly string[] = allowed,
): void {
    const present = Object.keys(payload)
    const unknown = present.filter((key) => !allowed.includes(key))
    if (unknown.length > 0) {
        throw new ShapeError(
            document,
            `unexpected ${unknown.length === 1 ? 'field' : 'fields'} ${unknown.join(', ')}`,
        )
    }
    const missing = required.filter((key) => !present.includes(key))
    if (missing.length > 0) {
        throw new ShapeError(
            document,
            `missing ${missing.length === 1 ? 'field' : 'fields'} ${missing.join(', ')}`,
        )
    }
}
