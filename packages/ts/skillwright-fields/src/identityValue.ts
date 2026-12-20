/**
 * The display name inside a serialized `owner` / `author` value. Either
 * dialect allows a plain string or an object carrying at least a `name`.
 *
 * @returns `null` for empty input; the string, or the object's `name`; any
 *   other JSON value re-serialized; the input unchanged when it is not JSON.
 *
 * @stable
 */
export function parseIdentityValue(json: string): string | null {
  if (!json) return null
  try {
    const value: unknown = JSON.parse(json)
    if (typeof value === 'string') return value
    if (value && typeof value === 'object') {
      const named = (value as Record<string, unknown>).name
      if (typeof named === 'string') return named
    }
    return JSON.stringify(value)
  } catch {
    return json
  }
}
