const ROMAN = [
  'I',
  'II',
  'III',
  'IV',
  'V',
  'VI',
  'VII',
  'VIII',
  'IX',
  'X',
  'XI',
  'XII',
]

export function romanNumeral(value: number): string {
  return ROMAN[value - 1] ?? ''
}

export function gradeText(name: string | null | undefined): string {
  if (!name) return '-'
  const short = name.replace(/^(?:kelas|tingkat)\s+/i, '')
  return /^\d+$/.test(short) ? romanNumeral(Number(short)) || short : short
}

const ROMAN_PART =
  /(?:^|[^A-Za-z0-9])(XII|XI|VIII|VII|IX|X|VI|IV|V|III|II|I)(?=$|[^A-Za-z])/i

export function gradeLevel(name: string | null | undefined): number | null {
  const roman = ROMAN_PART.exec(name ?? '')
  if (roman) return ROMAN.indexOf(roman[1].toUpperCase()) + 1
  const digits = /\d+/.exec(name ?? '')
  return digits ? Number(digits[0]) : null
}

export function compareGrades(
  left: string | null | undefined,
  right: string | null | undefined,
): number {
  const leftLevel = gradeLevel(left) ?? Number.MAX_SAFE_INTEGER
  const rightLevel = gradeLevel(right) ?? Number.MAX_SAFE_INTEGER
  return (
    leftLevel - rightLevel ||
    (left ?? '').localeCompare(right ?? '', 'id', { numeric: true })
  )
}
