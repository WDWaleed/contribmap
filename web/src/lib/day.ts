/**
 * Reading one day's record in words.
 *
 * The detail view is where the tool is most tempted to guess. A commit that was
 * found in a clone is not the same thing as a contribution GitHub counted, and a
 * number that could not be compared is not a number that matched. So every
 * verdict the server sends is a *token* — `unpushed`, `fork`, `scan_incomplete` —
 * and this module is the one place a token becomes a sentence. An unknown token
 * is shown as itself rather than dressed up as something the tool knows, which
 * is the only honest option when the vocabulary grows.
 */

import type { CommitState, Eligibility, LocalCommit, RepoDay } from '../api/types'

/** The clock time a commit was authored at, and the offset it was written in. */
export interface Clock {
    /** `10:15`, in the author's own offset. */
    time: string
    /** `UTC+05:30`, or `UTC`. */
    offset: string
}

/** `…T10:15:00+05:30` — the time and the offset, which are both part of the fact. */
const CLOCK = /T(\d{2}:\d{2}):\d{2}(Z|[+-]\d{2}:\d{2})$/

/**
 * Splits an authored timestamp into the time and the offset.
 *
 * The offset is kept because a day is not 24 equal hours everywhere: a commit
 * authored at 23:40 in `+05:30` is on the previous UTC day, and hiding the
 * offset would make the tool's own day boundary look like an error.
 */
export function clockOf(authoredAt: string): Clock {
    const found = CLOCK.exec(authoredAt)
    if (found === null) {
        return { time: authoredAt, offset: '' }
    }
    const zone = found[2] ?? ''
    return {
        time: found[1] ?? '',
        offset: zone === 'Z' ? 'UTC' : `UTC${zone}`,
    }
}

/** The first seven characters of a SHA, which is how git abbreviates one. */
export function shortSha(sha: string): string {
    return sha.slice(0, 7)
}

/** How a commit stands relative to the remote. */
export const STATE_LABEL: Record<CommitState, string> = {
    on_remote_default_branch: 'on default',
    unpushed: 'unpushed',
    pending: 'pending',
}

/** The tone each state is drawn in; unpushed is the one that changes the future. */
export const STATE_TONE: Record<CommitState, string> = {
    on_remote_default_branch: 'border-edge text-muted',
    unpushed: 'border-warn/40 bg-warn-soft text-warn',
    pending: 'border-info/40 bg-info-soft text-info',
}

/** The relationship tokens, as evidence rather than as a verdict. */
const REASON: Record<string, string> = {
    owner: 'you own it',
    permission_admin: 'you have admin access',
    permission_maintain: 'you have maintain access',
    permission_write: 'you have write access',
    permission_triage: 'you have triage access',
    permission_read: 'you have read access',
    org_member: 'you are a member of the owning organisation',
    forked: 'a fork of a repository you can reach',
    opened_issue_or_pr: 'you opened an issue or pull request there',
    fork: 'it is a fork',
    email_not_linked: 'its author address is not linked to your account',
    not_the_author: 'you are not its author',
    relationship: 'the GitHub relationship is unknown',
    unmatched: 'the clone matches no GitHub repository',
    identity_unknown: 'the viewer identity is unknown',
    default_branch: 'it is not on the default branch',
    gh_pages: 'it is on a gh-pages branch, which GitHub does not count',
    extra_branch: 'it is on a branch GitHub does not count',
    no_clone: 'no clone holds it',
}

/** What the API breakdown could not see. */
const BLOCKER: Record<string, string> = {
    breakdown_incomplete: 'the API breakdown does not cover this day',
    scan_incomplete: 'the clone scan was incomplete',
    identity_unknown: 'the viewer identity is unknown',
}

/** What could explain a difference that is real. */
const HINT: Record<string, string> = {
    merge_commits: 'the clone holds merge commits GitHub does not count',
    day_boundary: 'a commit was authored on a different date in its own offset',
    recent_day: 'GitHub may not have counted the day yet',
    not_counted_by_github: 'GitHub did not count these commits',
    clone_behind_or_history_rewritten: 'the clone may be behind, or its history was rewritten',
}

/** A token as a sentence, or as itself when this build has never heard of it. */
export function reasonOf(token: string): string {
    return REASON[token] ?? token.replaceAll('_', ' ')
}

/** A blocker as a sentence. */
export function blockerOf(token: string): string {
    return BLOCKER[token] ?? token.replaceAll('_', ' ')
}

/** A hint as a sentence. */
export function hintOf(token: string): string {
    return HINT[token] ?? token.replaceAll('_', ' ')
}

/**
 * The eligibility marker's tooltip: the verdict, then the evidence for it.
 *
 * D9 forbids a bare "eligible": the reasons are what let the reader disagree
 * with the tool, so they are always listed next to the verdict.
 */
export function eligibilityTitle(commit: LocalCommit): string {
    const evidence =
        commit.eligibility_reasons.length === 0
            ? 'no reason recorded'
            : commit.eligibility_reasons.map(reasonOf).join('; ')
    return `${ELIGIBILITY_LABEL[commit.eligibility]}: ${evidence}`
}

/** The three verdicts, in the words the marker shows. */
export const ELIGIBILITY_LABEL: Record<Eligibility, string> = {
    eligible: 'counts',
    ineligible: 'does not count',
    uncertain: 'counted as uncertain',
}

/**
 * The like-for-like comparison of one repository on one day.
 *
 * A repository whose numbers may not be compared is reported as unknown with
 * its blockers, never as a zero: a difference the tool cannot see is not a
 * difference of zero (D13).
 */
export function reconciliationLine(repo: RepoDay): string {
    const local = String(repo.local_on_default.value)
    if (!repo.comparable) {
        const why =
            repo.blockers.length === 0
                ? 'the two counts are not comparable'
                : repo.blockers.map(blockerOf).join('; ')
        return `local ${local} · API unknown — ${why}`
    }
    const api = repo.api_commits === undefined ? 'unknown' : String(repo.api_commits.value)
    const delta = repo.raw_delta === undefined ? 0 : repo.raw_delta.value
    const difference =
        delta === 0
            ? 'equal'
            : delta > 0
              ? `local ${String(delta)} higher`
              : `API ${String(-delta)} higher`
    return `local ${local} · API ${api} · ${difference}`
}
