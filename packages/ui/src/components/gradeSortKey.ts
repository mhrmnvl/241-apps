const ROMAN: Record<string, number> = {
  I: 1,
  II: 2,
  III: 3,
  IV: 4,
  V: 5,
  VI: 6,
  VII: 7,
  VIII: 8,
  IX: 9,
  X: 10,
  XI: 11,
  XII: 12,
}

const ROMAN_TOKEN =
  /(?:^|[^A-Za-z0-9])(XII|XI|VIII|VII|IX|X|VI|IV|V|III|II|I)(?=$|[^A-Za-z])/i
const DIGITS = /(\d+)/

export function gradeSortKey(text: string): string {
  const roman = ROMAN_TOKEN.exec(text)
  const level = roman
    ? ROMAN[roman[1].toUpperCase()]
    : Number(DIGITS.exec(text)?.[1] ?? 99)
  return `${String(level).padStart(2, '0')}|${text.toLocaleLowerCase('id')}`
}
