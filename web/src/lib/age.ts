/**
 * How old a timestamp is, in words.
 *
 * Coarse on purpose: the question a data-age badge answers is "should I refresh
 * before believing this", and "3 min ago" answers it as well as a stopwatch.
 */
export function ageOf(iso: string, now: number = Date.now()): string {
    const then = Date.parse(iso)
    if (Number.isNaN(then)) {
        return 'unknown age'
    }
    const seconds = Math.max(0, Math.round((now - then) / 1000))
    if (seconds < 60) {
        return 'just now'
    }
    const minutes = Math.round(seconds / 60)
    if (minutes < 60) {
        return `${String(minutes)} min ago`
    }
    const hours = Math.round(minutes / 60)
    if (hours < 24) {
        return `${String(hours)} h ago`
    }
    return `${String(Math.round(hours / 24))} d ago`
}
