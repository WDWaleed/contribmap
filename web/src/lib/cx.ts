/** Joins class names, skipping the falsey ones. */
export function cx(...parts: readonly (string | false | null | undefined)[]): string {
    return parts.filter(Boolean).join(' ')
}
