/**
 * The typed API client.
 *
 * One place that knows how to talk to `contribmap serve`: the token in the
 * header, the §7 error shape, and the schema version check. A component that
 * receives a payload has already been told it is the shape it expects, so no
 * component has to validate anything.
 */

import { SchemaVersionError, ShapeError, assertSchemaVersion } from './contract'
import type {
    ApiErrorBody,
    CalendarResponse,
    DayDetail,
    EffectiveConfig,
    Health,
    Reconciliation,
    RefreshResponse,
    RescanResponse,
    YearReport,
} from './types'

/** A request the server refused, with the code it gave. */
export class ApiError extends Error {
    readonly status: number
    readonly code: string

    constructor(status: number, code: string, message: string) {
        super(message)
        this.name = 'ApiError'
        this.status = status
        this.code = code
    }
}

/**
 * The server has a different token now.
 *
 * Its own class because the shell answers it with one specific screen —
 * "restart `contribmap serve`" — rather than a generic error.
 */
export class SessionExpiredError extends Error {
    constructor() {
        super('The server did not accept this session’s token.')
        this.name = 'SessionExpiredError'
    }
}

/** What a client needs from `fetch`, so a test can supply it. */
export type Fetcher = (input: string, init: RequestInit) => Promise<Response>

/** Reads one payload, or throws the reason it could not. */
async function read<T>(document: string, response: Response): Promise<T> {
    if (response.status === 401) {
        throw new SessionExpiredError()
    }
    const text = await response.text()
    if (!response.ok) {
        const body = parseError(text)
        throw new ApiError(
            response.status,
            body?.error.code ?? 'unknown',
            body?.error.message ?? `HTTP ${String(response.status)}`,
        )
    }
    let payload: unknown
    try {
        payload = JSON.parse(text) as unknown
    } catch {
        throw new ShapeError(document, 'the response was not JSON')
    }
    assertSchemaVersion(document, payload)
    return payload as T
}

function parseError(text: string): ApiErrorBody | null {
    try {
        const parsed = JSON.parse(text) as Partial<ApiErrorBody>
        if (
            typeof parsed.error?.code === 'string' &&
            typeof parsed.error.message === 'string'
        ) {
            return { error: { code: parsed.error.code, message: parsed.error.message } }
        }
    } catch {
        // Not JSON: fall through to the status line.
    }
    return null
}

/** The client. */
export class ApiClient {
    private readonly base: string
    private readonly token: string
    private readonly fetchImpl: Fetcher

    constructor(
        base: string,
        token: string,
        fetchImpl: Fetcher = (input, init) => fetch(input, init),
    ) {
        this.base = base
        this.token = token
        this.fetchImpl = fetchImpl
    }

    private async get(
        document: string,
        path: string,
        query?: Record<string, string>,
        signal?: AbortSignal,
    ): Promise<unknown> {
        const search =
            query === undefined || Object.keys(query).length === 0
                ? ''
                : `?${new URLSearchParams(query).toString()}`
        const response = await this.fetchImpl(`${this.base}${path}${search}`, {
            headers: {
                Authorization: `Bearer ${this.token}`,
                Accept: 'application/json',
            },
            cache: 'no-store',
            ...(signal === undefined ? {} : { signal }),
        })
        return read(document, response)
    }

    private async post(document: string, path: string): Promise<unknown> {
        const response = await this.fetchImpl(`${this.base}${path}`, {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${this.token}`,
                Accept: 'application/json',
            },
            cache: 'no-store',
        })
        return read(document, response)
    }

    /** `GET /api/health`. */
    async health(): Promise<Health> {
        return (await this.get('health', '/api/health')) as Health
    }

    /** `GET /api/config`. */
    async config(): Promise<EffectiveConfig> {
        return (await this.get('config', '/api/config')) as EffectiveConfig
    }

    /**
     * `GET /api/year`.
     *
     * `query` carries the overrides the controls asked for; the server checks
     * them against what it loaded and answers `unsupported_override` when they
     * differ, rather than rebuilding behind a page load (D19).
     */
    async year(query?: Record<string, string>, signal?: AbortSignal): Promise<YearReport> {
        return (await this.get('year', '/api/year', query, signal)) as YearReport
    }

    /** `GET /api/day/{date}`. */
    async day(date: string): Promise<DayDetail> {
        return (await this.get(
            `day ${date}`,
            `/api/day/${encodeURIComponent(date)}`,
        )) as DayDetail
    }

    /** `GET /api/calendar`. */
    async calendar(): Promise<CalendarResponse> {
        return (await this.get('calendar', '/api/calendar')) as CalendarResponse
    }

    /** `GET /api/reconcile`. */
    async reconcile(): Promise<Reconciliation> {
        return (await this.get('reconcile', '/api/reconcile')) as Reconciliation
    }

    /** `POST /api/rescan`. */
    async rescan(): Promise<RescanResponse> {
        return (await this.post('rescan', '/api/rescan')) as RescanResponse
    }

    /** `POST /api/refresh`. */
    async refresh(): Promise<RefreshResponse> {
        return (await this.post('refresh', '/api/refresh')) as RefreshResponse
    }
}

/** Whether a thrown value is the schema-version refusal. */
export function isSchemaMismatch(error: unknown): error is SchemaVersionError {
    return error instanceof SchemaVersionError
}
