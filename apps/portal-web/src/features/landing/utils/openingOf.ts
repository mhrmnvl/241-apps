const MOST_CHARACTERS = 420
const MOST_LINES = 10
const SPARE_CHARACTERS = 60
const SPARE_LINES = 2

export function openingOf(text: string): string {
  const lines = text.split('\n')
  const isShort =
    text.length <= MOST_CHARACTERS + SPARE_CHARACTERS &&
    lines.length <= MOST_LINES + SPARE_LINES
  if (isShort) return text

  const start = lines.slice(0, MOST_LINES).join('\n')
  if (start.length <= MOST_CHARACTERS) return `${start.trimEnd()}…`
  const cut = start.slice(0, MOST_CHARACTERS + 1)
  const end = cut.search(/\s\S*$/)
  return `${cut.slice(0, end > 0 ? end : MOST_CHARACTERS).trimEnd()}…`
}
