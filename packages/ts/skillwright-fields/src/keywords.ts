/**
 * Normalises a `keywords` list before it is written back to the model:
 * trims each tag, drops empties, and drops case-insensitive duplicates
 * (`Bug` and `bug` collapse to whichever came first), keeping the rest in
 * order. An input that refuses an exact repeat as it is typed still lets the
 * case-folded one through; this catches it, and cleans up a list loaded from a
 * note that was hand-edited into that state.
 *
 * @stable
 */
export function normalizeKeywords(keywords: string[]): string[] {
  const seen = new Set<string>()
  const result: string[] = []
  for (const raw of keywords) {
    const trimmed = raw.trim()
    if (!trimmed) continue
    const key = trimmed.toLowerCase()
    if (seen.has(key)) continue
    seen.add(key)
    result.push(trimmed)
  }
  return result
}
