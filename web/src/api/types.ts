/**
 * The API's documents, as TypeScript.
 *
 * These mirror §7 of `implementation.md` and the Rust types in
 * `crates/contribmap-core/src/report.rs`. They are hand-written on purpose: a
 * generated type would agree with whatever the server does, which is the one
 * thing a contract test must not do.
 *
 * `contract.test.ts` pins the top level of each document, so a field that is
 * added, renamed or removed fails `npm test` rather than being discovered by the
 * GUI at runtime.
 */

/** Where a number came from (D15). */
export type Provenance = 'github' | 'local' | 'projection' | 'derived' | 'config' | 'meta'

/** A number with its provenance. */
export interface Stat<T> {
    value: T
    provenance: Provenance
    from?: Provenance[]
}

/** GitHub's own level, in GitHub's spelling. */
export type GhLevel =
    'NONE' | 'FIRST_QUARTILE' | 'SECOND_QUARTILE' | 'THIRD_QUARTILE' | 'FOURTH_QUARTILE'

/** What the plan says a day is. */
export type DayRole = 'text' | 'background' | 'unplanned'

/** GitHub's day, copied rather than recomputed. */
export interface ActualDay {
    count: number
    level: GhLevel
    color: string
    provenance: 'github'
}

/** What the clones say about a day. */
export interface LocalDay {
    on_remote_default_branch: number
    unpushed: number
    pending: number
    unreflected?: { value: number; partial: boolean }
    uncertain: number
    future: number
    complete: boolean
    provenance: 'local'
}

/** A day's expected count and the level it would earn. */
export interface Projected {
    count: number
    level: number
    provenance: 'projection'
    uncertain: number
    incomplete: boolean
    commits_only: boolean
}

/** One day of the year. */
export interface DayReport {
    date: string
    role: DayRole
    actual?: ActualDay
    api_commits?: number
    not_itemised?: number
    local: LocalDay
    projected: Projected
    target_status?: 'met' | 'short' | 'over' | 'missing'
    level_status: string
    warnings: string[]
}

/** The model behind every projected number. */
export interface ModelReport {
    name: string
    historical_fit?: number
    holdout_fit?: number
    n_train: number
    n_holdout: number
    n_historical: number
    estimate: boolean
}

/** How to lay the year out. */
export interface GridReport {
    columns: number
    first_column_date: string
    from_api: boolean
}

/** The one-line figures. */
export interface SummaryReport {
    text_days_total: Stat<number>
    text_days_met: Stat<number>
    text_days_short: Stat<number>
    shortfall: Stat<number>
    stray_days: Stat<number>
    latest_text_day_with_contributions?: string
    next_text_day_needing_contributions?: string
}

/** A warning, as the report carries it. */
export interface WarningReport {
    id: string
    severity: 'critical' | 'warning' | 'info'
    date?: string
    message: string
    depends_on: string[]
    stale?: boolean
    local_incomplete?: boolean
    breakdown_incomplete?: boolean
}

/**
 * Commit contributions per repository on the text days.
 *
 * Commit-only by construction (D14): neither layer attributes an issue, a review
 * or a pull request to a repository, so the panel that prints these numbers says
 * "commit contributions" and never "contributions".
 */
export interface RepoContribution {
    repo: string
    /** Commit contributions, with the layer that counted them. */
    commit_contributions: Stat<number>
    /** Its share of the text days' commit contributions, 0–1. */
    share: Stat<number>
    /**
     * The API's own count, when the breakdown covers this repository.
     *
     * Optional because the report omits it rather than sending a zero: a `null`
     * here means "not covered", and a zero would read as "covered, and empty".
     * Both this and `local` are `Option<Stat<u32>>` on the wire.
     */
    api?: Stat<number>
    /** The clone's count, when a clone covers this repository. */
    local?: Stat<number>
}

/** The whole year. */
export interface YearReport {
    schema_version: number
    year: number
    source: 'both' | 'github' | 'local'
    generated_at: string
    actual_fetched_at?: string
    stale: boolean
    viewer: { login: string }
    breakdown: { windows: BreakdownWindow[] }
    local_scan: LocalScanReport
    grid: GridReport
    model: ModelReport
    target: number
    days: DayReport[]
    summary: SummaryReport
    repos_on_text_days: RepoContribution[]
    warnings: WarningReport[]
    not_cloned: string[]
    ignored: { email: { repo: string; count: number }[] }
    scan_errors: string[]
}

/** One fetch window and how complete it was. */
export interface BreakdownWindow {
    from: string
    to: string
    completeness: string
    audit: {
        aggregate_commits?: number
        aggregate_repos?: number
        restricted_contributions?: number
        has_restricted?: boolean
        enumerated_commits: number
        enumerated_repos: number
        limits_hit: string[]
        reason: string
    }
}

/** What the local scan covered. */
export interface LocalScanReport {
    complete: boolean
    repos: { repo: string; completeness: string; errors: string[] }[]
    walk_errors: string[]
}

/** Where a commit stands relative to the remote. */
export type CommitState = 'on_remote_default_branch' | 'unpushed' | 'pending'

/** Whether a commit may count towards a projection (D9). */
export type Eligibility = 'eligible' | 'ineligible' | 'uncertain'

/** One commit, as the day drawer shows it. */
export interface LocalCommit {
    sha: string
    authored_at: string
    subject: string
    source_ref: string
    state: CommitState
    eligibility: Eligibility
    /** Why it counts, or why it does not: the evidence, never a guess. */
    eligibility_reasons: string[]
    future: boolean
    is_merge: boolean
}

/** One repository's commits on a day. */
export interface LocalRepo {
    repo: string
    commits: LocalCommit[]
}

/**
 * One repository and one day, compared like for like.
 *
 * Shared by the day detail and `/api/reconcile` because it is the same record:
 * the detail keeps this day's entries, so the two views cannot disagree.
 */
export interface RepoDay {
    repo: string
    date: string
    local_on_default: Stat<number>
    api_commits?: Stat<number>
    raw_delta?: Stat<number>
    comparable: boolean
    blockers: string[]
    scan: string
    class: 'equal' | 'local_higher' | 'api_higher' | 'unknown'
    reason_hint: string[]
}

/** One day in full. */
export interface DayDetail {
    schema_version: number
    date: string
    role: DayRole
    actual?: ActualDay
    api_commits?: number
    not_itemised?: number
    repos_api: { repo: string; commit_count: number }[]
    /** What the day's non-commit contributions were made of (M7.3). */
    by_type?: DayByType
    local: {
        last_commit?: { repo: string; authored_at: string; sha: string }
        repos: LocalRepo[]
    }
    projected: Projected
    reconciliation: {
        repos: RepoDay[]
        day_class: string
    }
}

/**
 * The per-type itemisation of one day.
 *
 * `count` is a floor whenever `completeness` is not `complete`, so the drawer
 * prints the state beside the number rather than presenting a floor as a total.
 * `unattributed` is absent — never zero — when no honest number exists.
 */
export interface DayByType {
    counts: TypeCount[]
    unattributed?: number
    items: TypeItem[]
}

/** One contribution type's count on a day. */
export interface TypeCount {
    kind: string
    label: string
    count: number
    completeness: string
}

/** One itemised contribution. */
export interface TypeItem {
    kind: string
    repo: string
    title: string
    url: string
}

/** The like-for-like comparison. */
export interface Reconciliation {
    schema_version: number
    totals: {
        actual: Stat<number>
        api_commits: Stat<number>
        non_itemised: Stat<number>
    }
    counts: {
        api_higher: Stat<number>
        local_higher: Stat<number>
        unknown: Stat<number>
    }
    day_boundary: {
        boundary_commits: Stat<number>
        offset_days_counted: Stat<number>
        utc_days_counted: Stat<number>
    }
    repos: RepoDay[]
    note?: string
}

/** `GET /api/health`. */
export interface Health {
    version: string
    schema_version: number
    source: 'both' | 'github' | 'local'
    year: number
    degraded: boolean
    startup_error: string | null
    uptime_seconds: number
}

/** `GET /api/config` — settings only, never paths or identities. */
export interface EffectiveConfig {
    schema_version: number
    source: 'both' | 'github' | 'local'
    year: number
    target: number
    redact: boolean
    projection: {
        model: string
        include: string[]
        min_fit: number
        count_merge_commits: boolean
        fit?: ModelReport
    }
    palette: { l0: string; l1: string; l2: string; l3: string; l4: string }
    server: { port: number }
}

/** `GET /api/calendar`. */
export interface CalendarResponse {
    schema_version: number
    year: number
    from: string
    to: string
    total: Stat<number>
    fetched_at: string
    stale: boolean
    scopes: string[]
    days: (ActualDay & { date: string; weekday: number })[]
}

/** `POST /api/rescan`. */
export interface RescanResponse {
    schema_version: number
    scanned: number
    errors: number
    duration_ms: number
}

/** `POST /api/refresh`. */
export interface RefreshResponse {
    schema_version: number
    fetched_at: string
    requests: number
    stale: boolean
}

/** Every failure, in the one shape §7 defines. */
export interface ApiErrorBody {
    error: {
        code: string
        message: string
        stale?: boolean
    }
}
